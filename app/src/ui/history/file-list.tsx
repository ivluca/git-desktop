import * as React from 'react'
import { mapStatus } from '../../lib/status'

import { CommittedFileChange } from '../../models/status'
import { ClickSource, List } from '../lib/list'
import { CommittedFileItem } from './committed-file-item'
import {
  FileTreeRow,
  FileViewMode,
  getDisplayedFileRows,
} from '../lib/file-tree'
import {
  FileListFilterBar,
  FileTreeDirRowItem,
  TREE_INDENT_STEP,
} from '../lib/file-list-filter-bar'

interface IFileListProps {
  readonly files: ReadonlyArray<CommittedFileChange>
  readonly selectedFile: CommittedFileChange | null
  readonly onSelectedFileChanged: (file: CommittedFileChange) => void
  readonly onRowDoubleClick: (row: number, source: ClickSource) => void
  readonly availableWidth: number
  readonly onContextMenu?: (
    file: CommittedFileChange,
    event: React.MouseEvent<HTMLDivElement>
  ) => void
}

interface IFileListState {
  readonly focusedRow: number | null
  readonly filterText: string
  readonly viewMode: FileViewMode
  readonly collapsedDirs: ReadonlySet<string>
}

/**
 * Display a list of changed files as part of a commit or stash
 */
export class FileList extends React.Component<IFileListProps, IFileListState> {
  public constructor(props: IFileListProps) {
    super(props)

    this.state = {
      focusedRow: null,
      filterText: '',
      viewMode: 'list',
      collapsedDirs: new Set(),
    }
  }

  private getDisplayedRows(): ReadonlyArray<FileTreeRow<CommittedFileChange>> {
    return getDisplayedFileRows(
      this.props.files,
      this.state.filterText,
      this.state.viewMode,
      this.state.collapsedDirs
    )
  }

  private onToggleDir = (dirPath: string) => {
    this.setState(prev => {
      const next = new Set(prev.collapsedDirs)
      if (next.has(dirPath)) {
        next.delete(dirPath)
      } else {
        next.add(dirPath)
      }
      return { collapsedDirs: next }
    })
  }

  private onFilterTextChanged = (filterText: string) => {
    this.setState({ filterText })
  }

  private onViewModeChanged = (viewMode: FileViewMode) => {
    this.setState({ viewMode })
  }

  private onSelectedRowChanged = (row: number) => {
    const item = this.getDisplayedRows()[row]
    if (item && item.kind === 'file') {
      this.props.onSelectedFileChanged(item.file)
    }
  }

  private onRowClick = (row: number) => {
    const item = this.getDisplayedRows()[row]
    if (item && item.kind === 'dir') {
      this.onToggleDir(item.dirPath)
    }
  }

  private onRowDoubleClick = (row: number, source: ClickSource) => {
    const item = this.getDisplayedRows()[row]
    if (item && item.kind === 'file') {
      this.props.onRowDoubleClick(item.originalIndex, source)
    }
  }

  private renderFile = (row: number) => {
    const item = this.getDisplayedRows()[row]
    if (item === undefined) {
      return <></>
    }

    if (item.kind === 'dir') {
      return <FileTreeDirRowItem row={item} onToggleDir={this.onToggleDir} />
    }

    const isTreeMode = this.state.viewMode === 'tree'
    const indent = isTreeMode
      ? item.depth * TREE_INDENT_STEP + 6 + TREE_INDENT_STEP
      : 0
    return (
      <div
        className={isTreeMode ? 'file-tree-file-wrap' : undefined}
        style={isTreeMode ? { paddingLeft: `${indent}px` } : undefined}
      >
        <CommittedFileItem
          file={item.file}
          displayPath={isTreeMode ? item.name : undefined}
          treeMode={isTreeMode}
          availableWidth={Math.max(0, this.props.availableWidth - indent)}
          focused={this.state.focusedRow === row}
        />
      </div>
    )
  }

  private selectedRowsForFile(
    rows: ReadonlyArray<FileTreeRow<CommittedFileChange>>
  ): ReadonlyArray<number> {
    const { selectedFile: file } = this.props
    if (file === null) {
      return []
    }
    const idx = rows.findIndex(
      r => r.kind === 'file' && r.file.path === file.path
    )
    return idx >= 0 ? [idx] : []
  }

  private onRowContextMenu = (
    row: number,
    event: React.MouseEvent<HTMLDivElement>
  ) => {
    const item = this.getDisplayedRows()[row]
    if (item && item.kind === 'file') {
      this.props.onContextMenu?.(item.file, event)
    }
  }

  private getFileAriaLabel = (row: number) => {
    const item = this.getDisplayedRows()[row]
    if (!item) {
      return ''
    }
    if (item.kind === 'dir') {
      return `${item.name} folder (${item.fileCount} files)`
    }
    const { path, status } = item.file
    const fileStatus = mapStatus(status)
    return `${path} ${fileStatus}`
  }

  public render() {
    const rows = this.getDisplayedRows()

    const listClassName =
      this.state.viewMode === 'tree' ? 'file-list file-tree-mode' : 'file-list'

    return (
      <div className={listClassName}>
        <FileListFilterBar
          filterText={this.state.filterText}
          onFilterTextChanged={this.onFilterTextChanged}
          viewMode={this.state.viewMode}
          onViewModeChanged={this.onViewModeChanged}
        />
        <List
          rowRenderer={this.renderFile}
          rowCount={rows.length}
          rowHeight={this.state.viewMode === 'tree' ? 25 : 29}
          selectedRows={this.selectedRowsForFile(rows)}
          onSelectedRowChanged={this.onSelectedRowChanged}
          onRowClick={this.onRowClick}
          onRowDoubleClick={this.onRowDoubleClick}
          onRowContextMenu={this.onRowContextMenu}
          onRowKeyboardFocus={this.onRowFocus}
          onRowBlur={this.onRowBlur}
          getRowAriaLabel={this.getFileAriaLabel}
          invalidationProps={{
            focusedRow: this.state.focusedRow,
            filterText: this.state.filterText,
            viewMode: this.state.viewMode,
            collapsedDirs: this.state.collapsedDirs,
            files: this.props.files,
          }}
        />
      </div>
    )
  }

  private onRowFocus = (row: number) => {
    this.setState({ focusedRow: row })
  }

  private onRowBlur = (row: number) => {
    if (this.state.focusedRow === row) {
      this.setState({ focusedRow: null })
    }
  }
}
