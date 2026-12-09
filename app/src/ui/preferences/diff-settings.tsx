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
} from '../../lib/stores/app-store'

const CustomFontValue = '__custom__'

const DiffFontPresets: ReadonlyArray<{
  readonly label: string
  readonly value: string
}> = [
  { label: 'Default (JetBrains Mono, monospace)', value: '' },
  { label: 'JetBrains Mono', value: "'JetBrains Mono', monospace" },
  { label: 'Fira Code', value: "'Fira Code', monospace" },
  { label: 'Cascadia Code', value: "'Cascadia Code', monospace" },
  { label: 'Source Code Pro', value: "'Source Code Pro', monospace" },
  { label: 'Ubuntu Mono', value: "'Ubuntu Mono', monospace" },
  { label: 'System monospace', value: 'monospace' },
]

const PreviewFontPresets: ReadonlyArray<{
  readonly label: string
  readonly value: string
}> = [
  { label: 'Default (System UI)', value: '' },
  { label: 'Inter', value: "'Inter', sans-serif" },
  { label: 'Noto Sans', value: "'Noto Sans', sans-serif" },
  { label: 'Roboto', value: "'Roboto', sans-serif" },
  { label: 'Georgia (Serif)', value: 'Georgia, serif' },
  { label: 'Monospace', value: 'var(--font-family-monospace)' },
]

const DiffFontSizes: ReadonlyArray<number> = [
  9, 10, 11, 12, 13, 14, 15, 16, 18, 20,
]

const PreviewFontSizes: ReadonlyArray<number> = [
  11, 12, 13, 14, 15, 16, 18, 20, 22,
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
}

function isPresetValue(
  presets: ReadonlyArray<{ readonly value: string }>,
  value: string
): boolean {
  return presets.some(p => p.value === value)
}

export class DiffSettings extends React.Component<IDiffSettingsProps> {
  private onDiffPresetChanged = (event: React.FormEvent<HTMLSelectElement>) => {
    const val = event.currentTarget.value
    if (val === CustomFontValue) {
      if (isPresetValue(DiffFontPresets, this.props.diffFontFamily)) {
        this.props.onDiffFontFamilyChanged('monospace')
      }
    } else {
      this.props.onDiffFontFamilyChanged(val)
    }
  }

  private onDiffFontSizeChanged = (
    event: React.FormEvent<HTMLSelectElement>
  ) => {
    this.props.onDiffFontSizeChanged(parseInt(event.currentTarget.value, 10))
  }

  private onPreviewPresetChanged = (
    event: React.FormEvent<HTMLSelectElement>
  ) => {
    const val = event.currentTarget.value
    if (val === CustomFontValue) {
      if (isPresetValue(PreviewFontPresets, this.props.previewFontFamily)) {
        this.props.onPreviewFontFamilyChanged('sans-serif')
      }
    } else {
      this.props.onPreviewFontFamilyChanged(val)
    }
  }

  private onPreviewFontSizeChanged = (
    event: React.FormEvent<HTMLSelectElement>
  ) => {
    this.props.onPreviewFontSizeChanged(parseInt(event.currentTarget.value, 10))
  }

  private onResetDefaults = () => {
    this.props.onDiffFontFamilyChanged(diffFontFamilyDefault)
    this.props.onDiffFontSizeChanged(diffFontSizeDefault)
    this.props.onPreviewFontFamilyChanged(previewFontFamilyDefault)
    this.props.onPreviewFontSizeChanged(previewFontSizeDefault)
  }

  public render() {
    const {
      diffFontFamily,
      diffFontSize,
      previewFontFamily,
      previewFontSize,
    } = this.props

    const diffIsPreset = isPresetValue(DiffFontPresets, diffFontFamily)
    const previewIsPreset = isPresetValue(PreviewFontPresets, previewFontFamily)

    return (
      <DialogContent>
        <div className="advanced-section">
          <h2>Diff Code</h2>

          <Select
            label="Font family"
            value={diffIsPreset ? diffFontFamily : CustomFontValue}
            onChange={this.onDiffPresetChanged}
          >
            {DiffFontPresets.map(p => (
              <option key={p.label} value={p.value}>
                {p.label}
              </option>
            ))}
            <option value={CustomFontValue}>Custom...</option>
          </Select>

          {!diffIsPreset && (
            <Row>
              <TextBox
                label="Custom font family"
                placeholder="e.g. 'Fira Code', monospace"
                value={diffFontFamily}
                onValueChanged={this.props.onDiffFontFamilyChanged}
              />
            </Row>
          )}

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

          <Select
            label="Font family"
            value={previewIsPreset ? previewFontFamily : CustomFontValue}
            onChange={this.onPreviewPresetChanged}
          >
            {PreviewFontPresets.map(p => (
              <option key={p.label} value={p.value}>
                {p.label}
              </option>
            ))}
            <option value={CustomFontValue}>Custom...</option>
          </Select>

          {!previewIsPreset && (
            <Row>
              <TextBox
                label="Custom font family"
                placeholder="e.g. 'Inter', sans-serif"
                value={previewFontFamily}
                onValueChanged={this.props.onPreviewFontFamilyChanged}
              />
            </Row>
          )}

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
            <strong>Preview Heading</strong> — Tiếng Việt &amp; English sample
            text.
          </div>
        </div>

        <Row>
          <Button onClick={this.onResetDefaults}>Reset to defaults</Button>
        </Row>
      </DialogContent>
    )
  }
}
