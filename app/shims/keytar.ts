// Token storage through the freedesktop Secret Service (libsecret) via Rust.
// The service name is prefixed so entries never collide with the original app.
import { invoke } from './tauri-bridge'

const svc = (s: string) => `GitHub Desktop Lite: ${s}`

export const setPassword = (service: string, account: string, password: string) =>
  invoke<void>('keychain_set', { service: svc(service), account, password })

export const getPassword = (service: string, account: string) =>
  invoke<string | null>('keychain_get', { service: svc(service), account })

export const deletePassword = (service: string, account: string) =>
  invoke<boolean>('keychain_delete', { service: svc(service), account })

export default { setPassword, getPassword, deletePassword }
