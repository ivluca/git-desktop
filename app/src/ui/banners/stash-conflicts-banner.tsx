import * as React from 'react'
import { Octicon } from '../octicons'
import * as octicons from '../octicons/octicons.generated'
import { Banner } from './banner'

interface IStashConflictsBannerProps {
  readonly stashName: string
  readonly conflictedCount: number
  readonly onDismissed: () => void
}

export class StashConflictsBanner extends React.Component<
  IStashConflictsBannerProps,
  {}
> {
  public render() {
    const { stashName, conflictedCount, onDismissed } = this.props
    const fileNoun = conflictedCount === 1 ? 'file' : 'files'

    return (
      <Banner
        id="stash-conflicts-banner"
        dismissable={true}
        onDismissed={onDismissed}
      >
        <Octicon className="alert-icon" symbol={octicons.alert} />
        <div className="banner-message">
          <span>
            Conflicts found while applying <strong>{stashName}</strong>
            {conflictedCount > 0
              ? ` (${conflictedCount} conflicted ${fileNoun})`
              : ''}
            . Resolve conflicts in Changes; the stash entry was kept safely in
            your stash list.
          </span>
        </div>
      </Banner>
    )
  }
}
