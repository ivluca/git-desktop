import * as React from 'react'
import { IMenu } from '../../models/app-menu'
import { AppMenu, CloseSource } from './app-menu'
import { Dispatcher } from '../dispatcher'
import { AppMenuFoldout, FoldoutType } from '../../lib/app-state'
import { DropdownState, ToolbarDropdown } from '../toolbar'
import * as octicons from '../octicons/octicons.generated'

interface INativeMenuButtonProps {
  readonly appMenu: ReadonlyArray<IMenu>
  readonly dispatcher: Dispatcher
  readonly foldoutState: AppMenuFoldout | null
}

/**
 * Compact hamburger menu button rendered in the toolbar when the custom title bar
 * is hidden on Linux ("native" title bar style), giving one-click access to
 * File, Edit, View, Repository, Branch, and Help menus.
 */
export class NativeMenuButton extends React.Component<INativeMenuButtonProps> {
  private dropdownRef: ToolbarDropdown | null = null

  private onDropdownRef = (dropdown: ToolbarDropdown | null) => {
    this.dropdownRef = dropdown
  }

  private get isOpen(): boolean {
    return this.props.foldoutState !== null
  }

  private onDropdownStateChanged = (
    state: DropdownState,
    source: 'keyboard' | 'pointer'
  ) => {
    if (state === 'open') {
      this.props.dispatcher.setAppMenuState(menu => menu.withReset())
      this.props.dispatcher.showFoldout({
        type: FoldoutType.AppMenu,
        enableAccessKeyNavigation: source === 'keyboard',
      })
    } else {
      this.props.dispatcher.closeFoldout(FoldoutType.AppMenu)
      this.props.dispatcher.setAppMenuState(menu => menu.withReset())
    }
  }

  private onMenuClose = (closeSource: CloseSource) => {
    if (
      closeSource.type === 'keyboard' &&
      closeSource.event.key === 'Escape'
    ) {
      this.dropdownRef?.focusButton()
    }
    this.props.dispatcher.closeFoldout(FoldoutType.AppMenu)
    this.props.dispatcher.setAppMenuState(menu => menu.withReset())
  }

  private renderDropdownContent = (): JSX.Element | null => {
    if (!this.props.appMenu.length) {
      return null
    }

    return (
      <div id="app-menu-foldout" className="native-app-menu-foldout">
        <AppMenu
          state={this.props.appMenu}
          dispatcher={this.props.dispatcher}
          onClose={this.onMenuClose}
          enableAccessKeyNavigation={
            this.props.foldoutState?.enableAccessKeyNavigation ?? false
          }
          ariaLabelledby="native-app-menu-button"
        />
      </div>
    )
  }

  public render() {
    return (
      <ToolbarDropdown
        ref={this.onDropdownRef}
        className="native-menu-button"
        icon={octicons.threeBars}
        tooltip="Menu"
        dropdownState={this.isOpen ? 'open' : 'closed'}
        onDropdownStateChanged={this.onDropdownStateChanged}
        dropdownContentRenderer={this.renderDropdownContent}
        enableFocusTrap={false}
        showDisclosureArrow={false}
        buttonAriaHaspopup="menu"
      />
    )
  }
}
