// DOM-drawn context menu. Resolves with the index path of the clicked item
// (matching the contract of the old native 'show-contextual-menu'), or null.
interface Item {
  label?: string
  type?: string
  enabled?: boolean
  role?: string
  submenu?: Item[]
}

const editItems: Item[] = [
  { label: 'Cut', role: 'cut' },
  { label: 'Copy', role: 'copy' },
  { label: 'Paste', role: 'paste' },
  { label: 'Select all', role: 'selectall' },
]

export function showContextMenu(items: Item[]): Promise<number[] | null> {
  return new Promise(resolve => {
    const expanded = items.flatMap(i => (String(i.role).toLowerCase() === 'editmenu' ? editItems : [i]))
    const layers: HTMLElement[] = []
    const close = (r: number[] | null) => {
      layers.forEach(l => l.remove())
      window.removeEventListener('mousedown', outside, true)
      window.removeEventListener('keydown', onKey, true)
      resolve(r)
    }
    const outside = (e: MouseEvent) => {
      if (!layers.some(l => l.contains(e.target as Node))) close(null)
    }
    const onKey = (e: KeyboardEvent) => e.key === 'Escape' && close(null)

    const build = (list: Item[], path: number[], x: number, y: number) => {
      const el = document.createElement('div')
      Object.assign(el.style, {
        position: 'fixed', zIndex: '100000', minWidth: '180px', padding: '4px 0',
        background: 'var(--box-background-color, #fff)', color: 'var(--text-color, #24292e)',
        border: '1px solid var(--box-border-color, #d0d7de)', borderRadius: '6px',
        boxShadow: '0 4px 16px rgba(0,0,0,.25)', font: 'var(--font-size, 12px) var(--font-family-sans-serif, sans-serif)',
      })
      list.forEach((it, idx) => {
        if (it.type === 'separator') {
          const hr = document.createElement('div')
          hr.style.cssText = 'height:1px;margin:4px 0;background:var(--box-border-color,#d0d7de)'
          el.appendChild(hr)
          return
        }
        const row = document.createElement('div')
        row.textContent = (it.label ?? '').replace(/&(.)/g, '$1') + (it.submenu ? '  ›' : '')
        const enabled = it.enabled !== false
        row.style.cssText = `padding:4px 16px;cursor:default;opacity:${enabled ? 1 : 0.5}`
        row.onmouseenter = () => {
          row.style.background = enabled ? 'var(--button-background, #0366d6)' : ''
          row.style.color = enabled ? 'var(--button-text-color, #fff)' : ''
          while (layers.length > path.length + 1) layers.pop()!.remove()
          if (it.submenu && enabled) {
            const r = row.getBoundingClientRect()
            build(it.submenu, [...path, idx], r.right, r.top)
          }
        }
        row.onmouseleave = () => { row.style.background = ''; row.style.color = '' }
        row.onclick = () => {
          if (!enabled || it.submenu) return
          if (it.role && editItems.some(e => e.role === it.role)) {
            close(null)
            document.execCommand(it.role)
          } else {
            close([...path, idx])
          }
        }
        el.appendChild(row)
      })
      document.body.appendChild(el)
      const r = el.getBoundingClientRect()
      el.style.left = `${Math.max(0, Math.min(x, window.innerWidth - r.width))}px`
      el.style.top = `${Math.max(0, Math.min(y, window.innerHeight - r.height))}px`
      layers.push(el)
    }

    const pos = (window as any).__lastMouse ?? { x: 100, y: 100 }
    build(expanded, [], pos.x, pos.y)
    window.addEventListener('mousedown', outside, true)
    window.addEventListener('keydown', onKey, true)
  })
}

window.addEventListener('contextmenu', e => ((window as any).__lastMouse = { x: e.clientX, y: e.clientY }), true)
window.addEventListener('mousemove', e => ((window as any).__lastMouse = { x: e.clientX, y: e.clientY }), true)
