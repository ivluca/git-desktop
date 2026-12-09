import { getInit, invoke, listen, loadInit } from './tauri-bridge'

// WebKitGTK lacks a few APIs Chromium/Node provide.
const w = window as any
if (!w.setImmediate) {
  w.setImmediate = (f: (...a: unknown[]) => void, ...a: unknown[]) => setTimeout(f, 0, ...a)
  w.clearImmediate = (id: number) => clearTimeout(id)
}
if (!w.requestIdleCallback) {
  w.requestIdleCallback = (cb: (d: { didTimeout: boolean; timeRemaining: () => number }) => void) => {
    const start = Date.now()
    return setTimeout(
      () => cb({ didTimeout: false, timeRemaining: () => Math.max(0, 50 - (Date.now() - start)) }),
      1
    )
  }
  w.cancelIdleCallback = (id: number) => clearTimeout(id)
}

// WebKit enforces CORS for tauri://localhost, which Electron did not. Route
// cross-origin http(s) requests through the Rust HTTP client instead.
const nativeFetch = window.fetch.bind(window)
window.fetch = (input: RequestInfo | URL, init?: RequestInit) => {
  const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url
  const http = (window as any).__TAURI__?.http
  if (http && /^https?:\/\//i.test(url) && !url.startsWith(location.origin)) {
    return http.fetch(input, init)
  }
  return nativeFetch(input, init)
}

// Forward renderer errors to the Rust stderr so failures are visible
// without opening devtools.
const fmt = (e: any) =>
  e && typeof e === 'object' ? `${e.name}: ${e.message}\n${e.stack ?? ''}` : String(e)
const report = (kind: string, msg: unknown) =>
  void invoke('js_log', { kind, msg: String(msg) }).catch(() => {})
window.addEventListener('error', e =>
  report('error', `${e.message} @ ${e.filename}:${e.lineno}\n${e.error?.stack ?? ''}`)
)
window.addEventListener('unhandledrejection', e =>
  report('rejection', fmt(e.reason))
)
const origError = console.error
console.error = (...a: unknown[]) => {
  report('console.error', a.map(x => (x instanceof Error ? fmt(x) : String(x))).join(' '))
  origError.apply(console, a)
}

// Sync Electron-style APIs (app.getPath, ...) rely on init info, so load it
// before evaluating the real renderer entry.
loadInit()
  .then(i => {
    ;(window as any).__APP_DIR__ = i.homeDir
    const r = document.documentElement.style
    if ((i as any).systemFont) {
      r.setProperty('--font-family-sans-serif', `'${(i as any).systemFont}', system-ui, sans-serif`)
    }
    if ((i as any).monoFont) {
      r.setProperty('--font-family-monospace', `'${(i as any).monoFont}', monospace`)
    }
  })
  .then(() => import('./menu-host').then(m => m.installMenuHost()))
  .then(() => import('../src/ui/index'))
  .then(async () => {
    const { parseAppURL } = await import('../src/lib/parse-app-url')
    const { emitLocal } = await import('./electron')
    await listen<string>('url-action-raw', url => {
      emitLocal('url-action', parseAppURL(url))
    })
  })
  .then(() => {
    if (getInit().env.GHD_SELFTEST) {
      void import('./selftest').then(m => m.run(report))
    }
  })
  .catch(e => report('bootstrap', fmt(e)))
