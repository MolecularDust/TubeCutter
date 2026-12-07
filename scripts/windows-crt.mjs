import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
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
  // Some ARM64 redist directories also contain the x64-only C++ exception helper.
  // Native ARM64 uses vcruntime140.dll; do not put an incompatible helper beside it.
  for (const name of readdirSync(destination).filter((n) =>
    n.endsWith(".dll"),
  )) {
    const file = join(destination, name);
    const bytes = readFileSync(file);
    if (bytes.toString("ascii", 0, 2) !== "MZ")
      throw new Error(`Invalid Windows runtime: ${name}`);
    const pe = bytes.readUInt32LE(0x3c);
    if (bytes.readUInt32LE(pe) !== 0x4550)
      throw new Error(`Invalid Windows runtime PE header: ${name}`);
    const machine = bytes.readUInt16LE(pe + 4);
    if (
      arch === "arm64" &&
      name === "vcruntime140_1.dll" &&
      machine === 0x8664
    ) {
      rmSync(file);
      console.log(
        "Omitted x64-only vcruntime140_1.dll from native ARM64 runtime",
      );
    } else if (machine !== (arch === "arm64" ? 0xaa64 : 0x8664)) {
      throw new Error(`Wrong Windows runtime architecture: ${name}`);
    }
  }
  if (!existsSync(join(destination, "vcruntime140.dll")))
    throw new Error("Missing app-local Visual C++ runtime");
}
