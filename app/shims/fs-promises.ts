import { promises } from './fs'
export const { readFile, writeFile, access, mkdir, unlink, readdir, stat, mkdtemp, rmdir } = promises
export default promises
