import * as React from 'react'

import { Row } from '../lib/row'
import { Button } from '../lib/button'
import {
  Dialog,
  DialogError,
  DialogContent,
  DefaultDialogFooter,
} from '../dialog'
import { LinkButton } from '../lib/link-button'
import { updateStore, IUpdateState, UpdateStatus } from '../lib/update-store'
import { Disposable } from 'event-kit'
import { Loading } from '../lib/loading'
import { RelativeTime } from '../relative-time'
import { assertNever } from '../../lib/fatal-error'
import { compare } from 'compare-versions'
import {
  ReleaseNotesUri,
  LinuxReleasesUri,
  LatestReleaseApiUri,
} from '../lib/releases'
import { encodePathAsUrl } from '../../lib/path'
import { isOSNoLongerSupportedByElectron } from '../../lib/get-os'

const logoPath = __WIN32__
  ? 'static/windows-logo-64x64@2x.png'
  : 'static/logo-64x64@2x.png'
const DesktopLogo = encodePathAsUrl(__dirname, logoPath)

interface IAboutProps {
  /**
   * Event triggered when the dialog is dismissed by the user in the
   * ways described in the Dialog component's dismissible prop.
   */
  readonly onDismissed: () => void

  /**
   * The name of the currently installed (and running) application
   */
  readonly applicationName: string

  /**
   * The currently installed (and running) version of the app.
   */
  readonly applicationVersion: string

  /**
   * The currently installed (and running) architecture of the app.
   */
  readonly applicationArchitecture: string

  /** A function to call to kick off a non-staggered update check. */
  readonly onCheckForNonStaggeredUpdates: () => void

  readonly onShowAcknowledgements: () => void

  /** A function to call when the user wants to see Terms and Conditions. */
  readonly onShowTermsAndConditions: () => void
}

type LinuxUpdateCheckState =
  | { readonly kind: 'idle' }
  | { readonly kind: 'checking' }
  | { readonly kind: 'up-to-date'; readonly latestVersion: string }
  | {
      readonly kind: 'update-available'
      readonly latestVersion: string
      readonly releaseUrl: string
    }
  | { readonly kind: 'error' }

interface IAboutState {
  readonly updateState: IUpdateState
  readonly linuxUpdate: LinuxUpdateCheckState
}

/**
 * A dialog that presents information about the
 * running application such as name and version.
 */
export class About extends React.Component<IAboutProps, IAboutState> {
  private updateStoreEventHandle: Disposable | null = null

  public constructor(props: IAboutProps) {
    super(props)

    this.state = {
      updateState: updateStore.state,
      linuxUpdate: { kind: 'idle' },
    }
  }

  private onCheckLinuxUpdates = async () => {
    this.setState({ linuxUpdate: { kind: 'checking' } })
    try {
      const response = await fetch(LatestReleaseApiUri, {
        headers: { Accept: 'application/vnd.github+json' },
      })
      if (!response.ok) {
        this.setState({ linuxUpdate: { kind: 'error' } })
        return
      }
      const data = (await response.json()) as {
        readonly tag_name?: string
        readonly html_url?: string
      }
      const rawTag = (data.tag_name ?? '').trim()
      const latestVersion = rawTag.replace(/^v/i, '')
      const currentVersion = this.props.applicationVersion.replace(/^v/i, '')
      if (
        latestVersion.length > 0 &&
        compare(latestVersion, currentVersion, '>')
      ) {
        this.setState({
          linuxUpdate: {
            kind: 'update-available',
            latestVersion,
            releaseUrl: data.html_url || LinuxReleasesUri,
          },
        })
      } else {
        this.setState({
          linuxUpdate: {
            kind: 'up-to-date',
            latestVersion: latestVersion || currentVersion,
          },
        })
      }
    } catch {
      this.setState({ linuxUpdate: { kind: 'error' } })
    }
  }

  private onUpdateStateChanged = (updateState: IUpdateState) => {
    this.setState({ updateState })
  }

  public componentDidMount() {
    this.updateStoreEventHandle = updateStore.onDidChange(
      this.onUpdateStateChanged
    )
    this.setState({ updateState: updateStore.state })
  }

  public componentWillUnmount() {
    if (this.updateStoreEventHandle) {
      this.updateStoreEventHandle.dispose()
      this.updateStoreEventHandle = null
    }
  }

  private onQuitAndInstall = () => {
    updateStore.quitAndInstallUpdate()
  }

  private renderUpdateButton() {
    if (__RELEASE_CHANNEL__ === 'development') {
      return null
    }

    if (__LINUX__) {
      const { linuxUpdate } = this.state
      return (
        <>
          <Row>
            <Button
              disabled={linuxUpdate.kind === 'checking'}
              onClick={this.onCheckLinuxUpdates}
            >
              Check for Updates
            </Button>
            <LinkButton uri={LinuxReleasesUri}>View Releases</LinkButton>
          </Row>
          {linuxUpdate.kind === 'checking' && (
            <Row className="update-status">
              <Loading />
              <span>Checking for updates...</span>
            </Row>
          )}
          {linuxUpdate.kind === 'up-to-date' && (
            <Row className="update-status">
              <span>
                You have the latest version (v{linuxUpdate.latestVersion}).
              </span>
            </Row>
          )}
          {linuxUpdate.kind === 'update-available' && (
            <Row className="update-status">
              <span>
                New version available: v{linuxUpdate.latestVersion}.{' '}
                <LinkButton uri={linuxUpdate.releaseUrl}>
                  Download .deb
                </LinkButton>
              </span>
            </Row>
          )}
          {linuxUpdate.kind === 'error' && (
            <Row className="update-status">
              <span>Could not check for updates.</span>
            </Row>
          )}
        </>
      )
    }

    const updateStatus = this.state.updateState.status

    switch (updateStatus) {
      case UpdateStatus.UpdateReady:
        return (
          <Row>
            <Button onClick={this.onQuitAndInstall}>
              Quit and Install Update
            </Button>
          </Row>
        )
      case UpdateStatus.UpdateNotAvailable:
      case UpdateStatus.CheckingForUpdates:
      case UpdateStatus.UpdateAvailable:
      case UpdateStatus.UpdateNotChecked:
        const disabled =
          ![
            UpdateStatus.UpdateNotChecked,
            UpdateStatus.UpdateNotAvailable,
          ].includes(updateStatus) || isOSNoLongerSupportedByElectron()

        const buttonTitle = 'Check for Updates'

        return (
          <Row>
            <Button
              disabled={disabled}
              onClick={this.props.onCheckForNonStaggeredUpdates}
            >
              {buttonTitle}
            </Button>
          </Row>
        )
      default:
        return assertNever(
          updateStatus,
          `Unknown update status ${updateStatus}`
        )
    }
  }

  private renderCheckingForUpdate() {
    return (
      <Row className="update-status">
        <Loading />
        <span>Checking for updates…</span>
      </Row>
    )
  }

  private renderUpdateAvailable() {
    return (
      <Row className="update-status">
        <Loading />
        <span>Downloading update…</span>
      </Row>
    )
  }

  private renderUpdateNotAvailable() {
    const lastCheckedDate = this.state.updateState.lastSuccessfulCheck

    // This case is rendered as an error
    if (!lastCheckedDate) {
      return null
    }

    return (
      <p className="update-status">
        You have the latest version (last checked{' '}
        <RelativeTime date={lastCheckedDate} />)
      </p>
    )
  }

  private renderUpdateReady() {
    return (
      <p className="update-status">
        An update has been downloaded and is ready to be installed.
      </p>
    )
  }

  private renderUpdateDetails() {
    if (__LINUX__) {
      return (
        <p>
          Please visit the GitHub Desktop for Linux release page for
          Linux-specific release notes and to download the latest version.
        </p>
      )
    }

    if (__RELEASE_CHANNEL__ === 'development') {
      return (
        <p>
          The application is currently running in development and will not
          receive any updates.
        </p>
      )
    }

    const updateState = this.state.updateState

    switch (updateState.status) {
      case UpdateStatus.CheckingForUpdates:
        return this.renderCheckingForUpdate()
      case UpdateStatus.UpdateAvailable:
        return this.renderUpdateAvailable()
      case UpdateStatus.UpdateNotAvailable:
        return this.renderUpdateNotAvailable()
      case UpdateStatus.UpdateReady:
        return this.renderUpdateReady()
      case UpdateStatus.UpdateNotChecked:
        return null
      default:
        return assertNever(
          updateState.status,
          `Unknown update status ${updateState.status}`
        )
    }
  }

  private renderUpdateErrors() {
    if (__LINUX__) {
      return null
    }

    if (__RELEASE_CHANNEL__ === 'development') {
      return null
    }

    if (isOSNoLongerSupportedByElectron()) {
      return (
        <DialogError>
          This operating system is no longer supported. Software updates have
          been disabled.{' '}
          <LinkButton uri="https://docs.github.com/en/desktop/installing-and-configuring-github-desktop/overview/supported-operating-systems">
            Supported operating systems
          </LinkButton>
        </DialogError>
      )
    }

    if (!this.state.updateState.lastSuccessfulCheck) {
      return (
        <DialogError>
          Couldn't determine the last time an update check was performed. You
          may be running an old version. Please try manually checking for
          updates and contact GitHub Support if the problem persists
        </DialogError>
      )
    }

    return null
  }

  private renderBetaLink() {
    if (__RELEASE_CHANNEL__ === 'beta') {
      return
    }

    if (__LINUX__) {
      return
    }

    return (
      <div>
        <p className="no-padding">Looking for the latest features?</p>
        <p className="no-padding">
          Check out the{' '}
          <LinkButton uri="https://desktop.github.com/beta">
            Beta Channel
          </LinkButton>
        </p>
      </div>
    )
  }

  public render() {
    const name = this.props.applicationName
    const version = this.props.applicationVersion
    const releaseNotesLink = (
      <LinkButton uri={ReleaseNotesUri}>release notes</LinkButton>
    )

    const versionText = __DEV__ ? `Build ${version}` : `Version ${version}`
    const titleId = 'Dialog_about'

    return (
      <Dialog
        id="about"
        titleId={titleId}
        onSubmit={this.props.onDismissed}
        onDismissed={this.props.onDismissed}
      >
        {this.renderUpdateErrors()}
        <DialogContent>
          <Row className="logo">
            <img
              src={DesktopLogo}
              alt="GitHub Desktop"
              width="64"
              height="64"
            />
          </Row>
          <h1 id={titleId}>About {name}</h1>
          <p className="no-padding">
            <span className="selectable-text">
              {versionText}
              {this.props.applicationArchitecture
                ? ` (${this.props.applicationArchitecture})`
                : null}
            </span>{' '}
            ({releaseNotesLink})
          </p>
          <p className="no-padding">
            <LinkButton onClick={this.props.onShowTermsAndConditions}>
              Terms and Conditions
            </LinkButton>
          </p>
          <p>
            <LinkButton onClick={this.props.onShowAcknowledgements}>
              License and Open Source Notices
            </LinkButton>
          </p>
          {this.renderUpdateDetails()}
          {this.renderUpdateButton()}
          {this.renderBetaLink()}
        </DialogContent>
        <DefaultDialogFooter />
      </Dialog>
    )
  }
}
