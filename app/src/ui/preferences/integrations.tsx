import * as React from 'react'
import { DialogContent } from '../dialog'
import { LinkButton } from '../lib/link-button'
import { Row } from '../../ui/lib/row'
import { Select } from '../lib/select'
import { TextBox } from '../lib/text-box'
import { Checkbox, CheckboxValue } from '../lib/checkbox'
import { suggestedExternalEditor } from '../../lib/editors/shared'
import { invoke } from '../../../shims/tauri-bridge'
import { CustomIntegrationForm } from './custom-integration-form'
import { ICustomIntegration } from '../../lib/custom-integration'
import { enableCustomIntegration } from '../../lib/feature-flag'
import { TerminalCursorStyle } from '../../lib/app-state'

const CustomIntegrationValue = 'other'
const CustomShellValue = '__custom__'

interface IIntegrationsPreferencesProps {
  readonly availableEditors: ReadonlyArray<string>
  readonly selectedExternalEditor: string | null
  readonly useCustomEditor: boolean
  readonly customEditor: ICustomIntegration
  readonly terminalShell: string
  readonly terminalCursorStyle: TerminalCursorStyle
  readonly terminalCursorBlink: boolean
  readonly onSelectedEditorChanged: (editor: string) => void
  readonly onUseCustomEditorChanged: (useCustomEditor: boolean) => void
  readonly onCustomEditorChanged: (customEditor: ICustomIntegration) => void
  readonly onTerminalShellChanged: (shell: string) => void
  readonly onTerminalCursorStyleChanged: (style: TerminalCursorStyle) => void
  readonly onTerminalCursorBlinkChanged: (blink: boolean) => void
}

interface IIntegrationsPreferencesState {
  readonly selectedExternalEditor: string | null
  readonly useCustomEditor: boolean
  readonly customEditor: ICustomIntegration
  readonly detectedShells: ReadonlyArray<string>
  readonly useCustomTerminalShell: boolean
}

export class Integrations extends React.Component<
  IIntegrationsPreferencesProps,
  IIntegrationsPreferencesState
> {
  private customEditorFormRef = React.createRef<CustomIntegrationForm>()
  private unmounted = false

  public constructor(props: IIntegrationsPreferencesProps) {
    super(props)

    this.state = {
      selectedExternalEditor: this.props.selectedExternalEditor,
      useCustomEditor: this.props.useCustomEditor,
      customEditor: this.props.customEditor,
      detectedShells: [],
      useCustomTerminalShell: false,
    }
  }

  public async componentWillReceiveProps(
    nextProps: IIntegrationsPreferencesProps
  ) {
    const editors = nextProps.availableEditors
    let selectedExternalEditor = nextProps.selectedExternalEditor
    if (editors.length) {
      const indexOf = selectedExternalEditor
        ? editors.indexOf(selectedExternalEditor)
        : -1
      if (indexOf === -1) {
        selectedExternalEditor = editors[0]
        nextProps.onSelectedEditorChanged(selectedExternalEditor)
      }
    }

    this.setState({ selectedExternalEditor })
  }

  public componentDidMount(): void {
    if (enableCustomIntegration()) {
      const { availableEditors, useCustomEditor } = this.props

      if (availableEditors.length === 0 && !useCustomEditor) {
        this.setSelectedEditor(CustomIntegrationValue)
      }
    }

    void invoke<string[]>('pty_available_shells')
      .then(shells => {
        if (!this.unmounted && Array.isArray(shells)) {
          this.setState({
            detectedShells: shells,
            useCustomTerminalShell:
              this.props.terminalShell !== '' &&
              !shells.includes(this.props.terminalShell),
          })
        }
      })
      .catch(() => {
        // Fallback to System default + Custom path if command unavailable
      })
  }

  public componentWillUnmount(): void {
    this.unmounted = true
  }

  public componentDidUpdate(
    prevProps: IIntegrationsPreferencesProps,
    prevState: IIntegrationsPreferencesState
  ): void {
    if (!prevState.useCustomEditor && this.state.useCustomEditor) {
      this.customEditorFormRef.current?.focus()
    }
  }

  private onSelectedEditorChanged = (
    event: React.FormEvent<HTMLSelectElement>
  ) => {
    const value = event.currentTarget.value
    if (!value) {
      return
    }

    this.setSelectedEditor(value)
  }

  private setSelectedEditor = (editor: string) => {
    if (editor === CustomIntegrationValue) {
      this.setState({ useCustomEditor: true })
      this.props.onUseCustomEditorChanged(true)
    } else {
      this.setState({
        selectedExternalEditor: editor,
        useCustomEditor: false,
      })
      this.props.onUseCustomEditorChanged(false)
      this.props.onSelectedEditorChanged(editor)
    }
  }

  private onTerminalShellPresetChanged = (
    event: React.FormEvent<HTMLSelectElement>
  ) => {
    const val = event.currentTarget.value
    if (val === CustomShellValue) {
      this.setState({ useCustomTerminalShell: true })
    } else {
      this.setState({ useCustomTerminalShell: false })
      this.props.onTerminalShellChanged(val)
    }
  }

  private onTerminalShellTextChanged = (value: string) => {
    this.props.onTerminalShellChanged(value)
  }

  private onCursorStyleChanged = (
    event: React.FormEvent<HTMLSelectElement>
  ) => {
    const value = event.currentTarget.value
    if (value === 'block' || value === 'underline' || value === 'bar') {
      this.props.onTerminalCursorStyleChanged(value)
    }
  }

  private onCursorBlinkChanged = (event: React.FormEvent<HTMLInputElement>) => {
    this.props.onTerminalCursorBlinkChanged(event.currentTarget.checked)
  }

  private renderExternalEditor() {
    const options = this.props.availableEditors
    const { selectedExternalEditor, useCustomEditor } = this.state
    const label = enableCustomIntegration() ? undefined : 'External editor'

    if (options.length === 0 && !enableCustomIntegration()) {
      return (
        <Select label={label} disabled={true}>
          <option key="no-editors">No editors found</option>
        </Select>
      )
    }

    return (
      <Select
        label={label}
        aria-label="External editor"
        value={
          useCustomEditor
            ? CustomIntegrationValue
            : selectedExternalEditor ?? undefined
        }
        onChange={this.onSelectedEditorChanged}
      >
        {options.map(n => (
          <option key={n} value={n}>
            {n}
          </option>
        ))}
        {enableCustomIntegration() && (
          <option key={CustomIntegrationValue} value={CustomIntegrationValue}>
            {__DARWIN__
              ? 'Configure Custom Editor…'
              : 'Configure custom editor…'}
          </option>
        )}
      </Select>
    )
  }

  private renderNoExternalEditorHint() {
    const options = this.props.availableEditors
    if (options.length > 0) {
      return null
    }

    return (
      <Row>
        <div className="no-options-found">
          <span>
            No editors found.{' '}
            <LinkButton uri={suggestedExternalEditor.url}>
              Install {suggestedExternalEditor.name}?
            </LinkButton>
          </span>
        </div>
      </Row>
    )
  }

  private renderCustomExternalEditor() {
    return (
      <Row>
        <CustomIntegrationForm
          id="custom-editor"
          ref={this.customEditorFormRef}
          path={this.state.customEditor.path ?? ''}
          arguments={this.state.customEditor.arguments}
          onPathChanged={this.onCustomEditorPathChanged}
          onArgumentsChanged={this.onCustomEditorArgumentsChanged}
        />
      </Row>
    )
  }

  private onCustomEditorPathChanged = (path: string, bundleID?: string) => {
    const customEditor: ICustomIntegration = {
      path,
      bundleID,
      arguments: this.state.customEditor.arguments ?? [],
    }

    this.setState({ customEditor })
    this.props.onCustomEditorChanged(customEditor)
  }

  private onCustomEditorArgumentsChanged = (args: string) => {
    const customEditor: ICustomIntegration = {
      path: this.state.customEditor.path,
      bundleID: this.state.customEditor.bundleID,
      arguments: args,
    }

    this.setState({ customEditor })
    this.props.onCustomEditorChanged(customEditor)
  }

  private renderTerminalSection() {
    const { terminalShell, terminalCursorStyle, terminalCursorBlink } =
      this.props
    const { detectedShells, useCustomTerminalShell } = this.state
    const isDetectedOrDefault =
      terminalShell === '' || detectedShells.includes(terminalShell)
    const isCustomShell = useCustomTerminalShell || !isDetectedOrDefault
    const shellSelectValue = isCustomShell ? CustomShellValue : terminalShell

    return (
      <fieldset>
        <legend>
          <h2>Terminal</h2>
        </legend>
        <Row>
          <Select
            label="Shell"
            value={shellSelectValue}
            onChange={this.onTerminalShellPresetChanged}
          >
            <option value="">System default ($SHELL)</option>
            {detectedShells.map(shellPath => (
              <option key={shellPath} value={shellPath}>
                {shellPath}
              </option>
            ))}
            <option value={CustomShellValue}>Custom path...</option>
          </Select>
        </Row>
        {isCustomShell && (
          <Row>
            <TextBox
              label="Custom shell path or command"
              value={terminalShell}
              placeholder="e.g. /usr/bin/fish"
              onValueChanged={this.onTerminalShellTextChanged}
            />
          </Row>
        )}
        <Row>
          <Select
            label="Cursor style"
            value={terminalCursorStyle}
            onChange={this.onCursorStyleChanged}
          >
            <option value="block">Block</option>
            <option value="underline">Underline</option>
            <option value="bar">Bar</option>
          </Select>
        </Row>
        <Row>
          <Checkbox
            label="Blink cursor"
            value={terminalCursorBlink ? CheckboxValue.On : CheckboxValue.Off}
            onChange={this.onCursorBlinkChanged}
          />
        </Row>
      </fieldset>
    )
  }

  public render() {
    return (
      <DialogContent>
        <fieldset>
          <legend>
            <h2>{__DARWIN__ ? 'External Editor' : 'External editor'}</h2>
          </legend>
          <Row>{this.renderExternalEditor()}</Row>
          {this.state.useCustomEditor && this.renderCustomExternalEditor()}
          {this.renderNoExternalEditorHint()}
        </fieldset>
        {this.renderTerminalSection()}
      </DialogContent>
    )
  }
}
