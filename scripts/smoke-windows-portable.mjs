import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const installer = resolve(process.argv[2]);
const temp = mkdtempSync(join(tmpdir(), "tubecutter-setup-"));
const destination = join(temp, "TubeCutter Portable");
const env = { ...process.env, TUBECUTTER_ELECTRON_SMOKE: "1" };
delete env.TUBECUTTER_ELECTRON_PROFILE;

function run(exe, args, options = {}) {
  const child = spawnSync(exe, args, {
    stdio: "inherit",
    timeout: 120_000,
    ...options,
  });
  if (child.error) throw child.error;
  assert.equal(child.status, 0, `Failed to run ${exe}`);
}

try {
  // NSIS requires /D= to be unquoted and last, even with spaces.
  run(installer, ["/S", "/PORTABLE=1", `/D=${destination}`], {
    windowsVerbatimArguments: true,
  });
  assert(existsSync(join(destination, "portable.marker")));
  assert(!existsSync(join(destination, "uninstall.exe")));
  run(join(destination, "TubeCutter.exe"), [], { env });
  assert(existsSync(join(destination, "Data", "Electron")));
  console.log("WINDOWS_PORTABLE_OK: setup extraction, startup, and folder-local profile");
} finally {
  rmSync(temp, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
