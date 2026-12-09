# TubeCutter release requirements

- Every Windows x64 and ARM64 setup executable must use `scripts/installer/TubeCutterSetup.nsi` and preserve the TubeCutter 0.1.1 welcome screen, localized setup-mode page, and setup flow. Keep **Install normally** and **Portable** in the same installer. Normal setup uses the per-user Programs folder. Portable setup asks for a destination.
- A portable copy must run from its destination with the bundled media tools, store its profile beside the executable, and skip Windows installation registration and shortcuts.
- Build Windows releases with `npm run package:windows -- --publish never` on native Windows. Both architecture jobs in `.github/workflows/windows.yml` must pass the installer extraction and portable startup checks before publishing.
