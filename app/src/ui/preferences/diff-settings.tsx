import * as React from 'react'
import { DialogContent } from '../dialog'
import { Row } from '../lib/row'
import { Select } from '../lib/select'
import { TextBox } from '../lib/text-box'
import { Button } from '../lib/button'
import {
  diffFontFamilyDefault,
  diffFontSizeDefault,
  previewFontFamilyDefault,
  previewFontSizeDefault,
  terminalFontFamilyDefault,
  terminalFontSizeDefault,
} from '../../lib/stores/app-store'

const DiffFontSizes: ReadonlyArray<number> = [
  9, 10, 11, 12, 13, 14, 15, 16, 18, 20,
]

const PreviewFontSizes: ReadonlyArray<number> = [
  11, 12, 13, 14, 15, 16, 18, 20, 22,
]

const TerminalFontSizes: ReadonlyArray<number> = [
  10, 11, 12, 13, 14, 15, 16, 18, 20, 22,
]

interface IDiffSettingsProps {
  readonly diffFontFamily: string
  readonly onDiffFontFamilyChanged: (fontFamily: string) => void
  readonly diffFontSize: number
  readonly onDiffFontSizeChanged: (fontSize: number) => void
  readonly previewFontFamily: string
  readonly onPreviewFontFamilyChanged: (fontFamily: string) => void
  readonly previewFontSize: number
  readonly onPreviewFontSizeChanged: (fontSize: number) => void
  readonly terminalFontFamily: string
  readonly onTerminalFontFamilyChanged: (fontFamily: string) => void
  readonly terminalFontSize: number
  readonly onTerminalFontSizeChanged: (fontSize: number) => void
}

export class DiffSettings extends React.Component<IDiffSettingsProps> {
  private onDiffFontSizeChanged = (
    event: React.FormEvent<HTMLSelectElement>
  ) => {
    this.props.onDiffFontSizeChanged(parseInt(event.currentTarget.value, 10))
  }

  private onPreviewFontSizeChanged = (
    event: React.FormEvent<HTMLSelectElement>
  ) => {
    this.props.onPreviewFontSizeChanged(parseInt(event.currentTarget.value, 10))
  }

  private onTerminalFontSizeChanged = (
    event: React.FormEvent<HTMLSelectElement>
  ) => {
    this.props.onTerminalFontSizeChanged(
      parseInt(event.currentTarget.value, 10)
    )
  }

  private onResetDefaults = () => {
    this.props.onDiffFontFamilyChanged(diffFontFamilyDefault)
    this.props.onDiffFontSizeChanged(diffFontSizeDefault)
    this.props.onPreviewFontFamilyChanged(previewFontFamilyDefault)
    this.props.onPreviewFontSizeChanged(previewFontSizeDefault)
    this.props.onTerminalFontFamilyChanged(terminalFontFamilyDefault)
    this.props.onTerminalFontSizeChanged(terminalFontSizeDefault)
  }

  public render() {
    const {
      diffFontFamily,
      diffFontSize,
      previewFontFamily,
      previewFontSize,
      terminalFontFamily,
      terminalFontSize,
    } = this.props

    return (
      <DialogContent>
        <div className="advanced-section">
          <h2>Diff Code</h2>

          <Row>
            <TextBox
              label="Font family"
              placeholder="Default (app monospace)"
              value={diffFontFamily}
              onValueChanged={this.props.onDiffFontFamilyChanged}
            />
          </Row>

          <Select
            label="Font size"
            value={diffFontSize.toString()}
            onChange={this.onDiffFontSizeChanged}
          >
            {DiffFontSizes.map(size => (
              <option key={size} value={size}>
                {size === diffFontSizeDefault
                  ? `${size}px (default)`
                  : `${size}px`}
              </option>
            ))}
          </Select>

          <div
            className="diff-font-preview-box"
            style={{
              fontFamily: diffFontFamily || 'var(--font-family-monospace)',
              fontSize: `${diffFontSize}px`,
            }}
          >
            <div>+ const greeting = &quot;Hello GitHub Desktop&quot;</div>
            <div>- const greeting = &quot;Hello World&quot;</div>
          </div>
        </div>

        <div className="advanced-section">
          <h2>Markdown Preview</h2>

          <Row>
            <TextBox
              label="Font family"
              placeholder="Default (app UI font)"
              value={previewFontFamily}
              onValueChanged={this.props.onPreviewFontFamilyChanged}
            />
          </Row>

          <Select
            label="Font size"
            value={previewFontSize.toString()}
            onChange={this.onPreviewFontSizeChanged}
          >
            {PreviewFontSizes.map(size => (
              <option key={size} value={size}>
                {size === previewFontSizeDefault
                  ? `${size}px (default)`
                  : `${size}px`}
              </option>
            ))}
          </Select>

          <div
            className="diff-font-preview-box"
            style={{
              fontFamily:
                previewFontFamily ||
                '-apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif',
              fontSize: `${previewFontSize}px`,
            }}
          >
            <strong>Preview Heading</strong> - Tiếng Việt &amp; English sample
            text.
          </div>
        </div>

        <div className="advanced-section">
          <h2>Terminal</h2>

          <Row>
            <TextBox
              label="Font family"
              placeholder="Default (app monospace)"
              value={terminalFontFamily}
              onValueChanged={this.props.onTerminalFontFamilyChanged}
            />
          </Row>

          <Select
            label="Font size"
            value={terminalFontSize.toString()}
            onChange={this.onTerminalFontSizeChanged}
          >
            {TerminalFontSizes.map(size => (
              <option key={size} value={size}>
                {size === terminalFontSizeDefault
                  ? `${size}px (default)`
                  : `${size}px`}
              </option>
            ))}
          </Select>

          <div
            className="diff-font-preview-box"
            style={{
              fontFamily: terminalFontFamily || 'monospace',
              fontSize: `${terminalFontSize}px`,
            }}
          >
            $ git status --short
          </div>
        </div>

        <Row>
          <Button onClick={this.onResetDefaults}>Reset to defaults</Button>
        </Row>
      </DialogContent>
    )
  }
}
