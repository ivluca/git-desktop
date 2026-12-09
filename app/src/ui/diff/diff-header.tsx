import * as React from 'react'
import { clipboard } from 'electron'
import { PathLabel } from '../lib/path-label'
import { AppFileStatus } from '../../models/status'
import { IDiff, DiffType } from '../../models/diff'
import { Octicon, iconForStatus } from '../octicons'
import * as octicons from '../octicons/octicons.generated'
import { mapStatus } from '../../lib/status'
import { isMarkdownFile } from './markdown-diff'

interface IDiffHeaderProps {
  readonly path: string
  readonly status: AppFileStatus
  readonly diff: IDiff | null

  /** Whether to display rendered Markdown instead of the source diff. */
  readonly showMarkdownPreview?: boolean

  /** Called when the user toggles between source diff and Markdown preview. */
  readonly onShowMarkdownPreviewChanged?: (showMarkdownPreview: boolean) => void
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

  public componentWillUnmount() {
    if (this.copiedTimeoutId !== null) {
      window.clearTimeout(this.copiedTimeoutId)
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
    this.props.onShowMarkdownPreviewChanged?.(false)
  }

  private onShowMarkdownPreviewClick = () => {
    this.props.onShowMarkdownPreviewChanged?.(true)
  }

  private renderMarkdownToggle() {
    const {
      path,
      diff,
      showMarkdownPreview,
      onShowMarkdownPreviewChanged,
    } = this.props

    if (
      onShowMarkdownPreviewChanged === undefined ||
      !isMarkdownFile(path) ||
      diff?.kind === DiffType.Submodule
    ) {
      return null
    }

    const isPreview = showMarkdownPreview === true

    return (
      <div
        className="markdown-view-toggle"
        role="group"
        aria-label="Markdown view mode"
      >
        <button
          type="button"
          className={!isPreview ? 'active' : undefined}
          aria-pressed={!isPreview}
          aria-label="Display source diff"
          onClick={this.onShowDiffClick}
        >
          <Octicon symbol={octicons.code} />
          <span>Diff</span>
        </button>
        <button
          type="button"
          className={isPreview ? 'active' : undefined}
          aria-pressed={isPreview}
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
