// Replacement for the `dugite` package. Error parsing is pure JS and is
// reused as-is; process execution is delegated to the system git via Rust.
import { Buffer } from 'buffer'
import { RustProcess } from './proc'

export { GitError, ExecError } from 'dugite/build/lib/errors'
export { parseError } from 'dugite/build/lib/parse-error'
export { parseBadConfigValueErrorInfo } from 'dugite/build/lib/parse-bad-config-value-error-info'
import { ExecError } from 'dugite/build/lib/errors'

export interface IGitSpawnOptions {
  readonly env?: Record<string, string | undefined>
  readonly stdin?: string | Buffer
  readonly stdinEncoding?: BufferEncoding
  readonly processCallback?: (p: any) => void
}
export interface IGitExecutionOptions extends IGitSpawnOptions {
  readonly encoding?: BufferEncoding | 'buffer'
  readonly maxBuffer?: number
  readonly signal?: AbortSignal
}
export interface IGitResult {
  readonly stdout: string | Buffer
  readonly stderr: string | Buffer
  readonly exitCode: number
}

export function spawn(args: string[], path: string, opts: IGitSpawnOptions = {}) {
  const p = new RustProcess(null, args, path, opts)
  opts.processCallback?.(p)
  return p as any
}

export function exec(
  args: string[],
  path: string,
  options: IGitExecutionOptions = {}
): Promise<IGitResult> {
  return new Promise((resolve, reject) => {
    const p = spawn(args, path, options) as RustProcess
    const out: Buffer[] = []
    const err: Buffer[] = []
    // A consumer (byline) may switch a stream to utf8, yielding strings.
    const toBuf = (d: Buffer | string) => (typeof d === 'string' ? Buffer.from(d, 'utf8') : d)
    p.stdout.on('data', (d: Buffer | string) => out.push(toBuf(d)))
    p.stderr.on('data', (d: Buffer | string) => err.push(toBuf(d)))
    p.on('error', reject)
    options.signal?.addEventListener('abort', () => p.kill())
    p.on('close', (code: number) => {
      const so = Buffer.concat(out)
      const se = Buffer.concat(err)
      const enc = options.encoding ?? 'utf8'
      const conv = (b: Buffer) => (enc === 'buffer' ? b : b.toString(enc))
      resolve({ stdout: conv(so), stderr: conv(se), exitCode: code })
    })
  })
}

export { ExecError as _ExecError }
void ExecError
