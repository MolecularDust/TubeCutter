module.exports = {
  appId: "com.mike.tubecutter.electron",
  productName: "TubeCutter",
  directories: { output: "dist-electron" },
  files: [
    "dist/**/*",
    "electron/**/*.mjs",
    "electron/preload.cjs",
    "!electron/*.test.mjs",
    "!electron/fixtures/**/*",
    "package.json",
  ],
  extraResources: [
    {
      from: "src-tauri/target/release",
      to: "worker",
      filter: [
        process.platform === "win32"
          ? "tubecutter-worker.exe"
          : "tubecutter-worker",
      ],
    },
    { from: ".tools/electron/media", to: "media" },
    { from: "LICENSES", to: "LICENSES" },
    { from: "LICENSE", to: "LICENSE" },
    { from: "docs/DEPENDENCIES.md", to: "DEPENDENCIES.md" },
    ...(process.platform === "win32"
      ? [{ from: ".tools/electron/media/bin", to: "worker", filter: ["*.dll"] }]
      : []),
  ],
  // Electron's own frameworks need JIT entitlements; the unpacked Python runtime retains its
  // upstream signatures. Developer-ID/notarized distribution remains a separate release gate.
  afterPack: "scripts/electron-after-pack.cjs",
  afterSign: "scripts/electron-after-sign.cjs",
  mac: {
    target: ["dir"],
    artifactName: "TubeCutter_${version}_macOS_${arch}.${ext}",
    icon: "src-tauri/icons/icon.icns",
    category: "public.app-category.video",
    identity: "-",
    // Ad-hoc Electron frameworks have no Team ID. Enabling library validation here prevents
    // launch. Production Developer-ID signing must enable hardened runtime before notarizing.
    hardenedRuntime: false,
    entitlements: "electron/entitlements.mac.plist",
    entitlementsInherit: "electron/entitlements.mac.plist",
    signIgnore: ["Contents/Resources/(media|worker)/"],
  },
  win: { target: ["nsis"], icon: "src-tauri/icons/icon.ico" },
  nsis: {
    oneClick: false,
    artifactName: "TubeCutter_${version}_Windows_${arch}_Setup.${ext}",
    script: "scripts/installer/TubeCutterSetup.nsi",
    // The setup script declares its own MUI languages and translations.
    multiLanguageInstaller: false,
    packElevateHelper: false,
  },
  linux: {
    target: ["AppImage"],
    icon: "src-tauri/icons/128x128.png",
    category: "AudioVideo",
  },
};
