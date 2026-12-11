<div align="center">

# GitHub Desktop (Tauri 2 Linux Port)

A fast, lightweight Linux port of [shiftkey/desktop](https://github.com/shiftkey/desktop) powered by **Tauri 2 (Rust + WebKitGTK 4.1)**, keeping the familiar TypeScript/React/SCSS UI from `app/` without Electron overhead.

![Platform](https://img.shields.io/badge/Platform-Linux%20(Ubuntu%2FDebian)-E95420?logo=ubuntu&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2.0-24C8DB?logo=tauri&logoColor=white)
![Package](https://img.shields.io/badge/Bundle-.deb%20(~5.1%20MiB)-blue)
![License](https://img.shields.io/badge/License-MIT-green)

<br />
<br />

![GitHub Desktop Preview](docs/images/preview.png)

</div>

---

## Highlights

### Lightweight Native Architecture
- **Tauri 2 + WebKitGTK 4.1** instead of Electron (~300 MB PSS across 3 processes).
- **System Git**: Calls `/usr/bin/git` directly (with optional `git-lfs`) instead of bundling `dugite`.
- **Native Linux Integration**:
  - Credential storage via `libsecret` (`keyring`).
  - HTTPS/OAuth requests via Rust `reqwest` (`native-tls`).
  - OAuth browser callback handling (`x-github-client://`, `x-github-desktop-auth://`, `x-github-desktop-dev-auth://`) via `tauri-plugin-single-instance` and `.desktop` MIME handlers.
  - Desktop notifications via `notify-send`.
  - Built-in **Check for Updates** in **Help -> About** querying `ivluca/git-desktop` GitHub Releases.

### Action Toolbar & Multi-Stash Workflow
- **Left-Aligned Action Toolbar**: Dedicated icon-over-label controls for **Fetch**, **Pull** (with incoming commit badge), **Push** (with outgoing badge, branch/repo publish, and right-click force-push), **Stash**, **Pop**, and **Terminal**.
- **Standard Git Stash Stack**: Multi-entry `git stash push -u` (all changes or 1/multiple selected files) and an interactive **Pop** picker to selectively pop or drop any stash entry with 3-way conflict warnings and full CLI Terminal sync.

### Integrated Terminal
- **Built-in Multi-tab PTY Terminal**: Powered by Rust `portable-pty` and lazy-loaded `xterm.js` with truecolor (`xterm-256color`) support, ideal for running AI CLIs and Git commands directly inside the workspace.
- **Quick Toggle & Persistence**: Open or hide from the top bar **Terminal** button or ``Ctrl+` `` / ``Ctrl+Shift+` ``; active sessions stay alive when hiding the panel or switching repositories, and automatically close their tab on `exit`.
- **Configurable in Options**: Auto-detects installed system shells (`/etc/shells` + `$SHELL`, with custom path support) and cursor style/blink in **File -> Options -> Integrations**, with drag-to-resize and maximize controls.

### Markdown & Diff Experience
- **Built-in Markdown Preview**: `Diff | Preview` toggle (or `Ctrl+Shift+V` shortcut) on `.md` / `.markdown` files in both **Changes** and **History** views, supporting GFM tables, task lists, local repository images, automatic code-block wrapping, syntax-highlighted fenced code blocks, and sanitized external/anchor links.
- **File Filter & IDE Tree View**: Filter changed files by name/extension and switch between flat **List** and collapsible **Tree** view with single-child folder folding (`Controller/Component`), tri-state folder checkboxes, colored file-type icons, and Git-status colored filenames in both **Changes** and **History**.
- **Copy File Path**: One-click copy button next to the file path on `DiffHeader`.
- **Custom Typography**: Unified **File -> Options -> Fonts & Diff** tab to customize font family & font size for Diff Code, Markdown Preview, and Terminal with live preview.
- **Clean Diff Header**: Diff display (`Unified` / `Split`) and `Hide whitespace changes` moved into **File -> Options -> Appearance**.
- **Seasonal Effects**: Theme-aware, non-interactive canvas overlay (winter snowfall in December through February) configurable in **File -> Options -> Appearance -> Seasonal** (`Auto`, `On`, `Off`), pausing automatically when hidden or when reduced motion is enabled.
- **WebKitGTK Polish**: Custom styling for inputs, dark-mode selects, checkboxes, scrollable dialogs at any window height, and floating toolbar dropdown menus.

### Trimmed Bloat
- Removed telemetry (`StatsStore`, Usage setting, and 4-hour stats/updater background timers).
- Removed unused Electron/Windows assets (`logos/`, `windows-logo-64x64@2x.png`, `pretext-draft.md`, Windows OpenSSH check).
- Removed CI/Check Runs polling, Tutorial/Onboarding, Release Notes/Thank You popups, Emoji picker, and Co-authoring UI.

---

## Prerequisites (Ubuntu / Debian)

- **Git** (`git`, optionally `git-lfs`)
- **Node.js** & **Rust** (`rustup` / `cargo`)
- System libraries:

```sh
sudo apt install -y \
  libwebkit2gtk-4.1-dev \
  libsoup-3.0-dev \
  libsecret-1-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  libxdo-dev
```

---

## Build, Package & Run

1. **Install JavaScript dependencies**:

```sh
node vendor/yarn-1.21.1.js install --frozen-lockfile --ignore-scripts --ignore-engines
```

2. **Build `.deb` package** (compiles frontend + Rust binary):

```sh
node vendor/yarn-1.21.1.js tauri:build
```

The generated `.deb` will be at:

```text
src-tauri/target/release/bundle/deb/GitHub Desktop_<version>_amd64.deb
```

3. **Install & launch**:

```sh
sudo apt install --reinstall "./src-tauri/target/release/bundle/deb/GitHub Desktop_1.5.0_amd64.deb"
github-desktop
```

> **Development mode** (live frontend without building `.deb`):
> ```sh
> node vendor/yarn-1.21.1.js tauri:dev
> ```

---

## Project Structure

| Directory | Description |
| --- | --- |
| `app/` | Upstream React/TypeScript UI, SCSS styles (`_webkit-inputs.scss`, `_markdown-diff.scss`), Tauri browser shims (`app/shims/`), and Webpack config (`webpack.tauri.ts`). |
| `src-tauri/` | Tauri 2 Rust backend (`git.rs`, `ipc.rs`, `keychain.rs`, `init.rs`, `tauri.conf.json`, `desktop.hbs`). |

---

## License

MIT. Based on [desktop/desktop](https://github.com/desktop/desktop) and [shiftkey/desktop](https://github.com/shiftkey/desktop).
