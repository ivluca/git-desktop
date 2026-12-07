// path-browserify leaves `win32` null; Windows-only modules read it at load
// time, so alias it to the posix implementation (never used on Linux).
import pb from 'path-browserify'

const p: any = pb
export const win32 = p
export const posix = p
export const sep = p.sep
export const delimiter = p.delimiter
export const join = p.join
export const resolve = p.resolve
export const normalize = p.normalize
export const isAbsolute = p.isAbsolute
export const relative = p.relative
export const dirname = p.dirname
export const basename = p.basename
export const extname = p.extname
export const format = p.format
export const parse = p.parse
export default { ...p, win32: p, posix: p }
