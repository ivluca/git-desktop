// Legacy `url` API from the polyfill plus the WHATWG helpers Node provides.
// eslint-disable-next-line import/no-extraneous-dependencies
import * as legacy from 'url/url.js'

export const parse = (legacy as any).parse
export const format = (legacy as any).format
export const resolve = (legacy as any).resolve
export const URL = globalThis.URL
export const URLSearchParams = globalThis.URLSearchParams

export function pathToFileURL(path: string): URL {
  // Bundled resources (static/, emoji/, highlighter.js) live next to the app
  // and are served from the webview origin rather than the filesystem.
  const base = (window as any).__APP_DIR__ as string | undefined
  if (base && path.startsWith(base + '/')) {
    return new globalThis.URL(`${location.origin}/${encodeURI(path.slice(base.length + 1))}`)
  }
  return new globalThis.URL('file://' + encodeURI(path).replace(/[?#]/g, encodeURIComponent))
}
export function fileURLToPath(u: string | URL): string {
  return decodeURIComponent(new globalThis.URL(u.toString()).pathname)
}
export default { parse, format, resolve, URL, URLSearchParams, pathToFileURL, fileURLToPath }
