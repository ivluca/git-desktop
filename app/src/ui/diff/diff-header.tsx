import * as React from 'react'
import { clipboard } from 'electron'
import { PathLabel } from '../lib/path-label'
import { AppFileStatus } from '../../models/status'
import { IDiff, DiffType } from '../../models/diff'
import { Octicon, iconForStatus } from '../octicons'
import * as octicons from '../octicons/octicons.generated'
import { mapStatus } from '../../lib/status'
import { isMarkdownFile, MarkdownViewMode } from './markdown-diff'

interface IDiffHeaderProps {
  readonly path: string
  readonly status: AppFileStatus
  readonly diff: IDiff | null

  /** How Markdown files should be displayed (diff, split, or preview). */
  readonly markdownViewMode?: MarkdownViewMode

  /** Called when the user switches Markdown view mode. */
  readonly onMarkdownViewModeChanged?: (mode: MarkdownViewMode) => void
}

interface IDiffHeaderState {
  readonly copiedPath: boolean
}

/** Displays information about a file */
export class DiffHeader extends React.Component<
  IDiffHeaderProps,
  IDiffHeaderState
> {
  private copiedTimeoutId: number | null = null

  public constructor(props: IDiffHeaderProps) {
    super(props)
    this.state = { copiedPath: false }
  }

  public componentDidMount() {
    window.addEventListener('keydown', this.onWindowKeyDown)
  }

  public componentWillUnmount() {
    window.removeEventListener('keydown', this.onWindowKeyDown)
    if (this.copiedTimeoutId !== null) {
      window.clearTimeout(this.copiedTimeoutId)
    }
  }

  private canToggleMarkdownView(): boolean {
    const { path, diff, onMarkdownViewModeChanged } = this.props

    return (
      onMarkdownViewModeChanged !== undefined &&
      isMarkdownFile(path) &&
      diff?.kind !== DiffType.Submodule
    )
  }

  private onWindowKeyDown = (event: KeyboardEvent) => {
    if (event.defaultPrevented || !this.canToggleMarkdownView()) {
      return
    }

    const target = event.target as HTMLElement | null
    if (
      target !== null &&
      (target.tagName === 'INPUT' ||
        target.tagName === 'TEXTAREA' ||
        target.tagName === 'SELECT' ||
        target.isContentEditable)
    ) {
      return
    }

    const isCmdOrCtrl = __DARWIN__
      ? event.metaKey && !event.ctrlKey
      : event.ctrlKey && !event.metaKey

    if (
      isCmdOrCtrl &&
      event.shiftKey &&
      !event.altKey &&
      event.key.toLowerCase() === 'v'
    ) {
      event.preventDefault()
      const nextMode: MarkdownViewMode =
        this.props.markdownViewMode === 'preview' ? 'diff' : 'preview'
      this.props.onMarkdownViewModeChanged?.(nextMode)
    }
  }

  private onCopyPathClick = () => {
    clipboard.writeText(this.props.path)
    this.setState({ copiedPath: true })
    if (this.copiedTimeoutId !== null) {
      window.clearTimeout(this.copiedTimeoutId)
    }
    this.copiedTimeoutId = window.setTimeout(() => {
      this.copiedTimeoutId = null
      this.setState({ copiedPath: false })
    }, 1500)
  }

  public render() {
    const status = this.props.status
    const fileStatus = mapStatus(status)

    return (
      <div className="header">
        <div className="path-with-copy">
          <PathLabel path={this.props.path} status={this.props.status} />

          <button
            type="button"
            className="copy-path-button"
            aria-label="Copy file path"
            onClick={this.onCopyPathClick}
          >
            <Octicon
              symbol={this.state.copiedPath ? octicons.check : octicons.copy}
            />
          </button>
        </div>

        {this.renderMarkdownToggle()}

        <Octicon
          symbol={iconForStatus(status)}
          className={'status status-' + fileStatus.toLowerCase()}
          title={fileStatus}
        />
      </div>
    )
  }

  private onShowDiffClick = () => {
    this.props.onMarkdownViewModeChanged?.('diff')
  }

  private onShowMarkdownSplitClick = () => {
    this.props.onMarkdownViewModeChanged?.('split')
  }

  private onShowMarkdownPreviewClick = () => {
    this.props.onMarkdownViewModeChanged?.('preview')
  }

  private renderMarkdownToggle() {
    const { markdownViewMode = 'diff' } = this.props

    if (!this.canToggleMarkdownView()) {
      return null
    }

    return (
      <div
        className="markdown-view-toggle"
        role="group"
        aria-label="Markdown view mode"
      >
        <button
          type="button"
          className={markdownViewMode === 'diff' ? 'active' : undefined}
          aria-pressed={markdownViewMode === 'diff'}
          aria-label="Display source diff"
          onClick={this.onShowDiffClick}
        >
          <Octicon symbol={octicons.code} />
          <span>Diff</span>
        </button>
        <button
          type="button"
          className={markdownViewMode === 'split' ? 'active' : undefined}
          aria-pressed={markdownViewMode === 'split'}
          aria-label="Display split diff and Markdown preview"
          onClick={this.onShowMarkdownSplitClick}
        >
          <Octicon symbol={octicons.columns} />
          <span>Split</span>
        </button>
        <button
          type="button"
          className={markdownViewMode === 'preview' ? 'active' : undefined}
          aria-pressed={markdownViewMode === 'preview'}
          aria-label="Display rendered Markdown"
          onClick={this.onShowMarkdownPreviewClick}
        >
          <Octicon symbol={octicons.eye} />
          <span>Preview</span>
        </button>
      </div>
    )
  }
}
