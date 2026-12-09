// Placeholder for native Node modules not available in the webview.
// Real functionality is provided by Rust commands (see plan, phase 4).
const handler: ProxyHandler<any> = {
  get: (_t, k) => (k === '__esModule' ? false : () => Promise.resolve(null)),
}
export default new Proxy({}, handler)
