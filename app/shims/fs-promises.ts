import { promises } from './fs'
export const { readFile, writeFile, access, mkdir, unlink, readdir, stat, mkdtemp, rmdir, open } = promises
export default promises
