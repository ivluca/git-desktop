// Dev-only: GHD_SELFTEST=<repo path> drives the real app through the
// dispatcher and prints what happened, so headless runs can be verified.
import { getInit } from './tauri-bridge'

const sleep = (ms: number) => new Promise(r => setTimeout(r, ms))

export async function run(report: (k: string, m: unknown) => void) {
  const say = (m: string) => report('selftest', m)
  try {
    const path = getInit().env.GHD_SELFTEST
    let ghd: any
    for (let i = 0; i < 100 && !(ghd = (window as any).__ghd); i++) await sleep(100)
    if (!ghd) return say('FAIL: app globals never appeared')
    say(`app mounted; root text: ${document.body.innerText.slice(0, 200).replace(/\n+/g, ' | ')}`)

    const repos = await ghd.dispatcher.addRepositories([path])
    say(`addRepositories -> ${repos.length} repo(s): ${repos.map((r: any) => r.path)}`)
    if (repos.length === 0) return say('FAIL: repo was not added')

    await ghd.dispatcher.selectRepository(repos[0])
    await sleep(3000)
    const st = ghd.appStore.getState()
    const rs = st.repositoryState?.get?.(repos[0].path) ?? null
    say(`selectedState: ${st.selectedState?.type}`)
    const r = st.selectedState?.state
    if (r) {
      say(`branch: ${r.branchesState?.tip?.branch?.name ?? JSON.stringify(r.branchesState?.tip?.kind)}`)
      say(`changed files: ${r.changesState?.workingDirectory?.files?.length}`)
      say(`history commits loaded: ${r.compareState?.commitSHAs?.length}`)
    } else {
      say(`no repository state (${rs})`)
    }
    say(`body after select: ${document.body.innerText.slice(0, 400).replace(/\n+/g, ' | ')}`)
    if (getInit().env.GHD_SELFTEST_PUSH) await pushPullScenario(ghd, repos[0], say)
    if (getInit().env.GHD_SELFTEST_DIALOG) await dialogDiag(say)
    if (getInit().env.GHD_SELFTEST_OAUTH) await oauthDiag(say)
    say('DONE')
  } catch (e: any) {
    say(`FAIL: ${e?.name}: ${e?.message}\n${e?.stack}`)
  }
}

import { promises as fsp } from './fs'

/** commit -> push -> edit -> commit -> push -> fetch -> pull, via the app. */
async function pushPullScenario(ghd: any, repo: any, say: (m: string) => void) {
  const state = () => ghd.appStore.getState().selectedState?.state
  const step = async (name: string, f: () => Promise<unknown>) => {
    try {
      await f()
      say(`OK   ${name}`)
    } catch (e: any) {
      say(`FAIL ${name}: ${e?.name}: ${e?.message}`)
      throw e
    }
  }
  const dispatcher = ghd.dispatcher
  const tip = () => state()?.branchesState?.tip?.branch

  await step('refresh', () => dispatcher.refreshRepository(repo))
  await sleep(1500)
  await step('commit #1 (all changes)', async () => {
    const ok = await dispatcher.commitIncludedChanges(repo, {
      summary: 'Initial commit: GitHub Desktop Lite (Tauri port)',
      description: null,
    })
    if (!ok) throw new Error('commitIncludedChanges returned false')
  })
  await sleep(1500)
  say(`  tip: ${tip()?.name}, ahead/behind: ${JSON.stringify(state()?.aheadBehind)}, remote: ${state()?.remote?.name}`)
  await step('push #1 (publish main)', () => dispatcher.push(repo))
  await sleep(2000)
  say(`  after push: upstream=${tip()?.upstream}, ahead/behind: ${JSON.stringify(state()?.aheadBehind)}`)

  await step('edit file', () =>
    fsp.writeFile(`${repo.path}/SELFTEST.md`, `# self test\n${new Date().toISOString()}\n`)
  )
  await dispatcher.refreshRepository(repo)
  await sleep(2000)
  say(`  changed files: ${state()?.changesState?.workingDirectory?.files?.length}`)
  await step('commit #2', async () => {
    const ok = await dispatcher.commitIncludedChanges(repo, {
      summary: 'Add SELFTEST.md (commit made through the app)',
      description: null,
    })
    if (!ok) throw new Error('commitIncludedChanges returned false')
  })
  await sleep(1500)
  await step('push #2', () => dispatcher.push(repo))
  await sleep(2000)
  await step('fetch', () => dispatcher.fetch(repo, 1))
  await sleep(1500)
  await step('pull', () => dispatcher.pull(repo))
  await sleep(2000)
  say(`  final: ahead/behind ${JSON.stringify(state()?.aheadBehind)}, commits: ${state()?.compareState?.commitSHAs?.length}`)
}

import { emitLocal } from './electron'

async function dialogDiag(say: (m: string) => void) {
  emitLocal('menu-event', 'show-preferences')
  await sleep(600)
  for (const sel of ['dialog', 'dialog > form', 'dialog > form > fieldset', 'dialog .dialog-header', 'dialog .dialog-content', '.preferences-container', '.preferences-container .tab-bar', '.preferences-container .tab-container']) {
    const el = document.querySelector(sel) as HTMLElement | null
    if (!el) { say(`DIAG ${sel}: MISSING`); continue }
    const r = el.getBoundingClientRect()
    const cs = getComputedStyle(el)
    say(`DIAG ${sel}: rect=(${Math.round(r.x)},${Math.round(r.y)},${Math.round(r.width)}x${Math.round(r.height)}) bg=${cs.backgroundColor} display=${cs.display} flex=${cs.flexGrow}/${cs.flexShrink}/${cs.flexBasis} h=${cs.height} maxH=${cs.maxHeight} ov=${cs.overflow}`)
  }
}

async function oauthDiag(say: (m: string) => void) {
  try {
    const api = await import('../src/lib/api')
    const res = await fetch('https://github.com/login/oauth/access_token', {
      method: 'POST',
      headers: {
        Accept: 'application/vnd.github.v3+json, application/json',
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({ client_id: '3a723b10ac5575cc5bb9', client_secret: 'bad', code: 'test' }),
    })
    const txt = await res.text()
    say(`OAUTH raw fetch status=${res.status} body=${txt.slice(0, 160)}`)
    const tok = await api.requestOAuthToken('https://api.github.com', 'invalid_test_code')
    say(`OAUTH requestOAuthToken returned: ${tok}`)
  } catch (e: any) {
    say(`OAUTH FAIL: ${String(e)} ${JSON.stringify(e)}`)
  }
}
