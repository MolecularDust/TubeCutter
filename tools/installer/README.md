# macOS installer release checklist

The user requires the **standard classic yellow/gold macOS package-box icon** for **Install TubeCutter.pkg**. The blue package icon is not approved. This is a persistent release requirement, not a styling suggestion.

The build uses `assets/classic-package.png` and verifies its pinned SHA256 before packaging. The artwork and provenance are recorded in [assets/README.md](assets/README.md). Never substitute the host Mac's `Installer.app/Contents/Resources/package.icns`: its appearance varies with macOS and can be blue.

Before publishing a macOS installer:

1. Build with the existing Electron packaging workflow. Confirm that the pinned yellow icon check passes.
2. Mount the **final DMG** in Finder and inspect it visually. **Install TubeCutter.pkg** must have the yellow package icon; **Open Privacy & Security** remains the separate blue shortcut. Do not treat a successful build, signature check, or checksum as a visual check.
3. If the package icon is blue, stop the release and fix the asset selection. Do not publish that DMG or rely on its default system icon.
4. Confirm the installer instructions, labels, and icon layout, then perform the existing signature, payload-version, architecture, and DMG checks. Do not run the installer over an active TubeCutter instance.
5. Test upgrading the installed legacy Tauri app. Confirm that `/Applications/TubeCutter.app` itself has the expected Electron bundle ID, version, and executable, and that this exact copy opens. A success receipt is insufficient: PackageKit previously put the new app in `TubeCutter.localized` because strict bundle-identity matching was left enabled. The postinstall version check must pass before launching.

This requirement also applies when changing Electron/Tauri packaging, build hosts, macOS versions, or CI tooling.
