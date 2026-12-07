import { spawnSync } from "node:child_process";
export function stageCrt(destination) {
  const arch = process.arch === "arm64" ? "arm64" : "x64";
  const script = `$ErrorActionPreference='Stop'
$vswhere=Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) 'Microsoft Visual Studio/Installer/vswhere.exe'
$vs=& $vswhere -latest -products * -property installationPath
$crt=Get-ChildItem (Join-Path $vs 'VC/Redist/MSVC') -Filter 'Microsoft.VC*.CRT' -Directory -Recurse | Where-Object { $_.FullName -match '[\\\\/]${arch}[\\\\/]' -and $_.FullName -notmatch 'onecore' } | Sort-Object FullName -Descending | Select-Object -First 1
if(!$crt){throw 'Cannot locate redistributable ${arch} CRT'}
Copy-Item (Join-Path $crt.FullName '*.dll') -Destination $env:TUBECUTTER_CRT_DESTINATION`;
  const result = spawnSync(
    "powershell.exe",
    ["-NoProfile", "-NonInteractive", "-Command", script],
    {
      stdio: "inherit",
      env: { ...process.env, TUBECUTTER_CRT_DESTINATION: destination },
    },
  );
  if (result.error || result.status !== 0)
    throw new Error("Could not stage Windows media runtime");
}
