import { GitError as DugiteError } from 'dugite'
import { git, GitError } from './core'
import { Repository } from '../../models/repository'
import {
  IStashEntry,
  IGitStashItem,
  IPopGitStashResult,
  StashedChangesLoadStates,
  StashedFileChanges,
} from '../../models/stash-entry'
import {
  WorkingDirectoryFileChange,
  CommittedFileChange,
  AppFileStatusKind,
} from '../../models/status'
import { parseRawLogWithNumstat } from './log'
import { stageFiles } from './update-index'
import { Branch } from '../../models/branch'
import { createLogParser } from './git-delimiter-parser'

export const DesktopStashEntryMarker = '!!GitHub_Desktop'

/**
 * RegEx for determining if a stash entry is created by Desktop
 *
 * This is done by looking for a magic string with the following
 * format: `!!GitHub_Desktop<branch>`
 */
const desktopStashEntryMessageRe = /!!GitHub_Desktop<(.+)>$/

type StashResult = {
  /** The stash entries created by Desktop */
  readonly desktopEntries: ReadonlyArray<IStashEntry>

  /** All stash entries in LIFO order (both CLI and Desktop) */
  readonly allEntries: ReadonlyArray<IGitStashItem>

  /**
   * The total amount of stash entries,
   * i.e. stash entries created both by Desktop and outside of Desktop
   */
  readonly stashEntryCount: number
}

function parseStashSubject(message: string): {
  readonly branchName: string | null
  readonly summary: string
} {
  const desktopBranch = extractBranchFromMessage(message)
  if (desktopBranch !== null) {
    return {
      branchName: desktopBranch,
      summary: `Stashed changes on ${desktopBranch}`,
    }
  }

  const customOnMatch = /^On ([^:]+):\s*(.+)$/.exec(message)
  if (customOnMatch !== null) {
    return {
      branchName: customOnMatch[1],
      summary: customOnMatch[2].trim(),
    }
  }

  const wipOnMatch = /^WIP on ([^:]+):\s*(.+)$/.exec(message)
  if (wipOnMatch !== null) {
    return {
      branchName: wipOnMatch[1],
      summary: `WIP: ${wipOnMatch[2].trim()}`,
    }
  }

  return {
    branchName: null,
    summary: message.trim() || 'Stashed changes',
  }
}

/**
 * Get the list of stash entries created by Desktop in the current repository
 * using the default ordering of refs (which is LIFO ordering),
 * as well as the total amount of stash entries.
 */
export async function getStashes(repository: Repository): Promise<StashResult> {
  const { formatArgs, parse } = createLogParser({
    name: '%gD',
    stashSha: '%H',
    message: '%gs',
    tree: '%T',
    parents: '%P',
  })

  const result = await git(
    ['log', '-g', ...formatArgs, 'refs/stash', '--'],
    repository.path,
    'getStashEntries',
    { successExitCodes: new Set([0, 128]) }
  )

  // There's no refs/stashes reflog in the repository or it's not
  // even a repository. In either case we don't care
  if (result.exitCode === 128) {
    return { desktopEntries: [], allEntries: [], stashEntryCount: 0 }
  }

  const desktopEntries: Array<IStashEntry> = []
  const allEntries: Array<IGitStashItem> = []
  const files: StashedFileChanges = { kind: StashedChangesLoadStates.NotLoaded }

  const entries = parse(result.stdout)

  for (const { name, message, stashSha, tree, parents } of entries) {
    const parsedSubject = parseStashSubject(message)
    allEntries.push({
      name,
      shortName: name.replace(/^refs\//, ''),
      stashSha,
      branchName: parsedSubject.branchName,
      summary: parsedSubject.summary,
    })

    const branchName = extractBranchFromMessage(message)

    if (branchName !== null) {
      desktopEntries.push({
        name,
        stashSha,
        branchName,
        tree,
        parents: parents.length > 0 ? parents.split(' ') : [],
        files,
      })
    }
  }

  return { desktopEntries, allEntries, stashEntryCount: entries.length }
}

/**
 * Moves a stash entry to a different branch by means of creating
 * a new stash entry associated with the new branch and dropping the old
 * stash entry.
 */
export async function moveStashEntry(
  repository: Repository,
  { stashSha, parents, tree }: IStashEntry,
  branchName: string
) {
  const message = `On ${branchName}: ${createDesktopStashMessage(branchName)}`
  const parentArgs = parents.flatMap(p => ['-p', p])

  const { stdout: commitId } = await git(
    ['commit-tree', ...parentArgs, '-m', message, '--no-gpg-sign', tree],
    repository.path,
    'moveStashEntryToBranch'
  )

  await git(
    ['stash', 'store', '-m', message, commitId.trim()],
    repository.path,
    'moveStashEntryToBranch'
  )

  await dropDesktopStashEntry(repository, stashSha)
}

/**
 * Returns the last Desktop created stash entry for the given branch
 */
export async function getLastDesktopStashEntryForBranch(
  repository: Repository,
  branch: Branch | string
) {
  const stash = await getStashes(repository)
  const branchName = typeof branch === 'string' ? branch : branch.name

  // Since stash objects are returned in a LIFO manner, the first
  // entry found is guaranteed to be the last entry created
  return (
    stash.desktopEntries.find(stash => stash.branchName === branchName) || null
  )
}

/** Creates a stash entry message that indicates the entry was created by Desktop */
export function createDesktopStashMessage(branchName: string) {
  return `${DesktopStashEntryMarker}<${branchName}>`
}

/**
 * Stash the working directory changes for the current branch
 */
export async function createDesktopStashEntry(
  repository: Repository,
  branch: Branch | string,
  untrackedFilesToStage: ReadonlyArray<WorkingDirectoryFileChange>
): Promise<boolean> {
  // We must ensure that no untracked files are present before stashing
  // See https://github.com/desktop/desktop/pull/8085
  // First ensure that all changes in file are selected
  // (in case the user has not explicitly checked the checkboxes for the untracked files)
  const fullySelectedUntrackedFiles = untrackedFilesToStage.map(x =>
    x.withIncludeAll(true)
  )
  await stageFiles(repository, fullySelectedUntrackedFiles)

  const branchName = typeof branch === 'string' ? branch : branch.name
  const message = createDesktopStashMessage(branchName)
  const args = ['stash', 'push', '-m', message]

  const result = await git(args, repository.path, 'createStashEntry', {
    successExitCodes: new Set<number>([0, 1]),
  })

  if (result.exitCode === 1) {
    // search for any line starting with `error:` -  /m here to ensure this is
    // applied to each line, without needing to split the text
    const errorPrefixRe = /^error: /m

    const matches = errorPrefixRe.exec(result.stderr)
    if (matches !== null && matches.length > 0) {
      // rethrow, because these messages should prevent the stash from being created
      throw new GitError(result, args)
    }

    // if no error messages were emitted by Git, we should log but continue because
    // a valid stash was created and this should not interfere with the checkout

    log.info(
      `[createDesktopStashEntry] a stash was created successfully but exit code ${result.exitCode} reported. stderr: ${result.stderr}`
    )
  }

  // Stash doesn't consider it an error that there aren't any local changes to save.
  if (result.stdout === 'No local changes to save\n') {
    return false
  }

  return true
}

async function getStashEntryMatchingSha(repository: Repository, sha: string) {
  const stash = await getStashes(repository)
  return stash.desktopEntries.find(e => e.stashSha === sha) || null
}

/**
 * Removes the given stash entry if it exists
 *
 * @param stashSha the SHA that identifies the stash entry
 */
export async function dropDesktopStashEntry(
  repository: Repository,
  stashSha: string
) {
  const entryToDelete = await getStashEntryMatchingSha(repository, stashSha)

  if (entryToDelete !== null) {
    const args = ['stash', 'drop', entryToDelete.name]
    await git(args, repository.path, 'dropStashEntry')
  }
}

/**
 * Pops the stash entry identified by matching `stashSha` to its commit hash.
 *
 * To see the commit hash of stash entry, run
 * `git log -g refs/stash --pretty="%nentry: %gd%nsubject: %gs%nhash: %H%n"`
 * in a repo with some stash entries.
 */
export async function popStashEntry(
  repository: Repository,
  stashSha: string
): Promise<void> {
  // ignoring these git errors for now, this will change when we start
  // implementing the stash conflict flow
  const expectedErrors = new Set<DugiteError>([DugiteError.MergeConflicts])
  const successExitCodes = new Set<number>([0, 1])
  const stashToPop = await getStashEntryMatchingSha(repository, stashSha)

  if (stashToPop !== null) {
    const args = ['stash', 'pop', '--quiet', `${stashToPop.name}`]
    const result = await git(args, repository.path, 'popStashEntry', {
      expectedErrors,
      successExitCodes,
    })

    // popping a stashes that create conflicts in the working directory
    // report an exit code of `1` and are not dropped after being applied.
    // so, we check for this case and drop them manually
    if (result.exitCode === 1) {
      if (result.stderr.length > 0) {
        // rethrow, because anything in stderr should prevent the stash from being popped
        throw new GitError(result, args)
      }

      log.info(
        `[popStashEntry] a stash was popped successfully but exit code ${result.exitCode} reported.`
      )
      // bye bye
      await dropDesktopStashEntry(repository, stashSha)
    }
  }
}

function extractBranchFromMessage(message: string): string | null {
  const match = desktopStashEntryMessageRe.exec(message)
  return match === null || match[1].length === 0 ? null : match[1]
}

/** Get the files that were changed in the given stash commit */
export async function getStashedFiles(
  repository: Repository,
  stashSha: string
): Promise<ReadonlyArray<CommittedFileChange>> {
  const args = [
    'stash',
    'show',
    stashSha,
    '--raw',
    '--numstat',
    '-z',
    '--format=format:',
    '--no-show-signature',
    '--',
  ]

  const { stdout } = await git(args, repository.path, 'getStashedFiles')

  return parseRawLogWithNumstat(stdout, stashSha, `${stashSha}^`).files
}

function getBaseFileName(filePath: string): string {
  const parts = filePath.split('/')
  return parts[parts.length - 1] || filePath
}

function formatSelectedFilesStashMessage(
  files: ReadonlyArray<WorkingDirectoryFileChange>
): string {
  if (files.length === 1) {
    return `1 file: ${files[0].path}`
  }

  const firstTwo = files
    .slice(0, 2)
    .map(f => getBaseFileName(f.path))
    .join(', ')

  if (files.length === 2) {
    return `2 files: ${firstTwo}`
  }

  return `${files.length} files: ${firstTwo} (+${files.length - 2} more)`
}

/**
 * Pushes all current working directory changes or a selected subset of files
 * (including untracked files) onto the standard Git stash stack without
 * overwriting previous stash entries.
 */
export async function pushGitStash(
  repository: Repository,
  files?: ReadonlyArray<WorkingDirectoryFileChange>
): Promise<boolean> {
  let args: string[]

  if (files !== undefined && files.length > 0) {
    const pathSet = new Set<string>()
    for (const file of files) {
      pathSet.add(file.path)
      if (
        file.status.kind === AppFileStatusKind.Renamed ||
        file.status.kind === AppFileStatusKind.Copied
      ) {
        pathSet.add(file.status.oldPath)
      }
    }

    const message = formatSelectedFilesStashMessage(files)
    args = ['stash', 'push', '-u', '-m', message, '--', ...Array.from(pathSet)]
  } else {
    args = ['stash', 'push', '-u']
  }

  const result = await git(args, repository.path, 'pushGitStash', {
    successExitCodes: new Set<number>([0, 1]),
  })

  if (result.exitCode === 1 && /^error: /m.test(result.stderr)) {
    throw new GitError(result, args)
  }

  if (result.stdout.includes('No local changes to save')) {
    return false
  }

  return true
}

/**
 * Pops a specific stash entry matched by `stashSha` (or the latest `stash@{0}`
 * when `stashSha` is omitted), detecting both pre-merge overwrite errors and
 * content merge conflicts.
 */
export async function popGitStashBySha(
  repository: Repository,
  stashSha?: string
): Promise<IPopGitStashResult> {
  const { allEntries } = await getStashes(repository)
  if (allEntries.length === 0) {
    return { hasConflicts: false, stashName: 'stash@{0}' }
  }

  const target =
    stashSha !== undefined
      ? allEntries.find(e => e.stashSha === stashSha) ?? null
      : allEntries[0]

  if (target === null) {
    return { hasConflicts: false, stashName: 'stash@{0}' }
  }

  const args = ['stash', 'pop', target.name]
  const result = await git(args, repository.path, 'popGitStashBySha', {
    expectedErrors: new Set<DugiteError>([DugiteError.MergeConflicts]),
    successExitCodes: new Set<number>([0, 1]),
  })

  if (result.exitCode === 1) {
    const combinedOutput = `${result.stderr}\n${result.stdout}`.trim()
    const hasMergeConflict =
      /^CONFLICT \(/m.test(result.stdout) ||
      result.stdout.includes('Merge conflict in')

    if (!hasMergeConflict) {
      const errorResult =
        result.stderr.trim().length > 0
          ? result
          : { ...result, stderr: combinedOutput }
      throw new GitError(errorResult, args)
    }

    return {
      hasConflicts: true,
      stashName: target.shortName,
    }
  }

  return {
    hasConflicts: false,
    stashName: target.shortName,
  }
}

/**
 * Pops the latest entry (`stash@{0}`) from the standard Git stash stack.
 */
export async function popLatestGitStash(
  repository: Repository
): Promise<IPopGitStashResult> {
  return popGitStashBySha(repository)
}

/**
 * Drops a specific stash entry matched by `stashSha` from `refs/stash`.
 */
export async function dropGitStashBySha(
  repository: Repository,
  stashSha: string
): Promise<void> {
  const { allEntries } = await getStashes(repository)
  const target = allEntries.find(e => e.stashSha === stashSha)
  if (target === undefined) {
    return
  }

  await git(['stash', 'drop', target.name], repository.path, 'dropGitStashBySha')
}
