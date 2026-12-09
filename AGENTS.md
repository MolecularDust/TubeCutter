# TubeCutter release requirements

## macOS installer appearance — explicit user requirement

- The `.pkg` shown in the installer disk image **must use the standard classic yellow/gold macOS package-box icon**. The blue package icon is not approved. This requirement applies to every later release, including changes to the shell or packaging tools.
- Use the checked-in `tools/installer/assets/classic-package.png`. Never resolve the package icon from the build machine's `Installer.app` or use the system default: recent macOS versions supply a blue icon. Keep the pinned asset checksum check in `tools/installer/make_installer.sh`.
- The separate **Open Privacy & Security** shortcut stays blue. Do not confuse that shortcut with the yellow installer package.
- Before publishing a macOS installer, mount the final DMG and visually confirm that **Install TubeCutter.pkg** shows the yellow package icon. A successful build or an image checksum alone does not establish that the icon is correct. Follow `tools/installer/README.md`.

## Windows installer behavior

- Every Windows x64 and ARM64 setup executable must use `scripts/installer/TubeCutterSetup.nsi` and preserve the TubeCutter 0.1.1 welcome screen, localized setup-mode page, and setup flow. Keep **Install normally** and **Portable** in the same installer. Normal setup uses the per-user Programs folder. Portable setup asks for a destination.
- A portable copy must run from its destination with the bundled media tools, store its profile beside the executable, and skip Windows installation registration and shortcuts.
- Build Windows releases with `npm run package:windows -- --publish never` on native Windows. Both architecture jobs in `.github/workflows/windows.yml` must pass the installer extraction and portable startup checks before publishing.
