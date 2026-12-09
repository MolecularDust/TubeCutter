# Electron migration

TubeCutter now launches with Electron (45.6.1), using the existing React interface and a headless Rust media worker. This follows the working YouGlish Downloader migration, including the `accounts.youtube.com` redirect allowance and account-window failure page. Tauri remains an optional fallback.

## Build and run

Use native Node and Rust for the machine's architecture. On macOS Apple Silicon:

```sh
npm ci
node node_modules/electron/install.js
node scripts/install-tools.mjs
npm run prepare:sidecars
npm run desktop
```

`npm run desktop` builds the debug worker and frontend, stages checksum-verified media tools, then opens Electron. `npm run build:electron` builds the release worker and stages the frontend and tools. Media executables are resolved inside the bundle without a machine-specific PATH dependency. The official yt-dlp 2026.12.06 archive includes EJS; Deno 2.9.7 is explicitly selected for YouTube JavaScript challenges. macOS requests use yt-dlp's legacy HTTP transport, as in YouGlish Downloader.

```sh
npm run test:electron
npm test
npm run lint
npm run build
npm run build:electron
node scripts/smoke-worker.mjs
node scripts/smoke-worker.mjs --network
npm run package:electron -- --dir
node scripts/smoke-electron.mjs 'dist-electron/mac-arm64/TubeCutter.app/Contents/MacOS/TubeCutter'
```

The network check downloads a five-second section of Blender's Big Buck Bunny into a disposable directory and deletes it afterward. The existing engine verifies streams, height, codec, and duration using bundled FFprobe.

`npm run package:installer` builds the Electron app in `dist-electron/release-<version>` and wraps it in the existing illustrated PKG/DMG installer. The disk image is written to `src-tauri/target/release/bundle/installer`. `npm run package:windows` and `package:windows-installer` use Electron NSIS. macOS Intel tools require native preparation and acceptance testing. Windows x64 and ARM64 pass native CI packaging and runtime checks; installed-app acceptance testing is pending. Electron setup uses the TubeCutter 0.1.1 wizard. **Install normally** installs per user and adds a Start menu shortcut and an Apps & features entry. **Portable** lets you choose the destination and stores settings and session data in `Data/Electron` alongside the executable. Linux packaging is not supported by the media staging script.

For Windows, first run `npm run install:tools:windows`; that prepares its architecture-specific manifest and sidecars. Do not copy macOS tools to Windows. Each build uses the native worker and tools, regardless of electron-builder architecture flags.

Native x64 and ARM64 Windows builds are automated by `.github/workflows/windows.yml`. Each job verifies the packaged binary architecture and bundled media runtime, then runs the worker and Electron smoke checks before uploading its NSIS installer and checksums. See [automated Windows builds](CROSS_PLATFORM.md#automated-windows-builds) for triggers, downloads, and the remaining hands-on acceptance checks. Normal CI builds do not publish release assets. A main-branch manual run can upload verified Windows installers to an existing matching release by setting `release_tag`.

## Session and security

Electron uses `com.mike.tubecutter.electron` under the platform application-data folder, with persistent Chromium data separate from Tauri and YouGlish. Settings and signed-in sessions are not imported automatically. Choose the destination again, then sign in to Google, click Connect YouTube, and select App's YouTube session under download authentication. Google credentials stay on Google's pages.

The renderer is sandboxed, has context isolation, and receives a narrow preload bridge. Only the exact top-level app frame can invoke allowlisted commands. Remote account pages and the loopback player have no preload or Node privileges. The worker communicates over inherited pipes; no RPC port is exposed. Only filtered YouTube cookies are supplied for explicitly selected app authentication. Runtime snapshots use private files and are removed after operations and normal shutdown.

The Electron app and Chromium helpers use their own signing settings and JIT entitlement. Media tools remain JIT-disabled; the existing library-validation exception is applied only to yt-dlp. Local macOS builds are ad hoc signed, without notarization. Public release remains a separate step.

## Authentication and preview follow-up

The external-browser sign-in button intentionally delegates to the OS default browser. Selecting App's YouTube session affects the downloader's cookie source; it does not turn an external-browser button into an embedded sign-in window. To avoid that confusion, the external button and browser-first recommendation are now hidden when app authentication is selected. Use **1. Sign in to Google**, then **2. Connect YouTube**, then Analyze again to reload the preview.

Download authentication and preview authentication are independent: Opera cookies can be used by yt-dlp for Analyze/downloads, while the player uses the app's persistent Chromium session. App sign-in does not import Opera cookies. Account windows and the preview use the same Electron session, subject to Chromium and YouTube policies.

The reported video (`28ZjrtD_iL0`) analyzed anonymously with 45 formats in the exact packaged backend. A fresh anonymous embedded-player check reproduced error 150 without accessing Opera or the existing app profile. That establishes an embedded-playback rejection in that test context, not that Opera caused it or that user sign-in will necessarily fix it. The error now shows its numeric code and offers **Open video in app** for comparison with the first-party watch page. That action validates and normalizes YouTube URLs before opening the existing sandboxed account window.

The anonymous first-party watch-page probe timed out, so a direct-versus-embedded comparison still requires a user check after app sign-in.

The sign-in UI, Google → accounts.youtube.com handoff, shared session, remote-page isolation, and validated watch-page link passed packaged integration tests using synthetic provider pages. Actual Google credentials and the user's signed-in flow were not exercised. Frontend/Electron regression tests, lint, build, translations, and the bundle signature check passed.

The user confirmed the corrected app works on December 7, 2026. All Electron builds use the same persistent profile; quit an older copy before opening another. The release installer refuses to replace a running app.

## Speed averaging

Account & Settings → **Speed averaging (seconds)** controls a rolling average for both clip and whole-video speed displays. The default is three seconds; available choices are 0.5, 1, 2, 3, 5, 10, and 30 seconds. Changes are saved and apply on the next progress update, including active jobs. Existing settings without the field keep their other preferences and receive the three-second default.

Whole-video downloads use yt-dlp byte counters with the app's chosen window. Clip downloads use FFmpeg's output-byte counter, so that rate includes writing/processing rather than measuring network bandwidth alone. Progress-report timing limits measurement resolution. A new audio/video stream resets the counter baseline to prevent a false speed spike.

Verified: 26 native tests in both worker and Tauri configurations, strict worker Clippy, frontend tests/build/lint/translations, packaged worker validation/persistence, and the packaged settings UI (three-second default, save five seconds, reload persistence). Use `TUBECUTTER_ELECTRON_SETTINGS_SMOKE=1` with the smoke runner for the settings check; it requires no YouTube session or playback.

## Playhead playback

The **Play after seeking** checkbox sits above Preview selection. It defaults to enabled and is remembered in the app profile. With it checked, timeline clicks, playhead dragging, and playhead keyboard moves start playback at the new position. With it unchecked, those operations seek and pause, including when leaving selection preview. Preview selection still explicitly plays the chosen interval.

To check the real packaged interaction and saved preference, run `scripts/smoke-electron.mjs` with `TUBECUTTER_ELECTRON_SEEK_SMOKE=1`. It uses a disposable profile and YouTube’s public player-demo video. Add `TUBECUTTER_ELECTRON_MOCK_PLAYER=1` to exercise the UI against a simulated YouTube API when live embeds are unavailable.

## Tauri fallback

`npm run desktop:tauri` and `npm run package:tauri` retain the old shell. Other fallback scripts end in `:tauri`. Rust's default feature is `tauri-shell`; Electron explicitly builds with `--no-default-features --features electron-worker`, excluding Tauri and native WebView dependencies from the worker.

Version 0.2.0 is the first Electron release. The prior Tauri source is retained on `codex/tauri-backup`, and the optional Tauri shell remains in this source tree.

## Verification on December 7, 2026

macOS ARM64: 22 frontend tests, 12 Electron security/account/player tests, 22 Rust tests in each shell feature configuration, lint, production frontend build, translations, strict worker Clippy, and bundle signature verification passed. Disposable-profile packaged startup passed. The real Analyze UI loaded 61 formats for Big Buck Bunny and Chromium played its embedded YouTube preview. The exact packaged worker/tools downloaded a precise H.264/AAC section whose verified duration was 5.000 seconds, then cleaned staging and cleared the queue successfully. The exact video link from the reported error (`28ZjrtD_iL0`) also analyzed successfully with 72 formats. No real account cookies were used.

The user confirmed the app works after completing sign-in. Windows Electron and macOS Intel were not executed here; the published Windows installers remain on 0.1.1. Windows tool preparation regenerates its manifest for the updated source pins.

Release artifact: `src-tauri/target/release/bundle/installer/TubeCutter_0.2.0_macOS_Apple-Silicon_Installer.dmg`. Final signed payload and image hashes are recorded in `docs/release-artifacts.json`.

Playhead follow-up: first-seek pause handling, playback cancellation, and end-of-video behavior pass four player regression tests. The Electron interaction check passes with a simulated YouTube API: disabled/enabled playback, selection preview, keyboard movement, persisted preference, and 760/1080-pixel layouts. Live checks for this follow-up returned YouTube “Video unavailable” for both public clips, so live playback after this change remains unverified. Earlier migration playback/download results above describe the earlier successful checks.

## Windows release installers

The 0.2.0 release includes Windows x64 and ARM64 NSIS installers. Both architectures first passed validation in [main-branch run 47924210748](https://github.com/MolecularDust/TubeCutter/actions/runs/47924210748); the release installers are built and uploaded by a manual workflow run. Per-architecture build manifests in Actions artifacts record their packaged binary hashes and exact commit. Release downloads contain only the three platform installers and GitHub source archives. The original 0.2.0 tag and macOS installer are unchanged. Both Windows jobs passed architecture verification, media encoding/probing, 24 Rust tests, strict Clippy, frontend/Electron tests, packaged worker IPC, app startup, the synthetic account flow, and settings persistence. Hands-on Windows acceptance testing remains pending.

## macOS 0.2.1 release verification

Built from `6efac914ddc3364c4200baad10fa5878f84e312c`. The final DMG was mounted and inspected in Finder: **Install TubeCutter.pkg** shows the pinned classic yellow package icon, while the separate Privacy & Security shortcut remains blue. The extracted payload is Electron 0.2.1 for Apple Silicon, requiring macOS 13.0; its signatures and binary hashes match the tested app. The release includes this Mac installer alongside both Windows 0.2.1 installers, with only installers and GitHub source archives attached. Hashes and the visual-check record are in `release-artifacts.json`.

Validation passed: 26 Rust worker tests, 22 frontend tests, 12 Electron tests, lint, translations, README checks, installer checks, packaged startup/account/settings/worker smoke checks, signatures, media-tool runtime checks, and DMG integrity. The exact packaged worker analyzed the reported video `28ZjrtD_iL0` with 72 formats and downloaded a disposable five-second H.264/AAC test clip with a verified 5.000-second duration.

## Corrected macOS upgrade package

The first 0.2.1 Mac package did not replace a legacy Tauri installation. PackageKit's strict identifier check ignored `com.mike.videodownloader`, installed Electron into `/Applications/TubeCutter.localized/TubeCutter.app`, and the old postinstall script opened `/Applications/TubeCutter.app` — still Tauri 0.1.1 with the old Opera preferences. A 0.2.1 receipt and a correct extracted payload therefore did not establish a successful upgrade.

The corrected package disables strict identifier matching only for the root TubeCutter bundle, keeps relocation disabled and atomic upgrades enabled, rejects an unrecognized existing app or symbolic link, and checks the installed Electron ID, version, and executable before opening it. Four installer tests pass, including inspection of real pkgbuild output and refusal to launch stale versions. The actual Tauri-to-Electron installation was completed and verified at `/Applications/TubeCutter.app`, with matching app/worker/tool hashes and a valid signature. The installed executable passed the synthetic account-routing test, analyzed `28ZjrtD_iL0` with 72 formats, and downloaded a five-second H.264/AAC section of that same video, verified at 5.038 seconds. The anonymous Big Buck Bunny control requested YouTube sign-in verification during this run; it is not counted as a passing download. No user authentication profile was imported or reset.

The corrected DMG replaces the Mac attachment in release 0.2.1; Windows attachments are unchanged. Its yellow package icon was rechecked in Finder. The exact source commit, installer hash, and installed-upgrade result are recorded in `release-artifacts.json`.
