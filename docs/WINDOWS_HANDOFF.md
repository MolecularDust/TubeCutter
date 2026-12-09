# Windows testing handoff

Paste the following into the chat on the Windows machine:

---

Continue testing TubeCutter's migration from Tauri to Electron on this Windows machine.

Repository: https://github.com/MolecularDust/TubeCutter. Version 0.2.0 introduced Electron; the Windows 0.1.1 release downloads still use Tauri. The new Electron Windows x64 and ARM64 installers are available on the [0.2.0 release](https://github.com/MolecularDust/TubeCutter/releases/tag/v0.2.0), with only the three platform installers and GitHub source archives listed. Select the architecture matching this machine. For newer development builds, use **Actions → Windows installers → a successful run → Artifacts**. Both architectures passed initial validation in [run 47924210748](https://github.com/MolecularDust/TubeCutter/actions/runs/47924210748). The matching Actions artifacts contain checksums and per-architecture build manifests identifying the exact source commit. The published Windows installers came from [run 48126863346](https://github.com/MolecularDust/TubeCutter/actions/runs/48126863346). Record the run URL and commit being tested. Do not use the older 0.1.1 release installer for these checks.

First verify the installer checksum with `Get-FileHash <installer.exe> -Algorithm SHA256`, comparing it with the checksum file from the matching Actions artifact. Test the actual installer, normal installation to the per-user Programs folder, app launch, and relaunch. For builds that include the portable choice, select **Portable**, pick a destination, and launch the extracted executable twice. Confirm that settings persist under `Data/Electron` and that portable extraction creates no Start menu shortcut or Apps & features entry. The build is unsigned, so a SmartScreen warning is expected. Record the Windows version, machine architecture, and installed app version.

Test these behaviors in the installed app:

1. **Analyze and preview:** Analyze a public video, confirm its formats and duration, and test playback and timeline seeking. Also check the previously reported URL: https://www.youtube.com/watch?v=28ZjrtD_iL0&t=11864s. Its embedded preview previously returned YouTube error 150; record any error code and compare **Open video in app**. Successful analysis alone does not establish that embedded playback works.
2. **App sign-in:** In Account & Settings, select the app's YouTube session, use **Sign in to Google**, then **Connect YouTube**, and complete channel selection. These should open an app window, share the preview session, and survive relaunch. Analyze again afterward. The user must enter their own credentials. Separately test an installed browser's cookie option if available; app authentication must not send its sign-in flow to Opera or another default browser.
3. **Playhead:** **Play after seeking** defaults to checked. With it checked, clicking, dragging, and keyboard-moving the playhead should start playback at that position. With it unchecked, seeking should pause. Check behavior after using **Preview selection**, and confirm the preference survives relaunch.
4. **Speed setting:** **Speed averaging (seconds)** defaults to **3**. Change it, restart the app, and confirm persistence. Check that changing it during a download applies to the next progress update.
5. **Downloads and trimming:** Download a short whole video and a precise five-second clip. Test video and audio-only output, destination selection, clipboard paste, and **Show in folder**. Open the saved files and verify sound, picture, and clip boundaries. Include a destination containing spaces and non-ASCII characters.
6. **Queue and process control:** Test pause, resume, cancel, multiple queued jobs, and clearing completed jobs. On cancellation, confirm media child processes stop and temporary files are cleaned. Test closing and reopening the app. Check that updates/uninstall behave sensibly and leave other applications untouched.

If a failure needs a code fix, inspect `docs/ELECTRON.md` and `docs/CROSS_PLATFORM.md`, reproduce it, and make a focused fix on a `codex/` branch. Preserve any local work. For a native source build, install Node.js 24 and Rust/MSVC C++ Build Tools for this machine's architecture, then run:

```powershell
npm ci
npm run install:tools:windows
npm run desktop
# Build the setup executable:
npm run package:windows -- --publish never
```

Use native ARM64 Node and Rust on ARM64 Windows. Build outputs are under `dist-electron`; commands ending in `:tauri` build the old shell. Electron uses a separate `com.mike.tubecutter.electron` profile in the Windows app-data folder, so old Tauri preferences and sign-in state are not imported.

Report which checks passed, failed, or were not tested, along with exact reproduction steps and any fixes. Do not include passwords, cookies, or signed media URLs in reports. GitHub Actions checks package/runtime behavior with synthetic account pages; real Google sign-in, YouTube playback, and installed-app usability are the purpose of this hands-on pass.
