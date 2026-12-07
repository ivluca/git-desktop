import { promises } from './fs'
export const { readFile, writeFile, access, mkdir, unlink, readdir, stat } = promises
export default promises
