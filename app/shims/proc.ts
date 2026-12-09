import { Buffer } from 'buffer'
import { EventEmitter } from 'events'
import { PassThrough, Writable } from 'stream'
import { invoke, listen } from './tauri-bridge'

export interface IProcOptions {
  readonly env?: Record<string, string | undefined>
  readonly stdin?: string | Buffer
  readonly stdinEncoding?: BufferEncoding
}

/** byline only emits strings when its source stream has an encoding (true for
 *  Node child-process streams). Apply utf8 lazily so binary output stays raw. */
function lineAware(s: PassThrough): PassThrough {
  const pipe = s.pipe.bind(s) as (d: any, o?: any) => any
  ;(s as any).pipe = (dest: any, opts?: any) => {
    if (dest?.constructor?.name === 'LineStream') s.setEncoding('utf8')
    return pipe(dest, opts)
  }
  return s
}

function drain(s: PassThrough): Promise<void> {
  return new Promise(resolve => {
    s.once('end', () => resolve())
    s.once('close', () => resolve())
    s.end()
    // Guarantee close never hangs even if a consumer stalls or stream already ended.
    const ms = s.readableFlowing !== true && s.listenerCount('data') === 0 && s.listenerCount('readable') === 0 ? 50 : 300
    setTimeout(resolve, ms)
  })
}

let counter = 0

export class RustProcess extends EventEmitter {
  public readonly stdout = lineAware(new PassThrough())
  public readonly stderr = lineAware(new PassThrough())
  public readonly stdin: Writable
  public exitCode: number | null = null
  public readonly id = `g${Date.now().toString(36)}${counter++}`
  private readonly unlisten: Array<() => void> = []
  private stdinChunks: Buffer[] = []
  private started = false

  public constructor(
    private readonly program: string | null,
    private readonly args: string[],
    private readonly cwd: string,
    private readonly opts: IProcOptions
  ) {
    super()
    const self = this
    this.stdin = new Writable({
      write(chunk, _enc, cb) {
        invoke('git_write_stdin', {
          id: self.id,
          dataB64: Buffer.from(chunk).toString('base64'),
        }).then(() => cb(), cb)
      },
      final(cb) {
        invoke('git_close_stdin', { id: self.id }).then(() => cb(), cb)
      },
    })
    void this.start()
  }

  private async start() {
    const id = this.id
    let resolveDone!: (code: number) => void
    const done = new Promise<number>(r => (resolveDone = r))
    this.unlisten.push(
      await listen<{ code: number }>(`git-exit-${id}`, p => resolveDone(p.code))
    )
    this.unlisten.push(
      await listen<string>(`git-out-${id}`, b64 =>
        this.stdout.write(Buffer.from(b64, 'base64'))
      ),
      await listen<string>(`git-err-${id}`, b64 =>
        this.stderr.write(Buffer.from(b64, 'base64'))
      )
    )
    const stdin =
      this.opts.stdin === undefined
        ? null
        : Buffer.from(
            this.opts.stdin as any,
            this.opts.stdinEncoding
          ).toString('base64')
    try {
      await invoke('git_spawn', {
        id,
        program: this.program,
        args: this.args,
        cwd: this.cwd,
        env: this.opts.env ?? {},
        stdinB64: stdin,
      })
    } catch (e) {
      const err: any = new Error(String(e))
      err.code = 'ENOENT'
      this.emit('error', err)
      return
    }
    this.started = true
    const code = await done
    this.exitCode = code
    this.unlisten.forEach(u => u())
    this.emit('exit', code, null)
    // Like Node, only emit 'close' once both output streams have been fully
    // drained, so pipes never see data after the consumer has finished.
    await Promise.all([drain(this.stdout), drain(this.stderr)])
    this.emit('close', code, null)
  }

  public kill() {
    if (this.started) {
      void invoke('git_kill', { id: this.id })
    }
    return true
  }
}

