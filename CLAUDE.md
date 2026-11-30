# Project rules

This repo is the owner's **base template for desktop apps** (Rust + Tauri v2).
Any new app made from it must keep these defaults:

## Always include auto-updates
- `tauri-plugin-updater`, `tauri-plugin-dialog`, `tauri-plugin-process` in `src-tauri/Cargo.toml`.
- `src-tauri/src/updater.rs` checks GitHub Releases on launch and asks
  "Update now / Later" before installing and restarting. Call
  `updater::spawn_check(app.handle().clone())` in `setup`.
- `tauri.conf.json`: `bundle.createUpdaterArtifacts: true` and `plugins.updater`
  with the public key and endpoint
  `https://github.com/<owner>/<repo>/releases/latest/download/latest.json`
  (update owner/repo for each new app).
- The release workflow passes `TAURI_SIGNING_PRIVATE_KEY` and
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets and `includeUpdaterJson: true`.
  Each new repo needs those two secrets set. The same key pair can be reused
  across apps; never commit the private key (`.keys/` is git-ignored).

## Always ship a ready-to-run Windows build
- NSIS `-setup.exe` (no admin, `installMode: currentUser`), WebView2 embedded
  bootstrapper, plus a `*-Portable.exe` attached to each release.

## Releasing
Bump the version in `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and
`package.json`, push to `main`, then run the **Build installers** workflow
(or push a `vX.Y.Z` tag). Installed copies offer the update on next launch.
