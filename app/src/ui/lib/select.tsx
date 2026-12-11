import * as React from 'react'
import { createUniqueId, releaseUniqueId } from './id-pool'

interface ISelectProps {
  /** The label for the select control. */
  readonly label?: string

  /** The value of the select control. */
  readonly value?: string

  /** The default value of the select control. */
  readonly defaultValue?: string

  /** Whether or not the select control is disabled. False by default. */
  readonly disabled?: boolean

  /** Called when the user changes the selected valued. */
  readonly onChange?: (event: React.FormEvent<HTMLSelectElement>) => void

  /** Accessible label when no visible label is given. */
  readonly 'aria-label'?: string
}

interface ISelectState {
  readonly inputId?: string
  readonly isOpen: boolean
  readonly selectedValue?: string
  readonly menuRect: { top: number; left: number; width: number } | null
}

interface IOptionItem {
  readonly value: string
  readonly label: React.ReactNode
  readonly disabled: boolean
}

/**
 * A select element with app-standard styles.
 *
 * Renders a custom dropdown (instead of the native popup, which does not
 * render correctly inside the Tauri/WebKitGTK webview) while keeping the
 * `<option>` children API.
 */
export class Select extends React.Component<ISelectProps, ISelectState> {
  private buttonRef = React.createRef<HTMLButtonElement>()

  public constructor(props: ISelectProps) {
    super(props)
    this.state = {
      isOpen: false,
      selectedValue: props.defaultValue,
      menuRect: null,
    }
  }

  public componentWillMount() {
    const friendlyName = this.props.label || 'unknown'
    const inputId = createUniqueId(`Select_${friendlyName}`)

    this.setState({ inputId })
  }

  public componentWillUnmount() {
    this.removeListeners()
    if (this.state.inputId) {
      releaseUniqueId(this.state.inputId)
    }
  }

  private addListeners() {
    document.addEventListener('mousedown', this.onDocumentMouseDown, true)
    window.addEventListener('resize', this.close)
  }

  private removeListeners() {
    document.removeEventListener('mousedown', this.onDocumentMouseDown, true)
    window.removeEventListener('resize', this.close)
  }

  private onDocumentMouseDown = (e: MouseEvent) => {
    const target = e.target as HTMLElement | null
    if (
      target !== null &&
      (target.closest('.select-menu') !== null ||
        this.buttonRef.current?.contains(target))
    ) {
      return
    }
    this.close()
  }

  private close = () => {
    if (this.state.isOpen) {
      this.removeListeners()
      this.setState({ isOpen: false, menuRect: null })
    }
  }

  private getOptions(): ReadonlyArray<IOptionItem> {
    const items: IOptionItem[] = []
    React.Children.forEach(this.props.children, child => {
      if (!React.isValidElement(child)) {
        return
      }
      const props = child.props as {
        value?: string
        children?: React.ReactNode
        disabled?: boolean
      }
      const label = props.children
      const value =
        props.value !== undefined
          ? String(props.value)
          : typeof label === 'string'
          ? label
          : ''
      items.push({ value, label, disabled: props.disabled === true })
    })
    return items
  }

  private getCurrentValue(options: ReadonlyArray<IOptionItem>) {
    const value =
      this.props.value !== undefined
        ? this.props.value
        : this.state.selectedValue
    if (value !== undefined) {
      return value
    }
    return options.length > 0 ? options[0].value : undefined
  }

  private toggle = () => {
    if (this.props.disabled) {
      return
    }
    if (this.state.isOpen) {
      this.close()
      return
    }
    this.addListeners()
    this.setState({ isOpen: true, menuRect: { top: 0, left: 0, width: 0 } })
  }

  private onButtonKeyDown = (e: React.KeyboardEvent<HTMLButtonElement>) => {
    if (e.key === 'Escape' && this.state.isOpen) {
      e.preventDefault()
      e.stopPropagation()
      this.close()
    }
  }

  private onSelect(value: string) {
    this.close()
    this.setState({ selectedValue: value })
    if (this.props.onChange) {
      const event = {
        currentTarget: { value },
        target: { value },
      } as unknown as React.FormEvent<HTMLSelectElement>
      this.props.onChange(event)
    }
    this.buttonRef.current?.focus()
  }

  private renderLabel() {
    const label = this.props.label
    const inputId = this.state.inputId

    return label ? <label htmlFor={inputId}>{label}</label> : null
  }

  private renderMenu(
    options: ReadonlyArray<IOptionItem>,
    current: string | undefined
  ) {
    const { isOpen, menuRect } = this.state
    if (!isOpen || menuRect === null) {
      return null
    }

    return (
      <ul
        className="select-menu"
        role="listbox"
      >
        {options.map(o => (
          <li
            key={o.value}
            role="option"
            aria-selected={o.value === current}
            aria-disabled={o.disabled}
            className={o.value === current ? 'selected' : undefined}
            onClick={o.disabled ? undefined : () => this.onSelect(o.value)}
          >
            {o.label}
          </li>
        ))}
      </ul>
    )
  }

  public render() {
    const options = this.getOptions()
    const current = this.getCurrentValue(options)
    const selected = options.find(o => o.value === current)

    return (
      <div className="select-component">
        {this.renderLabel()}
        <button
          type="button"
          id={this.state.inputId}
          ref={this.buttonRef}
          className="select-button"
          aria-haspopup="listbox"
          aria-expanded={this.state.isOpen}
          aria-label={this.props['aria-label']}
          disabled={this.props.disabled}
          onClick={this.toggle}
          onKeyDown={this.onButtonKeyDown}
        >
          <span className="select-button-text">
            {selected ? selected.label : ''}
          </span>
        </button>
        {this.renderMenu(options, current)}
      </div>
    )
  }
}
