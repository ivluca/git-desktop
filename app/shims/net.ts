// TODO(phase 3): the Node credential trampoline server is replaced by a Rust
// askpass helper. Until then this inert server never accepts connections, so
// git credential prompts via the trampoline are unavailable.
export type AddressInfo = { port: number; address: string }
export type Server = any
export type Socket = any

export function createServer(_onConnection?: unknown): any {
  const handlers = new Map<string, Function[]>()
  const server: any = {
    unref: () => server,
    on: (e: string, f: Function) => (handlers.set(e, [...(handlers.get(e) ?? []), f]), server),
    removeAllListeners: (e?: string) => (e ? handlers.delete(e) : handlers.clear(), server),
    listen: (_port: number, _host: string, cb?: () => void) => (setTimeout(() => cb?.(), 0), server),
    address: () => ({ port: 0, address: '127.0.0.1' }),
    close: () => server,
  }
  return server
}
