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
import { IFileContents } from './syntax-highlighting'

type ChangedFile = WorkingDirectoryFileChange | CommittedFileChange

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

  public componentDidMount() {
    this.containerRef.current?.addEventListener('click', this.onClick)
  }

  public componentWillUnmount() {
    this.containerRef.current?.removeEventListener('click', this.onClick)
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
      <div className="markdown-diff" ref={this.containerRef}>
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
