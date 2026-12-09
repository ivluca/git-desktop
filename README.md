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
  - `JetBrains Mono` (`13px`) for diff/code views.
  - Custom WebKitGTK styling for inputs, selects, checkboxes, dialogs, and floating toolbar dropdown menus.
- **Trimmed bloat**: Removed telemetry (`StatsStore` & Usage setting), CI/Check Runs polling, Tutorial/Onboarding, Release Notes/Thank You popups, Emoji picker, and Co-authoring UI.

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

Install with:

```sh
sudo dpkg -i "src-tauri/target/release/bundle/deb/GitHub Desktop_<version>_amd64.deb"
```

*(If upgrading from the older `github-desktop` Electron package or `git-hub-desktop-lite`, remove the old package first with `sudo apt remove github-desktop` / `sudo dpkg -r git-hub-desktop-lite`.)*

## Project Structure

- `app/` — Upstream React/TypeScript UI, SCSS styles (`app/styles/_webkit-inputs.scss`), Tauri browser shims (`app/shims/`), and Webpack config (`app/webpack.tauri.ts`).
- `src-tauri/` — Tauri 2 Rust backend (`git.rs`, `ipc.rs`, `keychain.rs`, `init.rs`, `tauri.conf.json`, `desktop.hbs`).

## License

MIT — based on [desktop/desktop](https://github.com/desktop/desktop) and [shiftkey/desktop](https://github.com/shiftkey/desktop).
