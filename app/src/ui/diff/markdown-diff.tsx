import * as React from 'react'
import * as Path from 'path'
import { readFile } from 'fs/promises'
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

const ImageMimeTypes: Record<string, string> = {
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.gif': 'image/gif',
  '.webp': 'image/webp',
  '.svg': 'image/svg+xml',
  '.ico': 'image/x-icon',
  '.bmp': 'image/bmp',
  '.avif': 'image/avif',
}

/**
 * Resolve a Markdown relative image src against the repository root and
 * markdown file path, returning null for remote URLs or paths escaping the repo.
 */
export function resolveMarkdownImagePath(
  rawSrc: string,
  repositoryPath: string,
  markdownFilePath: string
): string | null {
  const trimmed = rawSrc.trim()
  if (
    trimmed.length === 0 ||
    /^(https?:|data:|blob:|mailto:|#|\/\/)/i.test(trimmed)
  ) {
    return null
  }

  const withoutQuery = trimmed.split(/[?#]/, 1)[0]
  if (withoutQuery.length === 0) {
    return null
  }

  let decoded: string
  try {
    decoded = decodeURIComponent(withoutQuery)
  } catch {
    decoded = withoutQuery
  }

  const repoRoot = Path.resolve(repositoryPath)
  const mdDir = Path.dirname(Path.resolve(repoRoot, markdownFilePath))
  const candidate = decoded.startsWith('/')
    ? Path.resolve(repoRoot, decoded.slice(1))
    : Path.resolve(mdDir, decoded)

  if (candidate !== repoRoot && !candidate.startsWith(repoRoot + Path.sep)) {
    return null
  }

  return candidate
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
  readonly repositoryPath?: string
}

/** Renders a preview of a Markdown file's contents. */
export class MarkdownDiff extends React.PureComponent<IMarkdownDiffProps> {
  private containerRef = React.createRef<HTMLDivElement>()
  private contentRef = React.createRef<HTMLDivElement>()
  private isUnmounted = false
  private objectUrls: string[] = []

  public componentDidMount() {
    this.containerRef.current?.addEventListener('click', this.onClick)
    this.highlightCodeBlocks()
    this.resolveLocalImages()
  }

  public componentDidUpdate() {
    this.highlightCodeBlocks()
    this.resolveLocalImages()
  }

  public componentWillUnmount() {
    this.isUnmounted = true
    this.containerRef.current?.removeEventListener('click', this.onClick)
    this.revokeObjectUrls()
  }

  private revokeObjectUrls() {
    for (const url of this.objectUrls) {
      URL.revokeObjectURL(url)
    }
    this.objectUrls = []
  }

  private async resolveLocalImages() {
    const contentEl = this.contentRef.current
    const { repositoryPath, file } = this.props
    if (contentEl === null || repositoryPath === undefined) {
      return
    }

    const images = contentEl.querySelectorAll('img[src]')
    for (const img of Array.from(images)) {
      const rawSrc = img.getAttribute('src')
      if (rawSrc === null) {
        continue
      }

      const resolved = resolveMarkdownImagePath(
        rawSrc,
        repositoryPath,
        file.path
      )
      if (resolved === null) {
        continue
      }

      const ext = Path.extname(resolved).toLowerCase()
      const mime = ImageMimeTypes[ext]
      if (mime === undefined) {
        continue
      }

      try {
        const bytes = await readFile(resolved)
        if (this.isUnmounted || !img.isConnected) {
          return
        }
        const blob = new Blob([new Uint8Array(bytes)], { type: mime })
        const url = URL.createObjectURL(blob)
        this.objectUrls.push(url)
        img.setAttribute('src', url)
      } catch {
        // Leave missing/unreadable local images as-is
      }
    }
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
