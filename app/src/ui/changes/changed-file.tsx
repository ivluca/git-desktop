import * as React from 'react'
import classNames from 'classnames'

import { PathLabel } from '../lib/path-label'
import { renderFileTypeIcon } from '../lib/file-icons'
import { Octicon, iconForStatus } from '../octicons'
import * as octicons from '../octicons/octicons.generated'
import { Checkbox, CheckboxValue } from '../lib/checkbox'
import { mapStatus } from '../../lib/status'
import {
  AppFileStatusKind,
  WorkingDirectoryFileChange,
} from '../../models/status'
import { TooltipDirection } from '../lib/tooltip'
import { TooltippedContent } from '../lib/tooltipped-content'
import { AriaLiveContainer } from '../accessibility/aria-live-container'

interface IChangedFileProps {
  readonly file: WorkingDirectoryFileChange
  readonly include: boolean | null
  readonly availableWidth: number
  readonly disableSelection: boolean
  readonly checkboxTooltip?: string
  readonly focused: boolean
  readonly displayPath?: string
  readonly treeMode?: boolean
  readonly onIncludeChanged: (path: string, include: boolean) => void
}

function getTreeStatusClass(kind: AppFileStatusKind): string {
  switch (kind) {
    case AppFileStatusKind.New:
    case AppFileStatusKind.Untracked:
      return 'tree-status-new'
    case AppFileStatusKind.Deleted:
      return 'tree-status-deleted'
    case AppFileStatusKind.Renamed:
    case AppFileStatusKind.Copied:
      return 'tree-status-renamed'
    case AppFileStatusKind.Conflicted:
      return 'tree-status-conflicted'
    default:
      return 'tree-status-modified'
  }
}

/** a changed file in the working directory for a given repository */
export class ChangedFile extends React.Component<IChangedFileProps, {}> {
  private handleCheckboxChange = (event: React.FormEvent<HTMLInputElement>) => {
    const include = event.currentTarget.checked
    this.props.onIncludeChanged(this.props.file.path, include)
  }

  private get checkboxValue(): CheckboxValue {
    if (this.props.include === true) {
      return CheckboxValue.On
    } else if (this.props.include === false) {
      return CheckboxValue.Off
    } else {
      return CheckboxValue.Mixed
    }
  }

  public render() {
    const { file, availableWidth, disableSelection, checkboxTooltip, focused } =
      this.props
    const { status, path } = file
    const fileStatus = mapStatus(status)

    const listItemPadding = 10 * 2
    const checkboxWidth = 20
    const statusWidth = 16
    const filePadding = 5

    const availablePathWidth =
      availableWidth -
      listItemPadding -
      checkboxWidth -
      filePadding -
      statusWidth

    const includedText =
      this.props.include === true
        ? 'included'
        : this.props.include === undefined
        ? 'partially included'
        : 'not included'

    const pathScreenReaderMessage = `${path} ${mapStatus(
      status
    )} ${includedText}`

    return (
      <div className="file">
        <TooltippedContent
          tooltip={checkboxTooltip}
          direction={TooltipDirection.EAST}
          tagName="div"
        >
          <Checkbox
            // The checkbox doesn't need to be tab reachable since we emulate
            // checkbox behavior on the list item itself, ie hitting space bar
            // while focused on a row will toggle selection.
            tabIndex={-1}
            value={this.checkboxValue}
            onChange={this.handleCheckboxChange}
            disabled={disableSelection}
          />
        </TooltippedContent>

        <AriaLiveContainer message={pathScreenReaderMessage} />
        {this.props.treeMode ? (
          <>
            {renderFileTypeIcon(path)}
            <TooltippedContent
              tooltip={`${path} (${fileStatus})`}
              direction={TooltipDirection.EAST}
              className="tree-file-label-wrap"
            >
              <span
                className={classNames(
                  'tree-file-name',
                  getTreeStatusClass(status.kind)
                )}
              >
                {this.props.displayPath ?? path}
              </span>
            </TooltippedContent>
            {status.kind === AppFileStatusKind.Conflicted && (
              <Octicon
                symbol={octicons.alert}
                className="tree-conflict-icon"
              />
            )}
          </>
        ) : (
          <>
            <PathLabel
              path={this.props.displayPath ?? path}
              status={status}
              availableWidth={availablePathWidth}
              ariaHidden={true}
            />
            <TooltippedContent
              ancestorFocused={focused}
              openOnFocus={true}
              tooltip={fileStatus}
              direction={TooltipDirection.EAST}
            >
              <Octicon
                symbol={iconForStatus(status)}
                className={'status status-' + fileStatus.toLowerCase()}
              />
            </TooltippedContent>
          </>
        )}
      </div>
    )
  }
}
