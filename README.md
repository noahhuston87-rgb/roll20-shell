# Roll20 Shell (Tauri / Rust)

A lightweight desktop window for Roll20.

## Prerequisites
- Rust: https://rustup.rs
- Node.js 18+
- OS deps: https://v2.tauri.app/start/prerequisites/
  - Windows: WebView2 (preinstalled on Win 10/11) + MSVC Build Tools
  - macOS: Xcode Command Line Tools
  - Linux: libwebkit2gtk-4.1-dev, build-essential, libssl-dev, libayatana-appindicator3-dev, librsvg2-dev

## Run
    npm install
    npm run icon path/to/any-square-image.png   # generates src-tauri/icons/*
    npm run dev

## Build an installer
    npm run build      # output in src-tauri/target/release/bundle/

## Download
Grab the installer for your OS from the **Releases** page of this repo.

- Windows may show "Windows protected your PC" (the app isn't code-signed): click **More info → Run anyway**.
- macOS may say the app "is damaged": after dragging it to Applications, run
  `xattr -cr /Applications/Roll20.app` once in Terminal.

## Auto-updates
Once installed, the app checks for a new release every time it opens and asks
**Update now / Later**. You never need to reinstall by hand.

## Making a new release
Bump `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`), push to `main`,
then run **Actions → Build installers → Run workflow** (or push a tag like `v0.2.0`).

GitHub Actions builds Windows, macOS and Linux installers and attaches them to a release.
