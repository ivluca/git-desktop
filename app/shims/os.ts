import { getInit } from './tauri-bridge'
export const EOL = '\n'
export const platform = () => 'linux'
export const arch = () => getInit().arch
export const homedir = () => getInit().homeDir
export const tmpdir = () => getInit().tmpDir
export const release = () => '6.0.0'
export const type = () => 'Linux'
export const cpus = () => []
export default { EOL, platform, arch, homedir, tmpdir, release, type, cpus }
