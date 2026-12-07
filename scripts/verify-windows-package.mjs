// Check the actual packaged binaries, rather than trusting electron-builder's arch flag.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";

const app = resolve(process.argv[2]);
const arch = process.argv[3];
assert(["x64", "arm64"].includes(arch), "Specify x64 or arm64");
assert.equal(process.platform, "win32", "Run on native Windows");
assert.equal(process.arch, arch, "Node must match the packaged architecture");
const machine = { x64: 0x8664, arm64: 0xaa64 }[arch];
const resources = join(app, "resources");
const bin = join(resources, "media/bin");
const files = [
  join(app, "TubeCutter.exe"),
  join(resources, "worker/tubecutter-worker.exe"),
  ...["yt-dlp", "ffmpeg", "ffprobe", "deno"].map((n) => join(bin, n + ".exe")),
];
for (const dir of [bin, join(resources, "worker")]) {
  const dlls = readdirSync(dir).filter((name) => name.endsWith(".dll"));
  assert(dlls.length, `Missing app-local Visual C++ runtime: ${dir}`);
  files.push(...dlls.map((name) => join(dir, name)));
}
const hashes = {};
for (const file of files) {
  const bytes = readFileSync(file);
  assert.equal(bytes.toString("ascii", 0, 2), "MZ", `Not a PE binary: ${file}`);
  const pe = bytes.readUInt32LE(0x3c);
  assert.equal(bytes.readUInt32LE(pe), 0x4550, `Invalid PE header: ${file}`);
  assert.equal(
    bytes.readUInt16LE(pe + 4),
    machine,
    `Wrong architecture: ${file}`,
  );
  hashes[file.slice(app.length + 1).replaceAll("\\", "/")] = createHash(
    "sha256",
  )
    .update(bytes)
    .digest("hex");
}
function run(exe, args) {
  const result = spawnSync(exe, args, { encoding: "utf8", timeout: 60_000 });
  if (result.error) throw result.error;
  assert.equal(result.status, 0, `${exe} failed: ${result.stderr}`);
  return result.stdout;
}
run(join(bin, "yt-dlp.exe"), ["--version"]);
run(join(bin, "deno.exe"), ["eval", 'console.log("Deno runtime OK")']);
const work = mkdtempSync(join(tmpdir(), "tubecutter-windows-media-"));
try {
  const clip = join(work, "clip.mp4");
  run(join(bin, "ffmpeg.exe"), [
    "-hide_banner",
    "-loglevel",
    "error",
    "-f",
    "lavfi",
    "-i",
    "color=c=black:s=64x64:r=10",
    "-f",
    "lavfi",
    "-i",
    "anullsrc=r=44100:cl=stereo",
    "-t",
    "1",
    "-c:v",
    "libx264",
    "-c:a",
    "aac",
    "-y",
    clip,
  ]);
  const probe = JSON.parse(
    run(join(bin, "ffprobe.exe"), [
      "-v",
      "error",
      "-show_streams",
      "-show_format",
      "-of",
      "json",
      clip,
    ]),
  );
  assert(probe.streams.some((s) => s.codec_name === "h264"));
  assert(probe.streams.some((s) => s.codec_name === "aac"));
  assert(Math.abs(Number(probe.format.duration) - 1) < 0.1);
} finally {
  rmSync(work, { recursive: true, force: true });
}
const { version } = JSON.parse(
  readFileSync(new URL("../package.json", import.meta.url)),
);
const output = dirname(app);
const installerName = `TubeCutter_${version}_Windows_${arch}_Setup.exe`;
const installer = readFileSync(join(output, installerName));
assert.equal(
  installer.toString("ascii", 0, 2),
  "MZ",
  "Installer is not executable",
);
const digest = createHash("sha256").update(installer).digest("hex");
writeFileSync(
  join(output, `Windows-${arch}-SHA256SUMS.txt`),
  `${digest}  ${installerName}\n`,
);
writeFileSync(
  join(output, `Windows-${arch}-build.json`),
  JSON.stringify(
    {
      version,
      architecture: arch,
      commit: process.env.GITHUB_SHA,
      installer: { name: installerName, sha256: digest },
      files: hashes,
    },
    null,
    2,
  ) + "\n",
);
console.log(
  `WINDOWS_PACKAGE_OK: native ${arch} app, worker, media tools, CRT, H.264/AAC encoding and probing, installer checksum`,
);
