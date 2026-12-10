import * as React from 'react'
import { clipboard, shell } from 'electron'
import type { Terminal as XTerm, ITheme } from '@xterm/xterm'
import type { FitAddon } from '@xterm/addon-fit'
import { invoke, listen } from '../../../shims/tauri-bridge'
import { TerminalCursorStyle } from '../../lib/app-state'
import { showContextualMenu } from '../../lib/menu-item'
import { Octicon } from '../octicons'
import * as octicons from '../octicons/octicons.generated'

interface ITerminalPanelProps {
  readonly isOpen: boolean
  readonly repositoryPath: string | null
  readonly repositoryName: string | null
  readonly shell: string
  readonly fontFamily: string
  readonly fontSize: number
  readonly cursorStyle: TerminalCursorStyle
  readonly cursorBlink: boolean
  readonly onClose: () => void
}

interface ITerminalTab {
  readonly id: string
  readonly title: string
  readonly cwd: string | null
  ptyId: string | null
  exited: boolean
  initializing: boolean
  terminal: XTerm | null
  fitAddon: FitAddon | null
  hostElement: HTMLDivElement | null
  resizeObserver: ResizeObserver | null
}

interface ITerminalPanelState {
  readonly tabs: ReadonlyArray<ITerminalTab>
  readonly activeTabId: string | null
  readonly height: number
  readonly isMaximized: boolean
}

interface IPtyDataPayload {
  readonly id: string
  readonly data: string
}

interface IPtyExitPayload {
  readonly id: string
}

const DARK_THEME: ITheme = {
  background: '#161b22',
  foreground: '#e6edf3',
  cursor: '#58a6ff',
  cursorAccent: '#161b22',
  selectionBackground: 'rgba(56, 139, 253, 0.35)',
  black: '#484f58',
  red: '#ff7b72',
  green: '#3fb950',
  yellow: '#d29922',
  blue: '#58a6ff',
  magenta: '#bc8cff',
  cyan: '#39c5cf',
  white: '#b1bac4',
  brightBlack: '#6e7681',
  brightRed: '#ffa198',
  brightGreen: '#56d364',
  brightYellow: '#e3b341',
  brightBlue: '#79c0ff',
  brightMagenta: '#d2a8ff',
  brightCyan: '#56d4dd',
  brightWhite: '#f0f6fc',
}

const LIGHT_THEME: ITheme = {
  background: '#ffffff',
  foreground: '#24292f',
  cursor: '#0969da',
  cursorAccent: '#ffffff',
  selectionBackground: 'rgba(9, 105, 218, 0.25)',
  black: '#24292f',
  red: '#cf222e',
  green: '#116329',
  yellow: '#4d2d00',
  blue: '#0969da',
  magenta: '#8250df',
  cyan: '#1b7c83',
  white: '#6e7781',
  brightBlack: '#57606a',
  brightRed: '#a40e26',
  brightGreen: '#1a7f37',
  brightYellow: '#633c01',
  brightBlue: '#218bff',
  brightMagenta: '#a475f9',
  brightCyan: '#3192aa',
  brightWhite: '#8c959f',
}

const DEFAULT_PANEL_HEIGHT = 280
const MIN_PANEL_HEIGHT = 160
const DEFAULT_FONT_FAMILY = 'monospace'

function resolveFontFamily(fontFamily: string): string {
  return fontFamily.trim().length > 0 ? fontFamily.trim() : DEFAULT_FONT_FAMILY
}

function isDarkTheme(): boolean {
  return document.body.classList.contains('theme-dark')
}

function getCurrentTheme(): ITheme {
  return isDarkTheme() ? DARK_THEME : LIGHT_THEME
}

function decodeBase64Bytes(encoded: string): Uint8Array {
  const binary = atob(encoded)
  const bytes = new Uint8Array(binary.length)
  for (let i = 0; i < binary.length; i++) {
    bytes[i] = binary.charCodeAt(i)
  }
  return bytes
}

export class TerminalPanel extends React.Component<
  ITerminalPanelProps,
  ITerminalPanelState
> {
  private nextTabNumber = 1
  private unmounted = false
  private unlistenData: (() => void) | null = null
  private unlistenExit: (() => void) | null = null
  private themeObserver: MutationObserver | null = null
  private dragStartY: number | null = null
  private dragStartHeight = DEFAULT_PANEL_HEIGHT

  public constructor(props: ITerminalPanelProps) {
    super(props)

    this.state = {
      tabs: [],
      activeTabId: null,
      height: DEFAULT_PANEL_HEIGHT,
      isMaximized: false,
    }
  }

  public async componentDidMount() {
    this.unlistenData = await listen<IPtyDataPayload>(
      'pty-data',
      this.onPtyData
    )
    this.unlistenExit = await listen<IPtyExitPayload>(
      'pty-exit',
      this.onPtyExit
    )

    if (this.unmounted) {
      this.unlistenData?.()
      this.unlistenExit?.()
      return
    }

    this.themeObserver = new MutationObserver(() => {
      const theme = getCurrentTheme()
      for (const tab of this.state.tabs) {
        if (tab.terminal !== null) {
          tab.terminal.options.theme = theme
        }
      }
    })
    this.themeObserver.observe(document.body, {
      attributes: true,
      attributeFilter: ['class'],
    })

    if (this.props.isOpen && this.state.tabs.length === 0) {
      this.createTab()
    }
  }

  public componentDidUpdate(
    prevProps: ITerminalPanelProps,
    prevState: ITerminalPanelState
  ) {
    if (this.props.isOpen && !prevProps.isOpen) {
      if (this.state.tabs.length === 0) {
        this.createTab()
      } else {
        window.requestAnimationFrame(() => {
          this.fitActiveTab(true)
        })
      }
    }

    if (
      prevProps.fontFamily !== this.props.fontFamily ||
      prevProps.fontSize !== this.props.fontSize ||
      prevProps.cursorStyle !== this.props.cursorStyle ||
      prevProps.cursorBlink !== this.props.cursorBlink
    ) {
      const resolvedFont = resolveFontFamily(this.props.fontFamily)
      for (const tab of this.state.tabs) {
        if (tab.terminal !== null) {
          tab.terminal.options.fontFamily = resolvedFont
          tab.terminal.options.fontSize = this.props.fontSize
          tab.terminal.options.cursorStyle = this.props.cursorStyle
          tab.terminal.options.cursorBlink = this.props.cursorBlink
        }
      }
      if (this.props.isOpen) {
        window.requestAnimationFrame(() => {
          this.fitActiveTab(false)
        })
      }
    }

    if (
      this.props.isOpen &&
      (prevState.activeTabId !== this.state.activeTabId ||
        prevState.height !== this.state.height ||
        prevState.isMaximized !== this.state.isMaximized)
    ) {
      window.requestAnimationFrame(() => {
        this.fitActiveTab(prevState.activeTabId !== this.state.activeTabId)
      })
    }
  }

  public componentWillUnmount() {
    this.unmounted = true
    this.unlistenData?.()
    this.unlistenExit?.()
    this.themeObserver?.disconnect()
    window.removeEventListener('mousemove', this.onResizeMouseMove)
    window.removeEventListener('mouseup', this.onResizeMouseUp)

    for (const tab of this.state.tabs) {
      this.disposeTabResources(tab)
    }
  }

  private onPtyData = (payload: IPtyDataPayload) => {
    const tab = this.state.tabs.find(t => t.ptyId === payload.id)
    if (tab?.terminal != null) {
      tab.terminal.write(decodeBase64Bytes(payload.data))
    }
  }

  private onPtyExit = (payload: IPtyExitPayload) => {
    const tab = this.state.tabs.find(t => t.ptyId === payload.id)
    if (tab === undefined || tab.exited) {
      return
    }
    tab.exited = true
    tab.ptyId = null
    this.closeTab(tab.id)
  }

  private createTab = () => {
    const tabNumber = this.nextTabNumber++
    const id = `term-${tabNumber}`
    const title = this.props.repositoryName ?? 'Shell'

    const newTab: ITerminalTab = {
      id,
      title,
      cwd: this.props.repositoryPath,
      ptyId: null,
      exited: false,
      initializing: false,
      terminal: null,
      fitAddon: null,
      hostElement: null,
      resizeObserver: null,
    }

    this.setState(
      prev => ({
        tabs: [...prev.tabs, newTab],
        activeTabId: id,
      })
    )
  }

  private async initializeTab(tab: ITerminalTab) {
    if (
      this.unmounted ||
      tab.hostElement === null ||
      tab.terminal !== null ||
      tab.initializing
    ) {
      return
    }
    tab.initializing = true

    try {
      const [{ Terminal }, { FitAddon }, { WebLinksAddon }] =
        await Promise.all([
          import('@xterm/xterm'),
          import('@xterm/addon-fit'),
          import('@xterm/addon-web-links'),
        ])

      if (this.unmounted || tab.hostElement === null) {
        tab.initializing = false
        return
      }

      const terminal = new Terminal({
        cursorBlink: this.props.cursorBlink,
        cursorStyle: this.props.cursorStyle,
        fontSize: this.props.fontSize,
        fontFamily: resolveFontFamily(this.props.fontFamily),
        lineHeight: 1.25,
        scrollback: 10000,
        theme: getCurrentTheme(),
        allowProposedApi: true,
      })

      const fitAddon = new FitAddon()
      const webLinksAddon = new WebLinksAddon((_event, uri) => {
        void shell.openExternal(uri)
      })

      terminal.loadAddon(fitAddon)
      terminal.loadAddon(webLinksAddon)

      terminal.attachCustomKeyEventHandler(event => {
        if (event.type !== 'keydown') {
          return true
        }

        const key = event.key.toLowerCase()
        const isCtrlShift = event.ctrlKey && event.shiftKey && !event.altKey
        const isMacCmd = __DARWIN__ && event.metaKey && !event.ctrlKey

        if ((isCtrlShift && key === 'c') || (isMacCmd && key === 'c')) {
          const selection = terminal.getSelection()
          if (selection.length > 0) {
            clipboard.writeText(selection)
            terminal.clearSelection()
            return false
          }
          return !isCtrlShift
        }

        if ((isCtrlShift && key === 'v') || (isMacCmd && key === 'v')) {
          const text = clipboard.readText()
          if (text.length > 0 && tab.ptyId !== null) {
            void invoke('pty_write', { id: tab.ptyId, data: text })
          }
          return false
        }

        // Let global terminal toggle shortcuts (Ctrl+` / Ctrl+Shift+`) bubble to window
        if (event.ctrlKey && !event.altKey && event.code === 'Backquote') {
          return false
        }

        return true
      })

      terminal.open(tab.hostElement)
      fitAddon.fit()

      terminal.onData(data => {
        if (tab.ptyId !== null) {
          void invoke('pty_write', { id: tab.ptyId, data }).catch(err => {
            console.error('pty_write failed:', err)
          })
        }
      })

      const resizeObserver = new ResizeObserver(() => {
        if (!this.props.isOpen || this.state.activeTabId !== tab.id) {
          return
        }
        this.fitTab(tab)
      })
      resizeObserver.observe(tab.hostElement)

      tab.terminal = terminal
      tab.fitAddon = fitAddon
      tab.resizeObserver = resizeObserver
      tab.initializing = false

      const ptyId = await invoke<string>('pty_spawn', {
        cwd: tab.cwd,
        cols: terminal.cols || 80,
        rows: terminal.rows || 24,
        shell: this.props.shell.trim() || null,
      })

      if (this.unmounted || !this.state.tabs.some(t => t.id === tab.id)) {
        void invoke('pty_kill', { id: ptyId })
        return
      }

      tab.ptyId = ptyId
      this.fitTab(tab)
      terminal.focus()
    } catch (err) {
      tab.initializing = false
      console.error('Failed to initialize terminal tab:', err)
      tab.terminal?.write(
        `\r\n\x1b[31mFailed to start terminal: ${String(err)}\x1b[0m\r\n`
      )
    }
  }

  private fitTab(tab: ITerminalTab) {
    if (
      tab.fitAddon === null ||
      tab.terminal === null ||
      tab.hostElement === null ||
      tab.hostElement.offsetParent === null
    ) {
      return
    }
    try {
      tab.fitAddon.fit()
      if (tab.ptyId !== null) {
        void invoke('pty_resize', {
          id: tab.ptyId,
          cols: tab.terminal.cols,
          rows: tab.terminal.rows,
        })
      }
    } catch {
      // Ignore fit errors during transient layout transitions
    }
  }

  private fitActiveTab(focus: boolean) {
    const active = this.state.tabs.find(t => t.id === this.state.activeTabId)
    if (active === undefined) {
      return
    }
    this.fitTab(active)
    if (focus && active.terminal !== null) {
      active.terminal.focus()
    }
  }

  private disposeTabResources(tab: ITerminalTab) {
    tab.resizeObserver?.disconnect()
    tab.resizeObserver = null
    if (tab.ptyId !== null) {
      const id = tab.ptyId
      tab.ptyId = null
      void invoke('pty_kill', { id })
    }
    tab.terminal?.dispose()
    tab.terminal = null
    tab.fitAddon = null
  }

  private closeTab = (tabId: string, event?: React.MouseEvent) => {
    event?.stopPropagation()

    const target = this.state.tabs.find(t => t.id === tabId)
    if (target !== undefined) {
      this.disposeTabResources(target)
    }

    this.setState(
      prev => {
        const remaining = prev.tabs.filter(t => t.id !== tabId)
        let nextActive = prev.activeTabId
        if (nextActive === tabId) {
          nextActive =
            remaining.length > 0 ? remaining[remaining.length - 1].id : null
        }
        return {
          tabs: remaining,
          activeTabId: nextActive,
        }
      },
      () => {
        if (this.state.tabs.length === 0) {
          this.props.onClose()
        }
      }
    )
  }

  private onClearClick = () => {
    const active = this.state.tabs.find(t => t.id === this.state.activeTabId)
    active?.terminal?.clear()
    active?.terminal?.focus()
  }

  private onToggleMaximize = () => {
    this.setState(prev => ({ isMaximized: !prev.isMaximized }))
  }

  private onResizeMouseDown = (event: React.MouseEvent) => {
    if (this.state.isMaximized) {
      return
    }
    event.preventDefault()
    this.dragStartY = event.clientY
    this.dragStartHeight = this.state.height
    window.addEventListener('mousemove', this.onResizeMouseMove)
    window.addEventListener('mouseup', this.onResizeMouseUp)
  }

  private onResizeMouseMove = (event: MouseEvent) => {
    if (this.dragStartY === null) {
      return
    }
    const delta = this.dragStartY - event.clientY
    const maxHeight = Math.max(MIN_PANEL_HEIGHT, window.innerHeight - 100)
    const nextHeight = Math.min(
      maxHeight,
      Math.max(MIN_PANEL_HEIGHT, this.dragStartHeight + delta)
    )
    this.setState({ height: nextHeight })
  }

  private onResizeMouseUp = () => {
    this.dragStartY = null
    window.removeEventListener('mousemove', this.onResizeMouseMove)
    window.removeEventListener('mouseup', this.onResizeMouseUp)
  }

  private onTerminalContextMenu = (
    tab: ITerminalTab,
    event: React.MouseEvent
  ) => {
    event.preventDefault()
    const selection = tab.terminal?.getSelection() ?? ''
    showContextualMenu([
      {
        label: 'Copy',
        enabled: selection.length > 0,
        action: () => {
          if (selection.length > 0) {
            clipboard.writeText(selection)
            tab.terminal?.clearSelection()
          }
        },
      },
      {
        label: 'Paste',
        action: () => {
          const text = clipboard.readText()
          if (text.length > 0 && tab.ptyId !== null) {
            void invoke('pty_write', { id: tab.ptyId, data: text })
          }
          tab.terminal?.focus()
        },
      },
      { type: 'separator' },
      {
        label: 'Clear',
        action: () => {
          tab.terminal?.clear()
          tab.terminal?.focus()
        },
      },
    ])
  }

  private onTabSelectClick = (event: React.MouseEvent<HTMLButtonElement>) => {
    const tabId = event.currentTarget.dataset.tabId
    if (tabId !== undefined) {
      this.setState({ activeTabId: tabId }, () => {
        const tab = this.state.tabs.find(t => t.id === tabId)
        tab?.terminal?.focus()
      })
    }
  }

  private onTabCloseClick = (event: React.MouseEvent<HTMLButtonElement>) => {
    const tabId = event.currentTarget.dataset.tabId
    if (tabId !== undefined) {
      this.closeTab(tabId, event)
    }
  }

  private onInstanceContextMenu = (
    event: React.MouseEvent<HTMLDivElement>
  ) => {
    const tabId = event.currentTarget.dataset.tabId
    const tab = this.state.tabs.find(t => t.id === tabId)
    if (tab !== undefined) {
      this.onTerminalContextMenu(tab, event)
    }
  }

  private bindTabHost = (tab: ITerminalTab) => (el: HTMLDivElement | null) => {
    tab.hostElement = el
    if (
      el !== null &&
      tab.terminal === null &&
      !tab.initializing &&
      this.props.isOpen
    ) {
      void this.initializeTab(tab)
    }
  }

  public render() {
    const { isOpen, onClose } = this.props
    const { tabs, activeTabId, height, isMaximized } = this.state

    const panelStyle: React.CSSProperties = {
      display: isOpen ? 'flex' : 'none',
      height: isMaximized ? 'calc(100vh - 96px)' : `${height}px`,
    }

    return (
      <div className="terminal-panel" style={panelStyle}>
        <button
          type="button"
          className="terminal-resize-handle"
          aria-label="Resize terminal panel"
          onMouseDown={this.onResizeMouseDown}
        />

        <div className="terminal-header">
          <div className="terminal-tabs" role="tablist">
            {tabs.map(tab => {
              const isActive = tab.id === activeTabId
              return (
                <div
                  key={tab.id}
                  className={`terminal-tab ${isActive ? 'active' : ''} ${
                    tab.exited ? 'exited' : ''
                  }`}
                >
                  <button
                    type="button"
                    role="tab"
                    aria-selected={isActive}
                    data-tab-id={tab.id}
                    className="terminal-tab-select"
                    onClick={this.onTabSelectClick}
                  >
                    <Octicon symbol={octicons.terminal} />
                    <span className="terminal-tab-title">{tab.title}</span>
                  </button>
                  <button
                    type="button"
                    data-tab-id={tab.id}
                    className="terminal-tab-close"
                    aria-label={`Close ${tab.title}`}
                    onClick={this.onTabCloseClick}
                  >
                    <Octicon symbol={octicons.x} />
                  </button>
                </div>
              )
            })}

            <button
              type="button"
              className="terminal-action-button"
              aria-label="New terminal tab"
              onClick={this.createTab}
            >
              <Octicon symbol={octicons.plus} />
            </button>
          </div>

          <div className="terminal-actions">
            <button
              type="button"
              className="terminal-action-button"
              aria-label="Clear terminal"
              onClick={this.onClearClick}
            >
              <Octicon symbol={octicons.trash} />
            </button>
            <button
              type="button"
              className="terminal-action-button"
              aria-label={
                isMaximized ? 'Restore terminal size' : 'Maximize terminal'
              }
              onClick={this.onToggleMaximize}
            >
              <Octicon
                symbol={
                  isMaximized ? octicons.screenNormal : octicons.screenFull
                }
              />
            </button>
            <button
              type="button"
              className="terminal-action-button"
              aria-label="Hide terminal"
              onClick={onClose}
            >
              <Octicon symbol={octicons.chevronDown} />
            </button>
          </div>
        </div>

        <div className="terminal-body">
          {tabs.map(tab => {
            const isActive = tab.id === activeTabId
            return (
              <div
                key={tab.id}
                ref={this.bindTabHost(tab)}
                data-tab-id={tab.id}
                className="terminal-instance"
                style={{ display: isActive ? 'block' : 'none' }}
                onContextMenu={this.onInstanceContextMenu}
              />
            )
          })}
        </div>
      </div>
    )
  }
}
