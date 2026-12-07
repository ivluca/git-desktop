/**
 * Thin wrapper over the Tauri global API (withGlobalTauri: true).
 * Everything in the renderer that used to talk to Node/Electron goes
 * through here.
 */
type Unlisten = () => void

const T = () => (window as any).__TAURI__

export function invoke<R = unknown>(cmd: string, args?: object): Promise<R> {
  return T().core.invoke(cmd, args) as Promise<R>
}

export function listen<P = unknown>(
  event: string,
  cb: (payload: P) => void
): Promise<Unlisten> {
  return T().event.listen(event, (e: { payload: P }) => cb(e.payload))
}

/** Values the Rust side computes once at startup so sync Electron-style
 *  APIs (app.getPath, app.getVersion, ...) can be answered synchronously. */
export interface IInitInfo {
  readonly version: string
  readonly platform: string
  readonly arch: string
  readonly homeDir: string
  readonly tmpDir: string
  readonly paths: Record<string, string>
  readonly env: Record<string, string>
  readonly pathSep: string
}

let init: IInitInfo | null = null

export async function loadInit(): Promise<IInitInfo> {
  init = await invoke<IInitInfo>('get_init')
  return init
}

export function getInit(): IInitInfo {
  if (init === null) {
    throw new Error('Tauri init info requested before bootstrap finished')
  }
  return init
}
