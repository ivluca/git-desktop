import * as React from 'react'
import classNames from 'classnames'

import { AppFileStatusKind, CommittedFileChange } from '../../models/status'
import { mapStatus } from '../../lib/status'
import { PathLabel } from '../lib/path-label'
import { renderFileTypeIcon } from '../lib/file-icons'
import { Octicon, iconForStatus } from '../octicons'
import { TooltippedContent } from '../lib/tooltipped-content'
import { TooltipDirection } from '../lib/tooltip'

interface ICommittedFileItemProps {
  readonly availableWidth: number
  readonly file: CommittedFileChange
  readonly focused: boolean
  readonly displayPath?: string
  readonly treeMode?: boolean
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

export class CommittedFileItem extends React.Component<ICommittedFileItemProps> {
  public render() {
    const { file, focused } = this.props
    const { status } = file
    const fileStatus = mapStatus(status)

    const listItemPadding = 10 * 2
    const statusWidth = 16
    const filePathPadding = 5
    const availablePathWidth =
      this.props.availableWidth -
      listItemPadding -
      filePathPadding -
      statusWidth

    return (
      <div className="file">
        {this.props.treeMode ? (
          <>
            {renderFileTypeIcon(file.path)}
            <TooltippedContent
              tooltip={`${file.path} (${fileStatus})`}
              direction={TooltipDirection.NORTH}
              className="tree-file-label-wrap"
            >
              <span
                className={classNames(
                  'tree-file-name',
                  getTreeStatusClass(status.kind)
                )}
              >
                {this.props.displayPath ?? file.path}
              </span>
            </TooltippedContent>
          </>
        ) : (
          <>
            <PathLabel
              path={this.props.displayPath ?? file.path}
              status={file.status}
              availableWidth={availablePathWidth}
              ariaHidden={true}
            />
            <TooltippedContent
              ancestorFocused={focused}
              openOnFocus={true}
              tooltip={fileStatus}
              direction={TooltipDirection.NORTH}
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
