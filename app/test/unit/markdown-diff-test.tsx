import * as React from 'react'
import * as ReactDOM from 'react-dom'
import {
  isMarkdownFile,
  MarkdownDiff,
  resolveMarkdownImagePath,
} from '../../src/ui/diff/markdown-diff'
import { DiffHeader } from '../../src/ui/diff/diff-header'
import {
  AppFileStatusKind,
  WorkingDirectoryFileChange,
} from '../../src/models/status'
import { DiffSelection, DiffSelectionType } from '../../src/models/diff'

function makeFile(
  path: string,
  kind:
    | AppFileStatusKind.Modified
    | AppFileStatusKind.Deleted = AppFileStatusKind.Modified
) {
  return new WorkingDirectoryFileChange(
    path,
    { kind },
    DiffSelection.fromInitialSelection(DiffSelectionType.All)
  )
}

describe('isMarkdownFile', () => {
  it('recognizes .md and .markdown files case-insensitively', () => {
    expect(isMarkdownFile('README.md')).toBe(true)
    expect(isMarkdownFile('docs/GUIDE.MD')).toBe(true)
    expect(isMarkdownFile('notes.markdown')).toBe(true)
    expect(isMarkdownFile('CHANGELOG.Markdown')).toBe(true)
  })

  it('rejects non-markdown files', () => {
    expect(isMarkdownFile('README.txt')).toBe(false)
    expect(isMarkdownFile('md.ts')).toBe(false)
    expect(isMarkdownFile('index.tsx')).toBe(false)
  })
})

describe('resolveMarkdownImagePath', () => {
  it('resolves relative paths from repo root and nested markdown files', () => {
    expect(
      resolveMarkdownImagePath(
        'docs/images/preview.png',
        '/repo',
        'README.md'
      )
    ).toBe('/repo/docs/images/preview.png')

    expect(
      resolveMarkdownImagePath(
        '../images/pic%201.png?raw=1',
        '/repo',
        'docs/guide/intro.md'
      )
    ).toBe('/repo/docs/images/pic 1.png')

    expect(
      resolveMarkdownImagePath('/assets/logo.svg', '/repo', 'docs/a.md')
    ).toBe('/repo/assets/logo.svg')
  })

  it('ignores remote URLs and blocks traversal outside repository', () => {
    expect(
      resolveMarkdownImagePath(
        'https://example.com/a.png',
        '/repo',
        'README.md'
      )
    ).toBeNull()
    expect(
      resolveMarkdownImagePath('data:image/png;base64,abc', '/repo', 'README.md')
    ).toBeNull()
    expect(
      resolveMarkdownImagePath('../../etc/passwd', '/repo', 'README.md')
    ).toBeNull()
  })
})

describe('MarkdownDiff', () => {
  let container: HTMLDivElement

  beforeEach(() => {
    container = document.createElement('div')
    document.body.appendChild(container)
  })

  afterEach(() => {
    ReactDOM.unmountComponentAtNode(container)
    container.remove()
  })

  it('renders markdown content and sanitizes scripts', () => {
    const file = makeFile('README.md')
    ReactDOM.render(
      <MarkdownDiff
        file={file}
        fileContents={{
          file,
          oldContents: [],
          newContents: ['# Hello World', '', 'Some **bold** text.<script>alert(1)</script>'],
          canBeExpanded: true,
        }}
      />,
      container
    )

    const h1 = container.querySelector('h1')
    expect(h1?.textContent).toBe('Hello World')
    expect(container.querySelector('strong')?.textContent).toBe('bold')
    expect(container.querySelector('script')).toBeNull()
  })

  it('renders oldContents for deleted files', () => {
    const file = makeFile('OLD.md', AppFileStatusKind.Deleted)
    ReactDOM.render(
      <MarkdownDiff
        file={file}
        fileContents={{
          file,
          oldContents: ['## Deleted Heading'],
          newContents: [],
          canBeExpanded: true,
        }}
      />,
      container
    )

    expect(container.querySelector('h2')?.textContent).toBe('Deleted Heading')
  })

  it('renders empty state when file has no content', () => {
    const file = makeFile('EMPTY.md')
    ReactDOM.render(
      <MarkdownDiff
        file={file}
        fileContents={{
          file,
          oldContents: [],
          newContents: ['   '],
          canBeExpanded: true,
        }}
      />,
      container
    )

    expect(container.textContent).toBe('The file is empty')
  })

  it('renders tables, lists, blockquotes, code blocks without #content flex id', () => {
    const file = makeFile('FULL.md')
    const md = [
      '# Tiêu đề chính',
      '',
      '> Trích dẫn nhiều dòng',
      '',
      '## Bảng tổng hợp',
      '',
      '| # | Nội dung | Trạng thái |',
      '| --- | --- | --- |',
      '| 1 | Mục một | Xong |',
      '',
      '## Danh sách & Code',
      '',
      '- [x] Việc đã xong',
      '- [ ] Việc chưa xong',
      '',
      '```ts',
      'const x = 1',
      '```',
      '',
      '[Link](https://github.com)',
    ]

    ReactDOM.render(
      <MarkdownDiff
        file={file}
        fileContents={{
          file,
          oldContents: [],
          newContents: md,
          canBeExpanded: true,
        }}
      />,
      container
    )

    expect(container.querySelector('#content')).toBeNull()
    expect(container.querySelector('.markdown-diff-content')).not.toBeNull()
    expect(container.querySelector('blockquote')).not.toBeNull()
    expect(container.querySelectorAll('table tr').length).toBe(2)
    expect(container.querySelectorAll('input[type="checkbox"]').length).toBe(2)
    expect(container.querySelector('pre code')?.textContent).toContain(
      'const x = 1'
    )
    expect(container.querySelector('a')?.getAttribute('href')).toBe(
      'https://github.com'
    )
  })
})

describe('DiffHeader Markdown shortcut', () => {
  let container: HTMLDivElement

  beforeEach(() => {
    container = document.createElement('div')
    document.body.appendChild(container)
  })

  afterEach(() => {
    ReactDOM.unmountComponentAtNode(container)
    container.remove()
  })

  it('toggles from diff to preview and back with Ctrl+Shift+V', () => {
    const onModeChanged = jest.fn()

    ReactDOM.render(
      <DiffHeader
        path="README.md"
        status={{ kind: AppFileStatusKind.Modified }}
        diff={null}
        markdownViewMode="diff"
        onMarkdownViewModeChanged={onModeChanged}
      />,
      container
    )

    window.dispatchEvent(
      new KeyboardEvent('keydown', {
        key: 'V',
        ctrlKey: true,
        shiftKey: true,
        cancelable: true,
      })
    )
    expect(onModeChanged).toHaveBeenCalledWith('preview')

    onModeChanged.mockClear()

    ReactDOM.render(
      <DiffHeader
        path="README.md"
        status={{ kind: AppFileStatusKind.Modified }}
        diff={null}
        markdownViewMode="preview"
        onMarkdownViewModeChanged={onModeChanged}
      />,
      container
    )

    window.dispatchEvent(
      new KeyboardEvent('keydown', {
        key: 'V',
        ctrlKey: true,
        shiftKey: true,
        cancelable: true,
      })
    )
    expect(onModeChanged).toHaveBeenCalledWith('diff')
  })

  it('ignores Ctrl+Shift+V for non-markdown files or inside inputs', () => {
    const onModeChanged = jest.fn()

    ReactDOM.render(
      <DiffHeader
        path="index.ts"
        status={{ kind: AppFileStatusKind.Modified }}
        diff={null}
        markdownViewMode="diff"
        onMarkdownViewModeChanged={onModeChanged}
      />,
      container
    )

    window.dispatchEvent(
      new KeyboardEvent('keydown', {
        key: 'V',
        ctrlKey: true,
        shiftKey: true,
        cancelable: true,
      })
    )
    expect(onModeChanged).not.toHaveBeenCalled()

    ReactDOM.render(
      <DiffHeader
        path="README.md"
        status={{ kind: AppFileStatusKind.Modified }}
        diff={null}
        markdownViewMode="diff"
        onMarkdownViewModeChanged={onModeChanged}
      />,
      container
    )

    const input = document.createElement('input')
    container.appendChild(input)
    input.dispatchEvent(
      new KeyboardEvent('keydown', {
        key: 'V',
        ctrlKey: true,
        shiftKey: true,
        bubbles: true,
        cancelable: true,
      })
    )
    expect(onModeChanged).not.toHaveBeenCalled()
  })
})
