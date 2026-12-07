<!-- languages:start -->
<div align="center">

<details>
<summary><b>🌐 Language · Idioma · Langue · Sprache · Язык · 语言 · 言語 · 언어 · भाषा · لغة</b></summary>
<br>

<table>
  <tr>
    <td align="center"><b>English</b></td>
    <td align="center"><a href="docs/i18n/README.ar.md">العربية</a></td>
    <td align="center"><a href="docs/i18n/README.bn.md">বাংলা</a></td>
    <td align="center"><a href="docs/i18n/README.zh-Hans.md">简体中文</a></td>
    <td align="center"><a href="docs/i18n/README.fil.md">Filipino</a></td>
  </tr>
  <tr>
    <td align="center"><a href="docs/i18n/README.fr.md">Français</a></td>
    <td align="center"><a href="docs/i18n/README.de.md">Deutsch</a></td>
    <td align="center"><a href="docs/i18n/README.hi.md">हिन्दी</a></td>
    <td align="center"><a href="docs/i18n/README.id.md">Bahasa Indonesia</a></td>
    <td align="center"><a href="docs/i18n/README.it.md">Italiano</a></td>
  </tr>
  <tr>
    <td align="center"><a href="docs/i18n/README.ja.md">日本語</a></td>
    <td align="center"><a href="docs/i18n/README.ko.md">한국어</a></td>
    <td align="center"><a href="docs/i18n/README.fa.md">فارسی</a></td>
    <td align="center"><a href="docs/i18n/README.pt-BR.md">Português (Brasil)</a></td>
    <td align="center"><a href="docs/i18n/README.ru.md">Русский</a></td>
  </tr>
  <tr>
    <td align="center"><a href="docs/i18n/README.es.md">Español</a></td>
    <td align="center"><a href="docs/i18n/README.te.md">తెలుగు</a></td>
    <td align="center"><a href="docs/i18n/README.th.md">ไทย</a></td>
    <td align="center"><a href="docs/i18n/README.tr.md">Türkçe</a></td>
    <td align="center"><a href="docs/i18n/README.vi.md">Tiếng Việt</a></td>
  </tr>
</table>

</details>

</div>
<!-- languages:end -->

# TubeCutter

**Stop downloading whole videos. Grab only the moment you want.**

TubeCutter is the fastest way to save exactly the part of a YouTube video you need. Paste a link, preview it, drag to mark your In and Out points, and TubeCutter cuts just that section into a clean file. Queue as many clips as you like, pause or cancel anytime, and keep the ones you love. Made for Windows and Mac.

<p align="center">
  <img src="docs/images/tubecutter-main.webp" alt="TubeCutter main window: paste a YouTube link, preview the video, choose a section, and add it to the download queue" width="420">
</p>

[**0.2.0**](https://github.com/MolecularDust/TubeCutter/releases/tag/v0.2.0) — TubeCutter has migrated from Tauri to Electron for more stable cross-platform experience.

## Download

- **Windows:** [Download the latest release](https://github.com/MolecularDust/TubeCutter/releases/tag/v0.1.1). Choose a regular install or a portable copy.
- **macOS:** [Download the latest release](https://github.com/MolecularDust/TubeCutter/releases/latest).

## Set up YouTube access

1. Install TubeCutter and open **Account & Settings**.
2. In the **Authentication** menu, choose **App’s YouTube session**.
3. Click **Sign in to Google** and complete the sign-in.

You're ready to use TubeCutter.

To use a browser you already have signed in to instead, choose Chrome, Firefox, or Opera under **Authentication**. On Windows, close that browser before you start. Only use your own account. Do not import or share anyone else's cookies.

You can also keep **Anonymous**, but Google's anti-bot checks are stricter for anonymous access.

## Use

1. Choose a destination folder with the native picker.
2. Paste a YouTube watch, youtu.be or Shorts link and Analyze.
3. Use the full-width YouTube player. Its native controls handle playback and volume.
4. The timeline enables automatically after analysis. Leave In/Out unchanged to download the entire video; changing either point selects a cut. Reset restores the full video. Drag In/Out, edit HH:MM:SS(.mmm), or use Set In/Set Out. I/O work outside fields; Space toggles playback. Drag the red triangle above the track to scrub the playhead independently of In/Out. Arrow keys move a focused marker or playhead by 0.1s, Shift+Arrow by 1s; Home/End move the playhead to the video boundaries.
5. Padding defaults to 00 seconds and extends each end, stopping at the video boundaries. Length shows the resulting padded duration. In, Out, Padding, and Length have one-second up/down buttons; Length buttons adjust Out. Preview selection plays the padded range and becomes Stop during playback. Choose Fast Cut or Precise Cut.
6. Download settings starts expanded; click its heading to collapse or reopen it. Select a container, actual source resolution, codec, audio, subtitles and mode; add to the queue.
7. Pause/resume or cancel active downloads. Retry failures and reveal completed files in Finder. Clear Finished removes completed, canceled, and failed rows while preserving active jobs and saved files.

Account & Settings defaults to anonymous. **Sign in to Google** / **Connect YouTube** open Google's own pages in an app window whose login persists in the app's webview storage; choosing _App's YouTube session_ then gives yt-dlp a private, per-job cookie snapshot (mode 0600, deleted afterward and swept at startup) with no browser or Keychain access.

Selecting a browser explicitly authorizes subsequent access to that browser's cookies and may trigger OS permissions. Do not import or share anyone else's cookies. Only paths/preferences are stored in the app config directory. Authentication is optional.

## Language

The app's interface is available in English and 19 other languages: Arabic, Bengali, Chinese (Simplified), Filipino, French, German, Hindi, Indonesian, Italian, Japanese, Korean, Persian, Portuguese (Brazil), Russian, Spanish, Telugu, Thai, Turkish and Vietnamese. It follows your system's language by default. To choose another, open **Account & Settings → Language**; the choice applies at once and is remembered. Arabic and Persian lay out right to left. The macOS installer's pages follow your Mac's language too.

## Development

### Electron desktop

TubeCutter now uses Electron with the existing Rust download engine. The macOS 0.2.0 installer uses Electron; the Windows downloads remain on 0.1.1. See [Electron build and session notes](docs/ELECTRON.md) for the architecture, checks, and platform limits.

Use native Node 24, Rust, and Xcode Command Line Tools on macOS, or MSVC Build Tools on Windows. Project-local Rust under `.tools` is used when present.

```sh
npm ci
node node_modules/electron/install.js
node scripts/install-tools.mjs
npm run prepare:sidecars
npm run desktop
```

The macOS tool installer currently supports Apple Silicon. On Windows, replace the two tool preparation commands with `npm run install:tools:windows`. Each architecture needs its own native tools and worker.

```sh
npm run build:electron
npm run package:electron -- --dir
npm run package:installer
```

The `.app` is written to `dist-electron/mac-arm64/TubeCutter.app`; `package:installer` creates the illustrated macOS installer in `src-tauri/target/release/bundle/installer`. Windows packaging commands now build Electron NSIS in `dist-electron`. macOS builds are ad hoc signed, without notarization. Windows Electron and macOS Intel acceptance testing remain outstanding.

The Electron profile is separate from Tauri: choose the destination again and repeat Google sign-in, Connect YouTube, and App's YouTube session selection. Existing Tauri settings and sessions remain in their original location.

`npm run dev` opens the frontend preview. `npm run desktop:tauri` and packaging commands ending in `:tauri` retain the old shell and installer workflows. The 0.1.1 artifacts retain the previous Tauri release.

### Speed

yt-dlp ships unpacked (starts in ~0.2 s instead of re-extracting itself each run), Analyze's metadata is reused by the matching download for up to 20 minutes (with a fresh-extraction retry if it fails), and yt-dlp uses a private cache folder. Set `TUBECUTTER_NO_CACHE=1` to compare without the cache.

### Translations

The English in the code is the text to translate: `t("…")` in `src/main.tsx` looks it up in `src/locales/<code>.json` (`{0}`, `{1}` are filled in). After adding or changing a text, run `npm run i18n:check`: it lists every text without a translation, translations nobody uses any more, and translations whose placeholders don't match. Messages from the Rust side (yt-dlp output and similar) stay in English. The README is translated too: `docs/i18n/README.<code>.md` holds each language (the build notes below stay English-only). `npm run readme:languages` keeps the language chooser at the top of every README in sync, and `npm run readme:check` verifies the translations (same code text, links and structure as this file).

### Checks

```sh
npm run build
npm run lint
npm test
npm run i18n:check
CARGO_HOME="$PWD/.tools/cargo" RUSTUP_HOME="$PWD/.tools/rustup" .tools/cargo/bin/cargo test --manifest-path src-tauri/Cargo.toml
CARGO_HOME="$PWD/.tools/cargo" RUSTUP_HOME="$PWD/.tools/rustup" .tools/cargo/bin/cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
```

Read [architecture and dependency notes](docs/DEPENDENCIES.md) and [verification status](docs/TEST_RESULTS.md) before relying on a feature. Downloads only support content you own or have permission to download.

See [test results](docs/TEST_RESULTS.md) for what has actually been verified.

<!--
## Support TubeCutter

If TubeCutter makes your life easier, consider buying me a coffee. It's just a few dollars for you, but it means a lot to me and it helps to keep the app free.

Behind every vibe-coded app there's a real human. Even in the AI era, development and testing take time and effort. AI makes the development cycle much faster, but it still can't pay my bills. Thank you.
-->
