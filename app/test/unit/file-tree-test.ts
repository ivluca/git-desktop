import {
  filterFiles,
  buildFileTreeRows,
  getDisplayedFileRows,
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

  it('builds sorted tree rows with directories before files', () => {
    const filtered = filterFiles(sampleFiles, '')
    const rows = buildFileTreeRows(filtered, new Set())

    expect(
      rows.map(r =>
        r.kind === 'dir'
          ? `dir:${r.depth}:${r.name}(${r.fileCount})`
          : `file:${r.depth}:${r.name}`
      )
    ).toEqual([
      'dir:0:docs(1)',
      'file:1:guide.md',
      'dir:0:src(2)',
      'dir:1:ui(2)',
      'dir:2:diff(1)',
      'file:3:index.tsx',
      'file:2:app.tsx',
      'file:0:README.md',
    ])
  })

  it('hides children of collapsed directories', () => {
    const rows = getDisplayedFileRows(
      sampleFiles,
      '',
      'tree',
      new Set(['src/ui'])
    )

    expect(
      rows.map(r => (r.kind === 'dir' ? `dir:${r.dirPath}` : r.name))
    ).toEqual(['dir:docs', 'guide.md', 'dir:src', 'dir:src/ui', 'README.md'])
  })
})
