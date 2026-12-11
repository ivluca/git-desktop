import * as React from 'react'
import classNames from 'classnames'

import { Dispatcher } from '../dispatcher'
import { Repository } from '../../models/repository'
import { IAheadBehind } from '../../models/branch'
import { TipState } from '../../models/tip'
import { FetchType } from '../../models/fetch'
import { Progress } from '../../models/progress'
import { ForcePushBranchState } from '../../lib/rebase'
import { IGitStashItem } from '../../models/stash-entry'
import { WorkingDirectoryFileChange } from '../../models/status'
import { Octicon, syncClockwise } from '../octicons'
import * as octicons from '../octicons/octicons.generated'
import { forcePushIcon } from './push-pull-button'
import { RelativeTime } from '../relative-time'
import { TooltippedContent } from '../lib/tooltipped-content'
import { TooltipDirection } from '../lib/tooltip'
import { AriaLiveContainer } from '../accessibility/aria-live-container'
import { IMenuItem, showContextualMenu } from '../../lib/menu-item'

export interface IActionToolbarRepositoryProps {
  readonly repository: Repository
  readonly remoteName: string | null
  readonly aheadBehind: IAheadBehind | null
  readonly numTagsToPush: number
  readonly lastFetched: Date | null
  readonly networkActionInProgress: boolean
  readonly progress: Progress | null
  readonly tipState: TipState
  readonly pullWithRebase?: boolean
  readonly rebaseInProgress: boolean
  readonly forcePushBranchState: ForcePushBranchState
  readonly askForConfirmationOnForcePush: boolean
  readonly workingDirectoryFiles: ReadonlyArray<WorkingDirectoryFileChange>
  readonly includedFiles: ReadonlyArray<WorkingDirectoryFileChange>
  readonly highlightedFiles: ReadonlyArray<WorkingDirectoryFileChange>
  readonly stashEntryCount: number
  readonly stashEntries: ReadonlyArray<IGitStashItem>
  readonly isStashingOrPopping: boolean
  readonly isCommitting: boolean
  readonly hasConflicts: boolean
}

export interface IActionToolbarProps {
  readonly dispatcher: Dispatcher
  readonly repositoryProps: IActionToolbarRepositoryProps | null
  readonly isTerminalOpen: boolean
  readonly onToggleTerminal: () => void
}

interface IActionToolbarState {
  readonly focusedIndex: number
  readonly screenReaderMessage: string | null
  readonly activeNetworkKind: 'fetch' | 'pull' | 'push' | null
  readonly isStashPickerOpen: boolean
}

function formatBadgeCount(count: number): string {
  return count > 9999 ? '9999+' : `${count}`
}

function renderStashIcon(): JSX.Element {
  return (
    <svg
      className="action-custom-icon icon-stash"
      viewBox="0 0 16 16"
      width="16"
      height="16"
      aria-hidden={true}
    >
      <path
        fill="currentColor"
        d="M1.75 2.5h12.5c.414 0 .75.336.75.75v2c0 .414-.336.75-.75.75H14v6.75A1.25 1.25 0 0 1 12.75 14H3.25A1.25 1.25 0 0 1 2 12.75V6h-.25A.75.75 0 0 1 1 5.25v-2c0-.414.336-.75.75-.75Zm.75 2h11v-1h-11v1Zm1 1.5v6.5h9V6h-9Zm2.75 2.25h3.5a.75.75 0 0 1 0 1.5h-3.5a.75.75 0 0 1 0-1.5Z"
      />
    </svg>
  )
}

function renderStashPopIcon(): JSX.Element {
  return (
    <svg
      className="action-custom-icon icon-pop"
      viewBox="0 0 16 16"
      width="16"
      height="16"
      aria-hidden={true}
    >
      <path
        fill="currentColor"
        d="M8.53 1.22a.75.75 0 0 0-1.06 0L4.97 3.72a.75.75 0 0 0 1.06 1.06l1.22-1.22v4.69a.75.75 0 0 0 1.5 0V3.56l1.22 1.22a.75.75 0 1 0 1.06-1.06L8.53 1.22ZM2.5 6.75a.75.75 0 0 1 .75.75v5h9.5v-5a.75.75 0 0 1 1.5 0v5.25A1.25 1.25 0 0 1 13 14H3a1.25 1.25 0 0 1-1.25-1.25V7.5a.75.75 0 0 1 .75-.75Z"
      />
    </svg>
  )
}

export class ActionToolbar extends React.Component<
  IActionToolbarProps,
  IActionToolbarState
> {
  private toolbarRef = React.createRef<HTMLDivElement>()
  private popContainerRef = React.createRef<HTMLDivElement>()

  public constructor(props: IActionToolbarProps) {
    super(props)
    this.state = {
      focusedIndex: 0,
      screenReaderMessage: null,
      activeNetworkKind: null,
      isStashPickerOpen: false,
    }
  }

  public componentDidMount() {
    document.addEventListener('mousedown', this.onDocumentMouseDown)
    document.addEventListener('keydown', this.onDocumentKeyDown)
  }

  public componentWillUnmount() {
    document.removeEventListener('mousedown', this.onDocumentMouseDown)
    document.removeEventListener('keydown', this.onDocumentKeyDown)
  }

  public componentDidUpdate(prevProps: IActionToolbarProps) {
    const prevProgress = prevProps.repositoryProps?.progress ?? null
    const nextProgress = this.props.repositoryProps?.progress ?? null

    if (
      (nextProgress !== null && prevProgress === null) ||
      nextProgress?.title !== prevProgress?.title
    ) {
      if (nextProgress !== null) {
        const kind =
          nextProgress.kind === 'fetch' ||
          nextProgress.kind === 'pull' ||
          nextProgress.kind === 'push'
            ? nextProgress.kind
            : this.state.activeNetworkKind

        this.setState({
          activeNetworkKind: kind,
          screenReaderMessage: `${nextProgress.title} ${
            nextProgress.description ?? ''
          }`.trim(),
        })
      }
    } else if (nextProgress === null && prevProgress !== null) {
      const finishedKind = this.state.activeNetworkKind ?? 'Operation'
      this.setState({
        activeNetworkKind: null,
        screenReaderMessage: `${finishedKind} complete`,
      })
    }

    if (
      this.state.isStashPickerOpen &&
      (this.props.repositoryProps === null ||
        this.props.repositoryProps.stashEntryCount === 0 ||
        this.props.repositoryProps.hasConflicts)
    ) {
      this.setState({ isStashPickerOpen: false })
    }
  }

  private onDocumentMouseDown = (event: MouseEvent) => {
    if (!this.state.isStashPickerOpen) {
      return
    }
    const container = this.popContainerRef.current
    if (container && event.target instanceof Node && !container.contains(event.target)) {
      this.setState({ isStashPickerOpen: false })
    }
  }

  private onDocumentKeyDown = (event: KeyboardEvent) => {
    if (this.state.isStashPickerOpen && event.key === 'Escape') {
      event.stopPropagation()
      this.setState({ isStashPickerOpen: false })
    }
  }

  private getButtonCount(): number {
    return this.props.repositoryProps !== null ? 6 : 1
  }

  private onToolbarKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    const count = this.getButtonCount()
    if (count <= 1) {
      return
    }

    let nextIndex: number | null = null
    if (event.key === 'ArrowRight') {
      nextIndex = (this.state.focusedIndex + 1) % count
    } else if (event.key === 'ArrowLeft') {
      nextIndex = (this.state.focusedIndex - 1 + count) % count
    } else if (event.key === 'Home') {
      nextIndex = 0
    } else if (event.key === 'End') {
      nextIndex = count - 1
    }

    if (nextIndex !== null) {
      event.preventDefault()
      this.setState({ focusedIndex: nextIndex }, () => {
        const buttons =
          this.toolbarRef.current?.querySelectorAll<HTMLButtonElement>(
            'button.toolbar-action-btn'
          )
        buttons?.[nextIndex!]?.focus()
      })
    }
  }

  private onButtonFocus = (event: React.FocusEvent<HTMLButtonElement>) => {
    const rawIndex = event.currentTarget.getAttribute('data-action-index')
    if (rawIndex === null) {
      return
    }
    const index = Number.parseInt(rawIndex, 10)
    if (!Number.isNaN(index) && this.state.focusedIndex !== index) {
      this.setState({ focusedIndex: index })
    }
  }

  private onFetchClick = () => {
    const repoProps = this.props.repositoryProps
    if (!repoProps || !this.canFetch(repoProps)) {
      return
    }

    this.props.dispatcher.fetch(
      repoProps.repository,
      FetchType.UserInitiatedTask
    )
  }

  private onPullClick = () => {
    const repoProps = this.props.repositoryProps
    if (!repoProps || !this.canPull(repoProps)) {
      return
    }

    this.props.dispatcher.pull(repoProps.repository)
  }

  private onPushClick = () => {
    const repoProps = this.props.repositoryProps
    if (!repoProps || !this.canPush(repoProps)) {
      return
    }

    if (
      repoProps.remoteName !== null &&
      repoProps.aheadBehind !== null &&
      repoProps.forcePushBranchState === ForcePushBranchState.Recommended
    ) {
      this.props.dispatcher.confirmOrForcePush(repoProps.repository)
      return
    }

    this.props.dispatcher.push(repoProps.repository)
  }

  private onPushContextMenu = (event: React.MouseEvent<HTMLButtonElement>) => {
    const repoProps = this.props.repositoryProps
    if (
      !repoProps ||
      repoProps.remoteName === null ||
      repoProps.networkActionInProgress ||
      repoProps.forcePushBranchState === ForcePushBranchState.NotAvailable
    ) {
      return
    }

    event.preventDefault()
    const label = `Force push to ${repoProps.remoteName}${
      repoProps.askForConfirmationOnForcePush ? '…' : ''
    }`
    const items: ReadonlyArray<IMenuItem> = [
      {
        label,
        action: () => {
          this.props.dispatcher.confirmOrForcePush(repoProps.repository)
        },
      },
    ]
    showContextualMenu(items)
  }

  private resolveStashTarget(repoProps: IActionToolbarRepositoryProps): {
    readonly mode: 'all' | 'checked' | 'selected' | 'none'
    readonly files: ReadonlyArray<WorkingDirectoryFileChange>
  } {
    const total = repoProps.workingDirectoryFiles.length
    if (total === 0) {
      return { mode: 'none', files: [] }
    }

    const { includedFiles, highlightedFiles } = repoProps
    if (includedFiles.length > 0 && includedFiles.length < total) {
      return { mode: 'checked', files: includedFiles }
    }

    if (highlightedFiles.length > 1 && highlightedFiles.length < total) {
      return { mode: 'selected', files: highlightedFiles }
    }

    if (includedFiles.length === 0) {
      if (highlightedFiles.length > 0) {
        return { mode: 'selected', files: highlightedFiles }
      }
      return { mode: 'none', files: [] }
    }

    return { mode: 'all', files: repoProps.workingDirectoryFiles }
  }

  private onStashClick = () => {
    const repoProps = this.props.repositoryProps
    if (!repoProps || !this.canStash(repoProps)) {
      return
    }

    const target = this.resolveStashTarget(repoProps)
    if (target.mode === 'none') {
      return
    }

    this.props.dispatcher.stashWorkingDirectoryChanges(
      repoProps.repository,
      target.mode === 'all' ? undefined : target.files
    )
  }

  private onStashContextMenu = (event: React.MouseEvent<HTMLButtonElement>) => {
    const repoProps = this.props.repositoryProps
    if (!repoProps || !this.canStashBase(repoProps)) {
      return
    }

    const total = repoProps.workingDirectoryFiles.length
    if (total === 0) {
      return
    }

    event.preventDefault()
    const items: Array<IMenuItem> = []
    const { includedFiles, highlightedFiles } = repoProps

    if (highlightedFiles.length === 1 && total > 1) {
      const singlePath = highlightedFiles[0].path
      const baseName = singlePath.split('/').pop() || singlePath
      items.push({
        label: `Stash highlighted file (${baseName})`,
        action: () => {
          this.props.dispatcher.stashWorkingDirectoryChanges(
            repoProps.repository,
            highlightedFiles
          )
        },
      })
    } else if (highlightedFiles.length > 1 && highlightedFiles.length < total) {
      items.push({
        label: `Stash ${highlightedFiles.length} highlighted files`,
        action: () => {
          this.props.dispatcher.stashWorkingDirectoryChanges(
            repoProps.repository,
            highlightedFiles
          )
        },
      })
    }

    if (includedFiles.length > 0 && includedFiles.length < total) {
      items.push({
        label: `Stash ${includedFiles.length} checked ${
          includedFiles.length === 1 ? 'file' : 'files'
        }`,
        action: () => {
          this.props.dispatcher.stashWorkingDirectoryChanges(
            repoProps.repository,
            includedFiles
          )
        },
      })
    }

    items.push({
      label: `Stash all ${total} changed ${total === 1 ? 'file' : 'files'}`,
      action: () => {
        this.props.dispatcher.stashWorkingDirectoryChanges(repoProps.repository)
      },
    })

    showContextualMenu(items)
  }

  private onPopClick = () => {
    const repoProps = this.props.repositoryProps
    if (!repoProps || !this.canPop(repoProps)) {
      return
    }

    this.setState(prev => ({ isStashPickerOpen: !prev.isStashPickerOpen }))
  }

  private onPopLatestClick = () => {
    const repoProps = this.props.repositoryProps
    if (!repoProps || !this.canPop(repoProps)) {
      return
    }

    this.setState({ isStashPickerOpen: false })
    this.props.dispatcher.popLatestStash(repoProps.repository)
  }

  private onPopSpecificStashClick = (
    event: React.MouseEvent<HTMLButtonElement>
  ) => {
    const repoProps = this.props.repositoryProps
    const stashSha = event.currentTarget.getAttribute('data-stash-sha')
    if (!repoProps || !stashSha || !this.canPop(repoProps)) {
      return
    }

    this.setState({ isStashPickerOpen: false })
    this.props.dispatcher.popStashBySha(repoProps.repository, stashSha)
  }

  private onDropSpecificStashClick = (
    event: React.MouseEvent<HTMLButtonElement>
  ) => {
    const repoProps = this.props.repositoryProps
    const stashSha = event.currentTarget.getAttribute('data-stash-sha')
    if (!repoProps || !stashSha || repoProps.isStashingOrPopping) {
      return
    }

    this.props.dispatcher.dropStashBySha(repoProps.repository, stashSha)
  }

  private canFetch(repoProps: IActionToolbarRepositoryProps): boolean {
    return (
      repoProps.remoteName !== null &&
      !repoProps.networkActionInProgress &&
      repoProps.progress === null &&
      repoProps.tipState !== TipState.Unknown
    )
  }

  private canPull(repoProps: IActionToolbarRepositoryProps): boolean {
    return (
      repoProps.remoteName !== null &&
      repoProps.aheadBehind !== null &&
      repoProps.tipState === TipState.Valid &&
      !repoProps.rebaseInProgress &&
      !repoProps.networkActionInProgress &&
      repoProps.progress === null
    )
  }

  private canPush(repoProps: IActionToolbarRepositoryProps): boolean {
    if (
      repoProps.networkActionInProgress ||
      repoProps.progress !== null ||
      repoProps.rebaseInProgress
    ) {
      return false
    }

    if (repoProps.remoteName === null) {
      return repoProps.tipState !== TipState.Unknown
    }

    return repoProps.tipState === TipState.Valid
  }

  private canStashBase(repoProps: IActionToolbarRepositoryProps): boolean {
    return (
      repoProps.workingDirectoryFiles.length > 0 &&
      repoProps.tipState === TipState.Valid &&
      !repoProps.isStashingOrPopping &&
      !repoProps.isCommitting &&
      !repoProps.networkActionInProgress &&
      !repoProps.rebaseInProgress &&
      !repoProps.hasConflicts
    )
  }

  private canStash(repoProps: IActionToolbarRepositoryProps): boolean {
    return (
      this.canStashBase(repoProps) &&
      this.resolveStashTarget(repoProps).mode !== 'none'
    )
  }

  private canPop(repoProps: IActionToolbarRepositoryProps): boolean {
    return (
      repoProps.stashEntryCount > 0 &&
      repoProps.tipState === TipState.Valid &&
      !repoProps.isStashingOrPopping &&
      !repoProps.isCommitting &&
      !repoProps.networkActionInProgress &&
      !repoProps.rebaseInProgress &&
      !repoProps.hasConflicts
    )
  }

  private getFetchTooltip(
    repoProps: IActionToolbarRepositoryProps
  ): JSX.Element | string {
    if (repoProps.progress?.kind === 'fetch') {
      return repoProps.progress.description || repoProps.progress.title
    }
    if (repoProps.remoteName === null) {
      return 'No remote configured for this repository'
    }
    if (repoProps.lastFetched != null) {
      return (
        <span>
          Fetch {repoProps.remoteName} (last fetched{' '}
          <RelativeTime date={repoProps.lastFetched} />)
        </span>
      )
    }
    return `Fetch ${repoProps.remoteName} (never fetched)`
  }

  private getPullTooltip(repoProps: IActionToolbarRepositoryProps): string {
    if (repoProps.progress?.kind === 'pull') {
      return repoProps.progress.description || repoProps.progress.title
    }
    if (repoProps.remoteName === null) {
      return 'Publish repository before pulling'
    }
    if (repoProps.tipState === TipState.Unborn) {
      return 'Cannot pull on an unborn branch'
    }
    if (repoProps.tipState === TipState.Detached) {
      return repoProps.rebaseInProgress
        ? 'Rebase in progress'
        : 'Cannot pull with detached HEAD'
    }
    if (repoProps.aheadBehind === null) {
      return 'Current branch has no upstream branch yet'
    }
    const mode = repoProps.pullWithRebase ? ' with rebase' : ''
    const behind = repoProps.aheadBehind.behind
    if (behind > 0) {
      return `Pull ${behind} incoming ${
        behind === 1 ? 'commit' : 'commits'
      }${mode} from ${repoProps.remoteName}`
    }
    return `Pull${mode} from ${repoProps.remoteName}`
  }

  private getPushTooltip(repoProps: IActionToolbarRepositoryProps): string {
    if (repoProps.progress?.kind === 'push') {
      return repoProps.progress.description || repoProps.progress.title
    }
    if (repoProps.remoteName === null) {
      return 'Publish this repository'
    }
    if (repoProps.tipState === TipState.Unborn) {
      return 'Make an initial commit before publishing this branch'
    }
    if (repoProps.tipState === TipState.Detached) {
      return repoProps.rebaseInProgress
        ? 'Rebase in progress'
        : 'Cannot push detached HEAD'
    }
    if (repoProps.aheadBehind === null) {
      return `Publish current branch to ${repoProps.remoteName}`
    }
    if (repoProps.forcePushBranchState === ForcePushBranchState.Recommended) {
      return `Force push to ${repoProps.remoteName}`
    }
    const outgoing = repoProps.aheadBehind.ahead + repoProps.numTagsToPush
    if (outgoing > 0) {
      return `Push ${outgoing} outgoing ${
        outgoing === 1 ? 'item' : 'items'
      } to ${repoProps.remoteName}`
    }
    return `Push to ${repoProps.remoteName}`
  }

  private getStashTooltip(repoProps: IActionToolbarRepositoryProps): string {
    if (repoProps.hasConflicts || repoProps.rebaseInProgress) {
      return 'Resolve active conflicts before stashing'
    }
    const total = repoProps.workingDirectoryFiles.length
    if (total === 0) {
      return 'No uncommitted changes to stash'
    }
    const target = this.resolveStashTarget(repoProps)
    if (target.mode === 'checked') {
      const c = target.files.length
      return `Stash ${c} checked ${c === 1 ? 'file' : 'files'} (of ${total})`
    }
    if (target.mode === 'selected') {
      const c = target.files.length
      return `Stash ${c} selected ${c === 1 ? 'file' : 'files'} (of ${total})`
    }
    if (target.mode === 'none') {
      return 'Check or select at least 1 file to stash (or right-click to stash all)'
    }
    return `Stash all ${total} changed ${
      total === 1 ? 'file' : 'files'
    } (right-click for options)`
  }

  private getPopTooltip(repoProps: IActionToolbarRepositoryProps): string {
    if (repoProps.hasConflicts || repoProps.rebaseInProgress) {
      return 'Resolve active conflicts before popping stash'
    }
    if (repoProps.stashEntryCount === 0) {
      return 'No stash entries available to pop'
    }
    const total = repoProps.stashEntryCount
    return `Choose a stash to pop or drop (${total} ${
      total === 1 ? 'stash' : 'stashes'
    } in stack)`
  }

  private renderStashPickerPopover(repoProps: IActionToolbarRepositoryProps) {
    if (!this.state.isStashPickerOpen || repoProps.stashEntries.length === 0) {
      return null
    }

    return (
      <div
        className="stash-picker-popover"
        role="dialog"
        aria-label="Saved stashes"
      >
        <div className="stash-picker-header">
          <span className="stash-picker-title">
            Saved Stashes ({repoProps.stashEntries.length})
          </span>
          <button
            type="button"
            className="stash-pop-latest-btn"
            onClick={this.onPopLatestClick}
          >
            Pop Latest
          </button>
        </div>
        <div className="stash-picker-list">
          {repoProps.stashEntries.map((item, idx) => (
            <div key={item.stashSha} className="stash-picker-row">
              <div className="stash-row-meta">
                <div className="stash-row-top">
                  <span className="stash-index-tag">{`@{${idx}}`}</span>
                  {item.branchName !== null && (
                    <span className="stash-branch-tag">{item.branchName}</span>
                  )}
                </div>
                <div className="stash-row-summary">{item.summary}</div>
              </div>
              <div className="stash-row-actions">
                <button
                  type="button"
                  className="stash-row-pop-btn"
                  data-stash-sha={item.stashSha}
                  aria-label={`Pop ${item.shortName}: ${item.summary}`}
                  onClick={this.onPopSpecificStashClick}
                >
                  Pop
                </button>
                <button
                  type="button"
                  className="stash-row-drop-btn"
                  data-stash-sha={item.stashSha}
                  aria-label={`Drop ${item.shortName}: ${item.summary}`}
                  onClick={this.onDropSpecificStashClick}
                >
                  <Octicon symbol={octicons.trash} />
                </button>
              </div>
            </div>
          ))}
        </div>
      </div>
    )
  }

  private renderRepositoryActions(repoProps: IActionToolbarRepositoryProps) {
    const progressKind = repoProps.progress?.kind
    const isFetching = progressKind === 'fetch'
    const isPulling = progressKind === 'pull'
    const isPushing = progressKind === 'push'

    const fetchEnabled = this.canFetch(repoProps)
    const pullEnabled = this.canPull(repoProps)
    const pushEnabled = this.canPush(repoProps)
    const stashEnabled = this.canStash(repoProps)
    const stashTarget = this.resolveStashTarget(repoProps)
    const stashSubsetCount =
      stashTarget.mode === 'checked' || stashTarget.mode === 'selected'
        ? stashTarget.files.length
        : 0
    const popEnabled = this.canPop(repoProps)

    const behindCount = repoProps.aheadBehind?.behind ?? 0
    const outgoingCount =
      (repoProps.aheadBehind?.ahead ?? 0) + repoProps.numTagsToPush
    const isUnpublished =
      repoProps.remoteName === null || repoProps.aheadBehind === null
    const isForcePushRecommended =
      !isUnpublished &&
      repoProps.forcePushBranchState === ForcePushBranchState.Recommended

    const pushIcon = isPushing
      ? syncClockwise
      : isUnpublished
      ? octicons.upload
      : isForcePushRecommended
      ? forcePushIcon
      : octicons.arrowUp

    const pushIconClass = isPushing
      ? 'spin'
      : isForcePushRecommended
      ? 'icon-amber'
      : 'icon-cyan'

    return (
      <>
        <div
          className="action-bar-group"
          role="group"
          aria-label="Remote sync actions"
        >
          <TooltippedContent
            tooltip={this.getFetchTooltip(repoProps)}
            direction={TooltipDirection.SOUTH}
            tagName="div"
            className="action-btn-wrapper"
          >
            <button
              type="button"
              className="toolbar-action-btn"
              data-action-index={0}
              tabIndex={this.state.focusedIndex === 0 ? 0 : -1}
              aria-label="Fetch from remote"
              aria-disabled={!fetchEnabled}
              onFocus={this.onButtonFocus}
              onClick={this.onFetchClick}
            >
              <span className="action-icon-wrap">
                <Octicon
                  symbol={syncClockwise}
                  className={isFetching ? 'spin icon-cyan' : undefined}
                />
              </span>
              <span className="action-label">Fetch</span>
            </button>
          </TooltippedContent>

          <TooltippedContent
            tooltip={this.getPullTooltip(repoProps)}
            direction={TooltipDirection.SOUTH}
            tagName="div"
            className="action-btn-wrapper"
          >
            <button
              type="button"
              className={classNames('toolbar-action-btn', {
                'has-incoming': behindCount > 0,
              })}
              data-action-index={1}
              tabIndex={this.state.focusedIndex === 1 ? 0 : -1}
              aria-label={
                behindCount > 0
                  ? `Pull (${behindCount} commits behind)`
                  : 'Pull from remote'
              }
              aria-disabled={!pullEnabled}
              onFocus={this.onButtonFocus}
              onClick={this.onPullClick}
            >
              <span className="action-icon-wrap">
                <Octicon
                  symbol={isPulling ? syncClockwise : octicons.arrowDown}
                  className={isPulling ? 'spin icon-cyan' : 'icon-cyan'}
                />
              </span>
              <span className="action-label">Pull</span>
              {behindCount > 0 && (
                <span className="action-badge badge-behind" aria-hidden={true}>
                  {formatBadgeCount(behindCount)}
                </span>
              )}
            </button>
          </TooltippedContent>

          <TooltippedContent
            tooltip={this.getPushTooltip(repoProps)}
            direction={TooltipDirection.SOUTH}
            tagName="div"
            className="action-btn-wrapper"
          >
            <button
              type="button"
              className={classNames('toolbar-action-btn', {
                'has-outgoing': outgoingCount > 0 || isForcePushRecommended,
              })}
              data-action-index={2}
              tabIndex={this.state.focusedIndex === 2 ? 0 : -1}
              aria-label={
                outgoingCount > 0
                  ? `Push (${outgoingCount} items ahead)`
                  : 'Push to remote'
              }
              aria-disabled={!pushEnabled}
              onFocus={this.onButtonFocus}
              onClick={this.onPushClick}
              onContextMenu={this.onPushContextMenu}
            >
              <span className="action-icon-wrap">
                <Octicon symbol={pushIcon} className={pushIconClass} />
              </span>
              <span className="action-label">Push</span>
              {outgoingCount > 0 && (
                <span className="action-badge badge-ahead" aria-hidden={true}>
                  {formatBadgeCount(outgoingCount)}
                </span>
              )}
            </button>
          </TooltippedContent>
        </div>

        <span
          className="action-bar-divider"
          role="separator"
          aria-orientation="vertical"
        />

        <div
          className="action-bar-group"
          role="group"
          aria-label="Stash actions"
        >
          <TooltippedContent
            tooltip={this.getStashTooltip(repoProps)}
            direction={TooltipDirection.SOUTH}
            tagName="div"
            className="action-btn-wrapper"
          >
            <button
              type="button"
              className="toolbar-action-btn"
              data-action-index={3}
              tabIndex={this.state.focusedIndex === 3 ? 0 : -1}
              aria-label={
                stashSubsetCount > 0
                  ? `Stash ${stashSubsetCount} selected files`
                  : 'Stash working directory changes'
              }
              aria-disabled={!stashEnabled}
              onFocus={this.onButtonFocus}
              onClick={this.onStashClick}
              onContextMenu={this.onStashContextMenu}
            >
              <span className="action-icon-wrap">{renderStashIcon()}</span>
              <span className="action-label">Stash</span>
              {stashSubsetCount > 0 && (
                <span className="action-badge badge-stash-subset" aria-hidden={true}>
                  {formatBadgeCount(stashSubsetCount)}
                </span>
              )}
            </button>
          </TooltippedContent>

          <div className="action-pop-container" ref={this.popContainerRef}>
            <TooltippedContent
              tooltip={
                this.state.isStashPickerOpen
                  ? undefined
                  : this.getPopTooltip(repoProps)
              }
              direction={TooltipDirection.SOUTH}
              tagName="div"
              className="action-btn-wrapper"
            >
              <button
                type="button"
                className="toolbar-action-btn"
                data-action-index={4}
                tabIndex={this.state.focusedIndex === 4 ? 0 : -1}
                aria-label={
                  repoProps.stashEntryCount > 0
                    ? `Select stash to pop (${repoProps.stashEntryCount} available)`
                    : 'Pop stash'
                }
                aria-haspopup="dialog"
                aria-expanded={this.state.isStashPickerOpen}
                aria-disabled={!popEnabled}
                onFocus={this.onButtonFocus}
                onClick={this.onPopClick}
              >
                <span className="action-icon-wrap">{renderStashPopIcon()}</span>
                <span className="action-label">Pop</span>
                {repoProps.stashEntryCount > 0 && (
                  <span className="action-badge badge-stash" aria-hidden={true}>
                    {formatBadgeCount(repoProps.stashEntryCount)}
                  </span>
                )}
              </button>
            </TooltippedContent>
            {this.renderStashPickerPopover(repoProps)}
          </div>
        </div>

        <span
          className="action-bar-divider"
          role="separator"
          aria-orientation="vertical"
        />
      </>
    )
  }

  public render() {
    const { repositoryProps, isTerminalOpen, onToggleTerminal } = this.props
    const terminalIndex = repositoryProps !== null ? 5 : 0
    const terminalTabIndex =
      this.state.focusedIndex === terminalIndex || repositoryProps === null
        ? 0
        : -1

    return (
      // eslint-disable-next-line jsx-a11y/interactive-supports-focus
      <div
        ref={this.toolbarRef}
        className="toolbar-action-bar"
        role="toolbar"
        aria-label="Repository actions"
        onKeyDown={this.onToolbarKeyDown}
      >
        {repositoryProps !== null &&
          this.renderRepositoryActions(repositoryProps)}

        <div
          className="action-bar-group"
          role="group"
          aria-label="Workspace tools"
        >
          <TooltippedContent
            tooltip="Toggle integrated terminal (Ctrl+`)"
            direction={TooltipDirection.SOUTH}
            tagName="div"
            className="action-btn-wrapper"
          >
            <button
              type="button"
              className="toolbar-action-btn"
              data-action-index={terminalIndex}
              tabIndex={terminalTabIndex}
              aria-label="Toggle integrated terminal"
              aria-pressed={isTerminalOpen}
              onFocus={this.onButtonFocus}
              onClick={onToggleTerminal}
            >
              <span className="action-icon-wrap">
                <Octicon symbol={octicons.terminal} />
              </span>
              <span className="action-label">Terminal</span>
            </button>
          </TooltippedContent>
        </div>

        <span className="sr-only" id="action-toolbar-live-status">
          <AriaLiveContainer message={this.state.screenReaderMessage} />
        </span>
      </div>
    )
  }
}
