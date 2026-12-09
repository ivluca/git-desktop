import * as React from 'react'
import DOMPurify from 'dompurify'
import { marked } from 'marked'
import memoizeOne from 'memoize-one'

import {
  AppFileStatusKind,
  CommittedFileChange,
  WorkingDirectoryFileChange,
} from '../../models/status'
import { shell } from '../../lib/app-shell'
import { highlight } from '../../lib/highlighter/worker'
import { ITokens } from '../../lib/highlighter/types'
import { IFileContents } from './syntax-highlighting'

type ChangedFile = WorkingDirectoryFileChange | CommittedFileChange

export type MarkdownViewMode = 'diff' | 'split' | 'preview'

const LanguageExtensionAliases: Record<string, string> = {
  bash: 'sh',
  zsh: 'sh',
  shell: 'sh',
  console: 'sh',
  python: 'py',
  typescript: 'ts',
  javascript: 'js',
  rust: 'rs',
  golang: 'go',
  yml: 'yaml',
  dockerfile: 'dockerfile',
  markdown: 'md',
}

function resolveExtensionForLanguage(lang: string): string {
  const lower = lang.toLowerCase()
  return LanguageExtensionAliases[lower] ?? lower
}

function renderHighlightedLine(
  lineText: string,
  lineTokens: { readonly [offset: number]: { readonly length: number; readonly token: string } } | undefined
): DocumentFragment {
  const frag = document.createDocumentFragment()
  if (lineTokens === undefined) {
    frag.appendChild(document.createTextNode(lineText))
    return frag
  }

  const offsets = Object.keys(lineTokens)
    .map(Number)
    .sort((a, b) => a - b)

  let cursor = 0
  for (const offset of offsets) {
    if (offset > cursor) {
      frag.appendChild(document.createTextNode(lineText.slice(cursor, offset)))
    }
    const { length, token } = lineTokens[offset]
    const span = document.createElement('span')
    span.className = token
    span.textContent = lineText.slice(offset, offset + length)
    frag.appendChild(span)
    cursor = Math.max(cursor, offset + length)
  }

  if (cursor < lineText.length) {
    frag.appendChild(document.createTextNode(lineText.slice(cursor)))
  }

  return frag
}

/** Returns whether the given file path is a Markdown file. */
export function isMarkdownFile(path: string): boolean {
  const lower = path.toLowerCase()
  return lower.endsWith('.md') || lower.endsWith('.markdown')
}

const renderMarkdownToHtml = memoizeOne((markdown: string): string => {
  const parsed = marked(markdown, {
    gfm: true,
    breaks: false,
  })
  return DOMPurify.sanitize(parsed)
})

interface IMarkdownDiffProps {
  readonly file: ChangedFile
  readonly fileContents: IFileContents | null
}

/** Renders a preview of a Markdown file's contents. */
export class MarkdownDiff extends React.PureComponent<IMarkdownDiffProps> {
  private containerRef = React.createRef<HTMLDivElement>()
  private contentRef = React.createRef<HTMLDivElement>()
  private isUnmounted = false

  public componentDidMount() {
    this.containerRef.current?.addEventListener('click', this.onClick)
    this.highlightCodeBlocks()
  }

  public componentDidUpdate() {
    this.highlightCodeBlocks()
  }

  public componentWillUnmount() {
    this.isUnmounted = true
    this.containerRef.current?.removeEventListener('click', this.onClick)
  }

  private async highlightCodeBlocks() {
    const contentEl = this.contentRef.current
    if (contentEl === null) {
      return
    }

    const codeElements = contentEl.querySelectorAll('pre > code')
    for (const codeEl of Array.from(codeElements)) {
      const langClass = Array.from(codeEl.classList).find(c =>
        c.startsWith('language-')
      )
      if (langClass === undefined) {
        continue
      }

      const rawLang = langClass.slice('language-'.length).trim()
      if (rawLang.length === 0) {
        continue
      }

      const text = codeEl.textContent ?? ''
      if (text.length === 0) {
        continue
      }

      const lines = text.split('\n')
      const ext = resolveExtensionForLanguage(rawLang)
      const lineIndices = lines.map((_, i) => i)

      let tokens: ITokens
      try {
        tokens = await highlight(
          lines,
          ext,
          `.${ext}`,
          4,
          lineIndices
        )
      } catch {
        continue
      }

      if (this.isUnmounted || !codeEl.isConnected) {
        return
      }

      if (Object.keys(tokens).length === 0) {
        continue
      }

      const frag = document.createDocumentFragment()
      for (let i = 0; i < lines.length; i++) {
        if (i > 0) {
          frag.appendChild(document.createTextNode('\n'))
        }
        frag.appendChild(renderHighlightedLine(lines[i], tokens[i]))
      }

      codeEl.textContent = ''
      codeEl.appendChild(frag)
    }
  }

  private onClick = (event: MouseEvent) => {
    const target = event.target
    if (!(target instanceof Element)) {
      return
    }

    const anchor = target.closest('a')
    if (anchor === null) {
      return
    }

    event.preventDefault()

    const href = anchor.getAttribute('href')
    if (href === null) {
      return
    }

    if (href.startsWith('#')) {
      const id = href.slice(1)
      if (id.length > 0 && this.contentRef.current !== null) {
        const el = this.contentRef.current.querySelector(
          `[id="${CSS.escape(id)}"]`
        )
        el?.scrollIntoView({ behavior: 'smooth' })
      }
      return
    }

    if (/^https?:\/\//i.test(anchor.href)) {
      shell.openExternal(anchor.href)
    }
  }

  public render() {
    const { file, fileContents } = this.props

    if (fileContents === null) {
      return <div className="panel empty">Loading…</div>
    }

    const isDeleted = file.status.kind === AppFileStatusKind.Deleted
    const lines = isDeleted
      ? fileContents.oldContents
      : fileContents.newContents
    const markdown = lines.join('\n')

    if (markdown.trim().length === 0) {
      return <div className="panel empty">The file is empty</div>
    }

    const html = renderMarkdownToHtml(markdown)

    return (
      <div className="markdown-diff cm-s-default" ref={this.containerRef}>
        <div className="markdown-body">
          <div
            className="markdown-diff-content"
            ref={this.contentRef}
            dangerouslySetInnerHTML={{ __html: html }}
          />
        </div>
      </div>
    )
  }
}
