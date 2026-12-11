// Async-only subset of Node's fs backed by Rust. Sync variants throw so that
// remaining call sites are found at runtime during migration.
import { Buffer } from 'buffer'
import { Readable } from 'stream'
import { invoke } from './tauri-bridge'

type Cb<T> = (err: NodeJS.ErrnoException | null, r?: T) => void
const wrap = <T>(p: Promise<T>, cb?: Cb<T>) => {
  if (cb) p.then(r => cb(null, r), e => cb(Object.assign(new Error(String(e)), { code: 'ENOENT' })))
  return p
}
const enc = (o: any) => (typeof o === 'string' ? o : o?.encoding)

export const promises = {
  async readFile(path: string, o?: any) {
    if (path.startsWith('/static/') || path.startsWith('static/')) {
      const url = path.startsWith('/') ? path : `/${path}`
      const res = await fetch(url)
      if (!res.ok) {
        throw Object.assign(new Error(`ENOENT: ${path}`), { code: 'ENOENT' })
      }
      const b = Buffer.from(await res.arrayBuffer())
      return enc(o) ? b.toString(enc(o)) : b
    }
    const b64 = await invoke<string>('fs_read', { path })
    const b = Buffer.from(b64, 'base64')
    return enc(o) ? b.toString(enc(o)) : b
  },
  async writeFile(path: string, data: string | Buffer, _o?: any) {
    await invoke('fs_write', {
      path,
      dataB64: Buffer.from(data as any).toString('base64'),
    })
  },
  async access(path: string) {
    if (!(await invoke<boolean>('fs_exists', { path }))) {
      throw Object.assign(new Error(`ENOENT: ${path}`), { code: 'ENOENT' })
    }
  },
  mkdir: (path: string, _o?: any) => invoke('fs_mkdir', { path }),
  /** Only what callers need: create/truncate a file, then close it. */
  async open(path: string, flags = 'r') {
    if (flags.startsWith('w') || flags.startsWith('a')) {
      if (flags.includes('x') && (await invoke<boolean>('fs_exists', { path }))) {
        throw Object.assign(new Error(`EEXIST: ${path}`), { code: 'EEXIST' })
      }
      if (!flags.startsWith('a') || !(await invoke<boolean>('fs_exists', { path }))) {
        await invoke('fs_write', { path, dataB64: '' })
      }
    }
    return { close: async () => {} }
  },
  mkdtemp: (prefix: string) => invoke<string>('fs_mkdtemp', { prefix }),
  rmdir: (path: string) => invoke('fs_remove', { path }),
  unlink: (path: string) => invoke('fs_remove', { path }),
  readdir: (path: string) => invoke<string[]>('fs_readdir', { path }),
  async stat(path: string) {
    const s = await invoke<{ size: number; isDir: boolean; mtimeMs: number }>('fs_stat', { path })
    return { size: s.size, mtimeMs: s.mtimeMs, isDirectory: () => s.isDir, isFile: () => !s.isDir, isSymbolicLink: () => false }
  },
  async lstat(path: string) {
    return promises.stat(path)
  },
}

export const constants = { F_OK: 0, R_OK: 4, W_OK: 2, X_OK: 1 }

export const readFile = (p: string, o: any, cb?: any) =>
  wrap(promises.readFile(p, typeof o === 'function' ? undefined : o), typeof o === 'function' ? o : cb)
export const writeFile = (p: string, d: any, o: any, cb?: any) =>
  wrap(promises.writeFile(p, d), typeof o === 'function' ? o : cb)
export const unlink = (p: string, cb?: any) => wrap(promises.unlink(p), cb)
export const rmdir = (p: string, cb?: any) => wrap(promises.rmdir(p), cb)
export const exists = (p: string, cb: (e: boolean) => void) =>
  void invoke<boolean>('fs_exists', { path: p }).then(cb)
export const pathExists = (p: string) => invoke<boolean>('fs_exists', { path: p })
export const ensureDir = (p: string) => invoke('fs_mkdir', { path: p })
export const mkdirp = ensureDir
export const remove = (p: string) => invoke('fs_remove', { path: p })

export function createReadStream(path: string) {
  const r = new Readable({ read() {} })
  promises.readFile(path).then(
    b => { r.push(b); r.push(null) },
    e => r.destroy(e)
  )
  return r
}

const nosync = (n: string) => () => {
  throw new Error(`fs.${n} is synchronous and unsupported in the Tauri renderer`)
}
export const existsSync = nosync('existsSync')
export const readFileSync = nosync('readFileSync')
export const writeFileSync = nosync('writeFileSync')
export const statSync = nosync('statSync')
export const readdirSync = nosync('readdirSync')
export const mkdirSync = nosync('mkdirSync')
export const unlinkSync = nosync('unlinkSync')
export const watch = nosync('watch')
export const watchFile = nosync('watchFile')
export const unwatchFile = nosync('unwatchFile')
export default { promises, constants, readFile, writeFile, exists, pathExists, ensureDir, mkdirp, remove, createReadStream, existsSync, readFileSync }
