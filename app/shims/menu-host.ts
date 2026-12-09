// Runs the former main-process menu logic (main.ts) inside the renderer.
// The Linux UI draws the menu bar itself from the IMenu we publish through
// the 'app-menu' event, so no native menu is required.
import { Menu, registerLocalHandler, emitLocal, mainWindow, ipcRenderer } from './electron'
import { buildDefaultMenu, getAllMenuItems } from '../src/main-process/menu'
import { menuFromElectronMenu } from '../src/models/app-menu'
import { invoke } from './tauri-bridge'
import { showContextMenu } from './context-menu'

function sendAppMenu() {
  const m = Menu.getApplicationMenu()
  if (m) emitLocal('app-menu', menuFromElectronMenu(m as any))
}

function runItem(item: any) {
  if (!item || !item.enabled || item.visible === false) return
  if (item.click && item.role === undefined) {
    item.click({ preventDefault() {} }, mainWindow)
    return
  }
  switch (String(item.role).toLowerCase()) {
    case 'undo': case 'redo': case 'cut': case 'copy': case 'paste': case 'selectall':
      document.execCommand(String(item.role).toLowerCase())
      break
    case 'quit': case 'close':
      void invoke('ipc_invoke', { channel: 'quit-app', args: [] })
      break
    case 'togglefullscreen':
      void invoke('ipc_invoke', { channel: 'toggle-fullscreen', args: [] })
      break
    default:
      item.click?.({ preventDefault() {} }, mainWindow)
  }
}

// ---- accelerators ----------------------------------------------------
function matches(acc: string, e: KeyboardEvent) {
  const parts = acc.split('+')
  const key = parts.pop()!.toLowerCase()
  const mods = new Set(parts.map(p => p.toLowerCase()))
  const ctrl = mods.has('cmdorctrl') || mods.has('commandorcontrol') || mods.has('ctrl') || mods.has('control')
  if (ctrl !== (e.ctrlKey || e.metaKey)) return false
  if (mods.has('shift') !== e.shiftKey) return false
  if (mods.has('alt') !== e.altKey) return false
  const k = e.key.toLowerCase()
  const alias: Record<string, string> = { plus: '+', esc: 'escape', space: ' ' }
  return (alias[key] ?? key) === k || (key === '=' && k === '+' && !mods.has('shift'))
}

function installAccelerators() {
  window.addEventListener('keydown', e => {
    const menu = Menu.getApplicationMenu()
    if (!menu) return
    for (const item of getAllMenuItems(menu as any) as any) {
      if (item.accelerator && item.enabled && item.visible !== false && matches(item.accelerator, e)) {
        e.preventDefault()
        runItem(item)
        return
      }
    }
  })
}

export function installMenuHost() {
  Menu.setApplicationMenu(
    buildDefaultMenu({
      selectedShell: null,
      selectedExternalEditor: null,
      askForConfirmationOnRepositoryRemoval: false,
      askForConfirmationOnForcePush: false,
    }) as any
  )

  registerLocalHandler('get-app-menu', () => sendAppMenu())

  registerLocalHandler('update-preferred-app-menu-item-labels', (labels: any) => {
    const newMenu = buildDefaultMenu(labels) as any
    const current = Menu.getApplicationMenu() as any
    if (current === null) {
      Menu.setApplicationMenu(newMenu)
      sendAppMenu()
      return
    }
    let changed = false
    for (const n of getAllMenuItems(newMenu) as any) {
      if (!n.id) continue
      const c = current.getMenuItemById(n.id)
      if (!c) changed = true
      else {
        if (c.label !== n.label) changed = true
        if (c.enabled !== n.enabled) {
          n.enabled = c.enabled
          changed = true
        }
      }
    }
    if (changed) {
      Menu.setApplicationMenu(newMenu)
      sendAppMenu()
    }
  })

  registerLocalHandler('execute-menu-item-by-id', (id: string) => {
    runItem((Menu.getApplicationMenu() as any)?.getMenuItemById(id))
  })

  registerLocalHandler('update-menu-state', (items: any[]) => {
    const current = Menu.getApplicationMenu() as any
    if (!current) return
    let changed = false
    for (const { id, state } of items) {
      const mi = current.getMenuItemById(id)
      if (!mi) throw new Error(`Unknown menu id: ${id}`)
      if (state.enabled !== undefined && mi.enabled !== state.enabled) {
        mi.enabled = state.enabled
        changed = true
      }
    }
    if (changed) sendAppMenu()
  })

  registerLocalHandler('show-contextual-menu', (items: any[]) => showContextMenu(items))
  registerLocalHandler('set-native-theme-source', () => {})
  void ipcRenderer
  installAccelerators()
}
