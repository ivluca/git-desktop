export type FileViewMode = 'list' | 'tree'

export const ROOT_TREE_DIR_PATH = '__root__'

export interface IFilteredFileItem<T extends { readonly path: string }> {
  readonly file: T
  readonly originalIndex: number
}

export interface IFileTreeDirRow {
  readonly kind: 'dir'
  readonly dirPath: string
  readonly name: string
  readonly depth: number
  readonly fileCount: number
  readonly isCollapsed: boolean
  readonly isRoot?: boolean
}

export interface IFileTreeFileRow<T extends { readonly path: string }> {
  readonly kind: 'file'
  readonly file: T
  readonly originalIndex: number
  readonly name: string
  readonly depth: number
}

export type FileTreeRow<T extends { readonly path: string }> =
  | IFileTreeDirRow
  | IFileTreeFileRow<T>

interface ITreeDirNode<T extends { readonly path: string }> {
  readonly name: string
  readonly dirPath: string
  readonly dirs: Map<string, ITreeDirNode<T>>
  readonly files: Array<IFilteredFileItem<T> & { readonly fileName: string }>
  fileCount: number
}

/** Filter files by case-insensitive substring match on `file.path`. */
export function filterFiles<T extends { readonly path: string }>(
  files: ReadonlyArray<T>,
  query: string
): ReadonlyArray<IFilteredFileItem<T>> {
  const needle = query.trim().toLowerCase()
  const result: Array<IFilteredFileItem<T>> = []
  for (let i = 0; i < files.length; i++) {
    const file = files[i]
    if (needle.length === 0 || file.path.toLowerCase().includes(needle)) {
      result.push({ file, originalIndex: i })
    }
  }
  return result
}

function createDirNode<T extends { readonly path: string }>(
  name: string,
  dirPath: string
): ITreeDirNode<T> {
  return {
    name,
    dirPath,
    dirs: new Map(),
    files: [],
    fileCount: 0,
  }
}

/** Collapse linear single-child directory chains such as `Controller` -> `Component` into `Controller/Component`. */
function compactDirChain<T extends { readonly path: string }>(
  startNode: ITreeDirNode<T>
): { readonly displayName: string; readonly targetNode: ITreeDirNode<T> } {
  let displayName = startNode.name
  let current = startNode

  while (current.files.length === 0 && current.dirs.size === 1) {
    const onlyChild = current.dirs.values().next().value!
    displayName = `${displayName}/${onlyChild.name}`
    current = onlyChild
  }

  return { displayName, targetNode: current }
}

/** Build a flattened list of directory and file rows for tree display. */
export function buildFileTreeRows<T extends { readonly path: string }>(
  items: ReadonlyArray<IFilteredFileItem<T>>,
  collapsedDirs: ReadonlySet<string>
): ReadonlyArray<FileTreeRow<T>> {
  if (items.length === 0) {
    return []
  }

  const root = createDirNode<T>('', '')

  for (const item of items) {
    const parts = item.file.path.split('/')
    const fileName = parts[parts.length - 1]
    let current = root
    current.fileCount += 1

    for (let i = 0; i < parts.length - 1; i++) {
      const seg = parts[i]
      const nextPath = current.dirPath ? `${current.dirPath}/${seg}` : seg
      let child = current.dirs.get(seg)
      if (child === undefined) {
        child = createDirNode<T>(seg, nextPath)
        current.dirs.set(seg, child)
      }
      child.fileCount += 1
      current = child
    }

    current.files.push({ ...item, fileName })
  }

  const rows: Array<FileTreeRow<T>> = []
  const isRootCollapsed = collapsedDirs.has(ROOT_TREE_DIR_PATH)

  rows.push({
    kind: 'dir',
    dirPath: ROOT_TREE_DIR_PATH,
    name: '',
    depth: 0,
    fileCount: root.fileCount,
    isCollapsed: isRootCollapsed,
    isRoot: true,
  })

  function walk(node: ITreeDirNode<T>, depth: number) {
    const sortedDirs = Array.from(node.dirs.values()).sort((a, b) =>
      a.name.localeCompare(b.name)
    )
    for (const rawDir of sortedDirs) {
      const { displayName, targetNode } = compactDirChain(rawDir)
      const isCollapsed = collapsedDirs.has(targetNode.dirPath)
      rows.push({
        kind: 'dir',
        dirPath: targetNode.dirPath,
        name: displayName,
        depth,
        fileCount: targetNode.fileCount,
        isCollapsed,
      })
      if (!isCollapsed) {
        walk(targetNode, depth + 1)
      }
    }

    const sortedFiles = [...node.files].sort((a, b) =>
      a.fileName.localeCompare(b.fileName)
    )
    for (const f of sortedFiles) {
      rows.push({
        kind: 'file',
        file: f.file,
        originalIndex: f.originalIndex,
        name: f.fileName,
        depth,
      })
    }
  }

  if (!isRootCollapsed) {
    walk(root, 1)
  }

  return rows
}

/** Compute displayed rows for either flat list or tree view, with filtering. */
export function getDisplayedFileRows<T extends { readonly path: string }>(
  files: ReadonlyArray<T>,
  query: string,
  mode: FileViewMode,
  collapsedDirs: ReadonlySet<string>
): ReadonlyArray<FileTreeRow<T>> {
  const filtered = filterFiles(files, query)
  if (mode === 'list') {
    return filtered.map(item => ({
      kind: 'file',
      file: item.file,
      originalIndex: item.originalIndex,
      name: item.file.path,
      depth: 0,
    }))
  }
  return buildFileTreeRows(filtered, collapsedDirs)
}
