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
window.fetch = async (input: RequestInfo | URL, init?: RequestInit) => {
  const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url
  if (/^https?:\/\//i.test(url) && !url.startsWith(location.origin)) {
    const hdrs: Record<string, string> = {}
    if (init?.headers) {
      new Headers(init.headers).forEach((v, k) => (hdrs[k] = v))
    }
    const body =
      init?.body == null
        ? null
        : typeof init.body === 'string'
        ? init.body
        : new TextDecoder().decode(init.body as ArrayBuffer)
    const r = await invoke<{ status: number; headers: Record<string, string>; bodyB64: string }>(
      'http_fetch',
      { url, method: init?.method ?? 'GET', headers: hdrs, body }
    )
    const bin = Uint8Array.from(atob(r.bodyB64), c => c.charCodeAt(0))
    // reqwest already decompresses the body; strip headers that would confuse Response/WebKit.
    const safeHeaders = new Headers()
    for (const [k, v] of Object.entries(r.headers)) {
      const kl = k.toLowerCase()
      if (kl !== 'content-encoding' && kl !== 'content-length' && kl !== 'transfer-encoding') {
        try { safeHeaders.set(k, v) } catch {}
      }
    }
    return new Response(bin, { status: r.status, headers: safeHeaders })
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
for (const lvl of ['error', 'warn'] as const) {
  const orig = console[lvl]
  console[lvl] = (...a: unknown[]) => {
    report(`console.${lvl}`, a.map(x => (x instanceof Error ? fmt(x) : String(x))).join(' '))
    orig.apply(console, a)
  }
}

// Sync Electron-style APIs (app.getPath, ...) rely on init info, so load it
// before evaluating the real renderer entry.
loadInit()
  .then(i => {
    ;(window as any).__APP_DIR__ = i.homeDir
    if (typeof process !== 'undefined' && !process.arch) {
      const archMap: Record<string, string> = {
        x86_64: 'x64',
        aarch64: 'arm64',
      }
      ;(process as any).arch = archMap[i.arch] ?? i.arch
    }
    const r = document.documentElement.style
    if ((i as any).systemFont) {
      r.setProperty('--font-family-sans-serif', `'${(i as any).systemFont}', system-ui, sans-serif`)
    }
    r.setProperty('--font-family-monospace', `'JetBrains Mono', '${(i as any).monoFont ?? 'monospace'}', monospace`)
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
