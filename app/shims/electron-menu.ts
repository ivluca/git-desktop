// Minimal in-renderer implementation of Electron's Menu / MenuItem, enough
// for build-default-menu.ts and models/app-menu.ts.
export class MenuItem {
  [k: string]: any
  id?: string
  label?: string
  type: string = 'normal'
  enabled = true
  visible = true
  checked = false
  role?: string
  accelerator?: string
  submenu?: Menu
  click: (...args: any[]) => void = () => {}

  constructor(opts: any) {
    Object.assign(this, opts)
    if (opts.submenu) {
      this.submenu = opts.submenu instanceof Menu ? opts.submenu : Menu.buildFromTemplate(opts.submenu)
      this.type = 'submenu'
    }
    // Electron fills in default labels for role-only items.
    if (this.label === undefined) {
      const role = String(opts.role ?? '')
      const names: Record<string, string> = {
        togglefullscreen: 'Toggle Full Screen', selectall: 'Select All', quit: 'Quit',
        close: 'Close', minimize: 'Minimize', zoom: 'Zoom', front: 'Bring All to Front',
      }
      this.label = names[role.toLowerCase()] ?? (role ? role[0].toUpperCase() + role.slice(1) : '')
    }
    if (opts.enabled === undefined) this.enabled = true
    if (opts.visible === undefined) this.visible = true
  }
}

let appMenu: Menu | null = null

export class Menu {
  items: MenuItem[] = []

  static buildFromTemplate(t: ReadonlyArray<any>): Menu {
    const m = new Menu()
    for (const o of t) m.append(new MenuItem(o))
    return m
  }
  static setApplicationMenu(m: Menu | null) {
    appMenu = m
  }
  static getApplicationMenu() {
    return appMenu
  }
  append(i: MenuItem) {
    this.items.push(i)
  }
  getMenuItemById(id: string): MenuItem | null {
    for (const i of this.items) {
      if (i.id === id) return i
      const r = i.submenu?.getMenuItemById(id)
      if (r) return r
    }
    return null
  }
  popup() {}
}
