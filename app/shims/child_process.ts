import { promisify } from 'util'
import { RustProcess } from './proc'

export type ChildProcess = RustProcess
export type SpawnOptions = {
  cwd?: string
  env?: Record<string, string | undefined>
  [k: string]: any
}
export type ExecFileOptions = SpawnOptions

export function spawn(cmd: string, args: string[] = [], opts: SpawnOptions = {}) {
  return new RustProcess(cmd, args, opts.cwd ?? '/', { env: opts.env }) as any
}

export function execFile(
  cmd: string,
  args: string[] | undefined,
  opts: any,
  cb?: (e: Error | null, stdout: string, stderr: string) => void
) {
  const callback = typeof opts === 'function' ? opts : cb
  const o: SpawnOptions = typeof opts === 'function' ? {} : opts ?? {}
  const p = spawn(cmd, args ?? [], o)
  let out = ''
  let err = ''
  p.stdout.on('data', (d: any) => (out += d.toString()))
  p.stderr.on('data', (d: any) => (err += d.toString()))
  p.on('error', (e: Error) => callback?.(e, out, err))
  p.on('close', (code: number) => {
    if (code === 0) {
      callback?.(null, out, err)
    } else {
      const e: any = new Error(`Command failed: ${cmd}\n${err}`)
      e.code = code
      callback?.(e, out, err)
    }
  })
  return p
}

export function exec(
  command: string,
  opts: any,
  cb?: (e: Error | null, stdout: string, stderr: string) => void
) {
  const o = typeof opts === 'function' ? {} : opts ?? {}
  return execFile('/bin/sh', ['-c', command], o, typeof opts === 'function' ? opts : cb)
}

// Node's execFile/exec resolve with { stdout, stderr } when promisified.
const customSymbols = [
  Symbol.for('nodejs.util.promisify.custom'),
  (promisify as any).custom,
].filter(Boolean)
for (const fn of [execFile, exec] as any[]) {
  const promisified = (...args: any[]) =>
    new Promise((resolve, reject) =>
      (fn as any)(...args, (e: any, stdout: string, stderr: string) =>
        e ? reject(Object.assign(e, { stdout, stderr })) : resolve({ stdout, stderr })
      )
    )
  for (const sym of customSymbols) {
    fn[sym] = promisified
  }
}
