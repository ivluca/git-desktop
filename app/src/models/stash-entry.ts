import { CommittedFileChange } from './status'

export interface IStashEntry {
  /** The fully qualified name of the entry i.e., `refs/stash@{0}` */
  readonly name: string

  /** The name of the branch at the time the entry was created. */
  readonly branchName: string

  /** The SHA of the commit object created as a result of stashing. */
  readonly stashSha: string

  /** The list of files this stash touches */
  readonly files: StashedFileChanges

  readonly tree: string
  readonly parents: ReadonlyArray<string>
}

/** Whether file changes for a stash entry are loaded or not */
export enum StashedChangesLoadStates {
  NotLoaded = 'NotLoaded',
  Loading = 'Loading',
  Loaded = 'Loaded',
}

/**
 * The status of stashed file changes
 *
 * When the status us `Loaded` all the files associated
 * with the stash are made available.
 */
export type StashedFileChanges =
  | {
      readonly kind:
        | StashedChangesLoadStates.NotLoaded
        | StashedChangesLoadStates.Loading
    }
  | {
      readonly kind: StashedChangesLoadStates.Loaded
      readonly files: ReadonlyArray<CommittedFileChange>
    }

export type StashCallback = (stashEntry: IStashEntry) => Promise<void>

/** Lightweight summary item for any Git stash entry (CLI or Desktop). */
export interface IGitStashItem {
  /** Reflog selector e.g. `refs/stash@{0}` */
  readonly name: string
  /** Short display label e.g. `stash@{0}` */
  readonly shortName: string
  /** Commit SHA of the stash entry */
  readonly stashSha: string
  /** Branch name extracted from the stash subject, if present */
  readonly branchName: string | null
  /** Human-readable summary message */
  readonly summary: string
}

export interface IPopGitStashResult {
  readonly hasConflicts: boolean
  readonly stashName: string
}
