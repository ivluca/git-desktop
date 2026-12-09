import { EventEmitter } from 'events'
import { getInit, invoke, listen } from './tauri-bridge'

// ---- ipcRenderer -----------------------------------------------------
const listeners = new Map<string, Set<Function>>()
const unlistens = new Map<string, Promise<() => void>>()

function ensureListen(channel: string) {
  if (!unlistens.has(channel)) {
    unlistens.set(
      channel,
      listen<any[]>(`ipc:${channel}`, args => {
        for (const l of listeners.get(channel) ?? []) {
          l({ sender: ipcRenderer }, ...(Array.isArray(args) ? args : [args]))
        }
      })
    )
  }
}

/** Channels handled in the renderer itself (menus, context menus). */
const localHandlers = new Map<string, (...args: any[]) => unknown>()
export function registerLocalHandler(ch: string, h: (...a: any[]) => unknown) {
  localHandlers.set(ch, h)
}
/** Deliver an event to renderer listeners as if main had sent it. */
export function emitLocal(channel: string, ...args: any[]) {
  for (const l of listeners.get(channel) ?? []) l({ sender: ipcRenderer }, ...args)
}

export const ipcRenderer = {
  invoke: (channel: string, ...args: any[]) => {
    const h = localHandlers.get(channel)
    return h ? Promise.resolve(h(...args)) : invoke('ipc_invoke', { channel, args })
  },
  send: (channel: string, ...args: any[]) => {
    const h = localHandlers.get(channel)
    if (h) {
      void Promise.resolve(h(...args))
    } else {
      void invoke('ipc_invoke', { channel, args })
    }
  },
  sendSync: (_channel: string, ..._args: any[]) => {
    throw new Error('sendSync is not supported with Tauri')
  },
  on(channel: string, l: Function) {
    if (!listeners.has(channel)) listeners.set(channel, new Set())
    listeners.get(channel)!.add(l)
    ensureListen(channel)
    return ipcRenderer
  },
  once(channel: string, l: Function) {
    const w = (...a: any[]) => {
      ipcRenderer.removeListener(channel, w)
      l(...a)
    }
    return ipcRenderer.on(channel, w)
  },
  removeListener(channel: string, l: Function) {
    listeners.get(channel)?.delete(l)
    return ipcRenderer
  },
}
export type IpcRendererEvent = { sender: unknown }

// ---- clipboard / shell ----------------------------------------------
export const clipboard = {
  writeText: (t: string) => void navigator.clipboard.writeText(t),
  readText: () => '',
}

export const shell = {
  openPath: async (p: string) => {
    await ipcRenderer.invoke('unsafe-open-directory', p)
    return ''
  },
  openExternal: async (url: string) => {
    const ok = await ipcRenderer.invoke('open-external', url)
    if (!ok) throw new Error(`Failed to open external URL: ${url}`)
  },
  showItemInFolder: (p: string) => ipcRenderer.invoke('show-item-in-folder', p),
  trashItem: (p: string) => ipcRenderer.invoke('move-to-trash', p),
}

export const webUtils = {
  getPathForFile: (f: File & { path?: string }) => f.path ?? '',
}

// ---- app -------------------------------------------------------------
export const app = new (class extends EventEmitter {
  getPath(name: string) {
    const p = getInit().paths[name]
    if (p === undefined) throw new Error(`Unknown path: ${name}`)
    return p
  }
  getVersion() {
    return getInit().version
  }
  getName() {
    return 'GitHub Desktop'
  }
})()

export { Menu, MenuItem } from './electron-menu'

/** The single main window; the menu code only needs a tiny BrowserWindow. */
let zoom = 1
export class BrowserWindow {
  static getAllWindows() {
    return [mainWindow]
  }
  static fromWebContents() {
    return mainWindow
  }
  webContents = {
    get zoomFactor() {
      return zoom
    },
    set zoomFactor(f: number) {
      zoom = f
      void invoke('ipc_invoke', { channel: 'set-window-zoom-factor', args: [f] })
    },
    toggleDevTools: () => {},
  }
  reload() {
    location.reload()
  }
}
export const mainWindow = new BrowserWindow()

export type App = typeof app
export default { ipcRenderer, clipboard, shell, app, webUtils, BrowserWindow }
