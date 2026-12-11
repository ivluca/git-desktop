import {
  filterFiles,
  buildFileTreeRows,
  getDisplayedFileRows,
  ROOT_TREE_DIR_PATH,
} from '../../src/ui/lib/file-tree'

const sampleFiles = [
  { path: 'README.md' },
  { path: 'src/ui/app.tsx' },
  { path: 'src/ui/diff/index.tsx' },
  { path: 'docs/guide.md' },
]

describe('file-tree', () => {
  it('filters files case-insensitively while preserving original indices', () => {
    const filtered = filterFiles(sampleFiles, '.MD')
    expect(filtered.map(f => [f.originalIndex, f.file.path])).toEqual([
      [0, 'README.md'],
      [3, 'docs/guide.md'],
    ])
  })

  it('builds root summary row, folds single-child folders, and sorts dirs before files', () => {
    const filtered = filterFiles(sampleFiles, '')
    const rows = buildFileTreeRows(filtered, new Set())

    expect(
      rows.map(r =>
        r.kind === 'dir'
          ? `dir:${r.depth}:${r.isRoot ? 'ROOT' : r.name}(${r.fileCount})`
          : `file:${r.depth}:${r.name}`
      )
    ).toEqual([
      'dir:0:ROOT(4)',
      'dir:1:docs(1)',
      'file:2:guide.md',
      'dir:1:src/ui(2)',
      'dir:2:diff(1)',
      'file:3:index.tsx',
      'file:2:app.tsx',
      'file:1:README.md',
    ])
  })

  it('hides children of collapsed directories and collapsed root', () => {
    const rows = getDisplayedFileRows(
      sampleFiles,
      '',
      'tree',
      new Set(['src/ui'])
    )

    expect(
      rows.map(r => (r.kind === 'dir' ? `dir:${r.dirPath}` : r.name))
    ).toEqual([
      `dir:${ROOT_TREE_DIR_PATH}`,
      'dir:docs',
      'guide.md',
      'dir:src/ui',
      'README.md',
    ])

    const collapsedRootRows = getDisplayedFileRows(
      sampleFiles,
      '',
      'tree',
      new Set([ROOT_TREE_DIR_PATH])
    )
    expect(collapsedRootRows).toHaveLength(1)
    expect(collapsedRootRows[0].kind).toBe('dir')
  })
})
