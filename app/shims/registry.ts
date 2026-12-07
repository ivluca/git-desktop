// Windows registry is irrelevant on Linux; expose inert constants/functions.
export const HKEY = {
  HKEY_CLASSES_ROOT: 0, HKEY_CURRENT_USER: 1, HKEY_LOCAL_MACHINE: 2, HKEY_USERS: 3, HKEY_CURRENT_CONFIG: 4,
}
export const RegistryValueType = { REG_SZ: 1, REG_DWORD: 4 }
export const enumerateKeys = () => []
export const enumerateValues = () => []
export const setValue = () => false
export const createKey = () => false
export const deleteKey = () => false
export const deleteValue = () => false
