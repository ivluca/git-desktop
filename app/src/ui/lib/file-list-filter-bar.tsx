import * as React from 'react'
import { Octicon } from '../octicons'
import * as octicons from '../octicons/octicons.generated'
import { FileViewMode, IFileTreeDirRow } from './file-tree'

interface IFileListFilterBarProps {
  readonly filterText: string
  readonly onFilterTextChanged: (text: string) => void
  readonly viewMode: FileViewMode
  readonly onViewModeChanged: (mode: FileViewMode) => void
}

/** Compact filter input and List | Tree toggle for file lists. */
export class FileListFilterBar extends React.PureComponent<IFileListFilterBarProps> {
  private onInputChange = (event: React.ChangeEvent<HTMLInputElement>) => {
    this.props.onFilterTextChanged(event.currentTarget.value)
  }

  private onClearClick = () => {
    this.props.onFilterTextChanged('')
  }

  private onListModeClick = () => {
    this.props.onViewModeChanged('list')
  }

  private onTreeModeClick = () => {
    this.props.onViewModeChanged('tree')
  }

  public render() {
    const { filterText, viewMode } = this.props

    return (
      <div className="file-list-filter-bar">
        <div className="file-filter-input-wrap">
          <Octicon symbol={octicons.search} className="filter-search-icon" />
          <input
            type="text"
            className="file-filter-input"
            placeholder="Filter files..."
            aria-label="Filter files"
            value={filterText}
            onChange={this.onInputChange}
          />
          {filterText.length > 0 && (
            <button
              type="button"
              className="file-filter-clear"
              aria-label="Clear file filter"
              onClick={this.onClearClick}
            >
              <Octicon symbol={octicons.x} />
            </button>
          )}
        </div>
        <div
          className="file-view-mode-toggle"
          role="group"
          aria-label="File list view mode"
        >
          <button
            type="button"
            className={viewMode === 'list' ? 'active' : undefined}
            aria-pressed={viewMode === 'list'}
            aria-label="Flat file list"
            onClick={this.onListModeClick}
          >
            <Octicon symbol={octicons.listUnordered} />
          </button>
          <button
            type="button"
            className={viewMode === 'tree' ? 'active' : undefined}
            aria-pressed={viewMode === 'tree'}
            aria-label="Folder tree view"
            onClick={this.onTreeModeClick}
          >
            <Octicon symbol={octicons.fileDirectory} />
          </button>
        </div>
      </div>
    )
  }
}

export const TREE_INDENT_STEP = 16

export const TreeIndentGuides: React.FC<{ readonly depth: number }> = ({
  depth,
}) => {
  if (depth <= 0) {
    return null
  }
  const guides: JSX.Element[] = []
  for (let i = 0; i < depth; i++) {
    guides.push(
      <span
        key={i}
        className="tree-indent-guide"
        style={{ left: `${18 + i * TREE_INDENT_STEP}px` }}
      />
    )
  }
  return <>{guides}</>
}

interface IFileTreeDirRowItemProps {
  readonly row: IFileTreeDirRow
  readonly onToggleDir: (dirPath: string) => void
}

/** Renders a collapsible directory row in a file tree. */
export class FileTreeDirRowItem extends React.PureComponent<IFileTreeDirRowItemProps> {
  private onClick = (event: React.MouseEvent<HTMLDivElement>) => {
    event.stopPropagation()
    this.props.onToggleDir(this.props.row.dirPath)
  }

  public render() {
    const { row } = this.props

    return (
      // eslint-disable-next-line jsx-a11y/click-events-have-key-events, jsx-a11y/no-static-element-interactions
      <div
        className="file-tree-dir-row"
        style={{ paddingLeft: `${row.depth * TREE_INDENT_STEP + 6}px` }}
        onClick={this.onClick}
      >
        <TreeIndentGuides depth={row.depth} />
        <Octicon
          symbol={row.isCollapsed ? octicons.chevronRight : octicons.chevronDown}
          className="dir-chevron"
        />
        <span className="dir-name">{row.name}</span>
      </div>
    )
  }
}
