# Working across Mac and Windows

The source repository is https://github.com/MolecularDust/TubeCutter. Sign into GitHub as an account with access before cloning. GitHub Desktop is a convenient option on both computers.

## First checkout

```sh
git clone https://github.com/MolecularDust/TubeCutter.git
cd TubeCutter
npm ci
```

Install Git and Node.js 22.12 or newer first. To preview the interface on either computer:

```sh
npm run dev
```

This preview does not provide native downloads or folder access. For the native Mac app, follow the Run and Release build sections in the README. A fresh Mac checkout can obtain the recorded media-tool versions with `node scripts/install-tools.mjs`; this installer currently supports Apple Silicon Macs only. Rust and Xcode Command Line Tools must also be installed.

## Moving work between computers

Before starting work, pull the latest changes. Before switching computers, commit and push your changes. In GitHub Desktop these are Pull origin, Commit to main, and Push origin.

```sh
git pull --ff-only
npm ci
# Make your changes, then:
git add <files-you-changed>
git commit -m "Describe your change"
git push
```

Commit or stash local edits before pulling. If Git reports that branches have diverged, resolve the differences before continuing; avoid force pushing. Dependencies, media tools, build outputs, app preferences, and downloaded videos are local to each computer and are not synchronized by Git. Install dependencies separately with `npm ci`; never copy node_modules between operating systems. The repository includes source, icons, lockfiles, documentation, and project history. App installers should be distributed separately from source.

## Windows build (x64 and ARM64)

Install native Node.js 24, Rust with the native MSVC toolchain, and Microsoft C++ Build Tools with Desktop development with C++. The Electron app does not need WebView2. Use ARM64 Node and Rust on Windows ARM64; an x64 Node process would select x64 media tools.

```powershell
npm ci
npm run install:tools:windows
npm run desktop
```

`install:tools:windows` downloads the pinned yt-dlp, Deno, FFmpeg, and FFprobe builds listed in `docs/tool-downloads-windows.json` (x64) or `docs/tool-downloads-windows-arm64.json` (ARM64), verifies each against its SHA256, and stages them in `.tools/bin` and `src-tauri/binaries`. Its results are recorded in `docs/tool-manifest-windows.json` or `docs/tool-manifest-windows-arm64.json`.

`npm run package:windows` and `npm run package:windows-installer` produce the native Electron NSIS setup executable (`dist-electron/TubeCutter_<version>_Windows_<arch>_Setup.exe`). They provide a normal installation; the legacy portable-mode selector remains in the `:tauri` commands. Installers are not code-signed. Windows SmartScreen may warn on first run until signing is decided.

## Automated Windows builds

The [Windows installers workflow](https://github.com/MolecularDust/TubeCutter/actions/workflows/windows.yml) builds x64 on `windows-2025` and ARM64 on `windows-11-arm`. It runs for pull requests to main, pushes to main, version tags, and manually through **Actions → Windows installers → Run workflow**.

Each job prepares checksum-verified media tools, tests the frontend and native Rust worker (including Windows process control), builds the installer, and checks the architecture of the packaged app, worker, media tools, and Visual C++ runtime DLLs. It exercises bundled H.264/AAC encoding and probing, worker IPC, app startup, the synthetic account flow, and settings persistence using disposable profiles. It does not sign in to a real account or depend on live YouTube availability.

Successful jobs retain their setup executable, SHA256 checksum, and build manifest as separate **TubeCutter-Windows-x64** and **TubeCutter-Windows-arm64** artifacts for 30 days. Download them from the workflow run's **Artifacts** section. Normal builds do not publish GitHub Release assets. To publish Windows downloads, manually run the workflow on **main** and set **release_tag** to an existing release such as `v0.2.0`. After both native jobs pass, a separate publishing job verifies the version, source commit, and checksums, then uploads only the Windows installers. Checksums and build manifests stay in Actions artifacts. The release tag must match the app version. Existing Windows assets with those exact names are replaced; the macOS installer and release note are preserved. Test installation, real account sign-in, preview, downloads, and trimming on Windows before publishing a Windows release.

Use the [Windows testing handoff](WINDOWS_HANDOFF.md) as a ready-to-paste message for the chat on the Windows test machine.

Windows pause, resume, and cancel act on the whole process tree, because the yt-dlp executable starts a child process. Process control has a unit test on Windows. The complete download, cut, and cancel flow in the installed app still needs manual testing, including preview, clipboard, folder selection, cancellation cleanup, and queue clearing.

## Windows version: remaining work

- Safari cookies are macOS-only; the Account & Settings browser list should not offer Safari on Windows.
- Windows signing, the Windows release checklist, and licensing notes for the Windows media-tool builds are not yet done.

The macOS build remains the release target with the complete signing and license record.

## Electron 0.2.0

The macOS 0.2.0 installer uses Electron. Build it with `npm run package:installer`; its app and installer are staged separately from active preview builds. Electron source supports native Windows packaging, but Windows acceptance testing is pending. Windows x64 and ARM64 0.2.0 installers are published in the 0.2.0 release; the earlier 0.1.1 setups remain in their own release. Legacy packaging commands end in `:tauri`.
