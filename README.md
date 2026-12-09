# GitHub Desktop (Tauri 2 Linux Port)

A lightweight Linux port of [shiftkey/desktop](https://github.com/shiftkey/desktop) powered by **Tauri 2 (Rust + WebKitGTK 4.1)**, reusing the familiar TypeScript/React/SCSS UI from `app/` without Electron overhead.

## Highlights

- **Tauri 2 + WebKitGTK 4.1** instead of Electron (~300 MB PSS across 3 processes).
- **System Git**: Uses `/usr/bin/git` directly (optional `git-lfs`) instead of bundling `dugite`.
- **Native Linux integration**:
  - Credential storage via `libsecret` (`keyring`).
  - HTTPS/OAuth requests via Rust `reqwest` (`native-tls`).
  - OAuth browser callback handling (`x-github-client://`, `x-github-desktop-auth://`, `x-github-desktop-dev-auth://`) via `tauri-plugin-single-instance` and `.desktop` MIME handlers.
  - Desktop notifications via `notify-send`.
- **UI & Typography polish**:
  - Built-in **Markdown Preview** (`Diff | Preview` toggle) for `.md` / `.markdown` files in both **Changes** and **History** views, with GFM tables, task lists, code wrapping, and sanitized link handling.
  - Customizable **Diff & Preview** font family and font size in **File → Options → Diff & Preview**, and diff display/whitespace options in **File → Options → Appearance**.
  - `JetBrains Mono` default for diff/code views and custom WebKitGTK styling for inputs, selects, checkboxes, dialogs, and floating toolbar dropdown menus.
- **Trimmed bloat**: Removed telemetry (`StatsStore`, Usage setting, and 4-hour stats/updater background timers), unused Electron/Windows assets (`logos/`, Windows OpenSSH check), CI/Check Runs polling, Tutorial/Onboarding, Release Notes/Thank You popups, Emoji picker, and Co-authoring UI.

## Prerequisites (Ubuntu / Debian)

- **Git** (`git`, optionally `git-lfs`)
- **Node.js** and **Rust** (`rustup` / `cargo`)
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

## Build & Package

1. Install JavaScript dependencies:

```sh
node vendor/yarn-1.21.1.js install --frozen-lockfile --ignore-scripts --ignore-engines
```

2. Compile the Tauri frontend bundle:

```sh
node vendor/yarn-1.21.1.js compile:tauri
```

3. Run or build the `.deb` package:

```sh
# Build .deb package
./node_modules/.bin/tauri build --bundles deb
```

The generated `.deb` will be at:

```text
src-tauri/target/release/bundle/deb/GitHub Desktop_<version>_amd64.deb
```

Install and run with:

```sh
sudo apt install --reinstall "./src-tauri/target/release/bundle/deb/GitHub Desktop_<version>_amd64.deb"
github-desktop
```

*(If upgrading from the older `github-desktop` Electron package or `git-hub-desktop-lite`, remove the old package first with `sudo apt remove github-desktop` / `sudo dpkg -r git-hub-desktop-lite`.)*

## Project Structure

- `app/` — Upstream React/TypeScript UI, SCSS styles (`app/styles/_webkit-inputs.scss`), Tauri browser shims (`app/shims/`), and Webpack config (`app/webpack.tauri.ts`).
- `src-tauri/` — Tauri 2 Rust backend (`git.rs`, `ipc.rs`, `keychain.rs`, `init.rs`, `tauri.conf.json`, `desktop.hbs`).

## License

MIT — based on [desktop/desktop](https://github.com/desktop/desktop) and [shiftkey/desktop](https://github.com/shiftkey/desktop).
