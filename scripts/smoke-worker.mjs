// Exercise the real Rust worker through the same private pipe used by Electron.
import assert from "node:assert/strict";
import { mkdtempSync, rmSync, readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { tmpdir } from "node:os";
import { WorkerClient } from "../electron/worker-client.mjs";
const data = mkdtempSync(join(tmpdir(), "tubecutter-worker-smoke-"));
const worker = new WorkerClient(
  resolve(
    process.env.TUBECUTTER_TEST_WORKER ||
      `src-tauri/target/release/tubecutter-worker${process.platform === "win32" ? ".exe" : ""}`,
  ),
  {
    data,
    media: resolve(
      process.env.TUBECUTTER_TEST_MEDIA || ".tools/electron/media",
    ),
    snapshot: async () => {
      throw new Error("Disposable profile has no sign-in");
    },
  },
);
const request = {
  url: "https://www.youtube.com/watch?v=aqz-KE-bpKQ",
  title: "Big Buck Bunny",
  fileName: "TubeCutter smoke clip",
  destination: data,
  container: "mp4",
  resolution: 144,
  codec: "h264",
  audio: "original",
  mode: "video",
  subtitle: "",
  section: [10, 15],
  precise: true,
  duration: 634,
};
try {
  const settings = {
    destination: data,
    browser: "",
    cookiesFile: "",
    appearance: "system",
    speedAverageSeconds: 3,
  };
  assert.equal((await worker.call("get_settings")).speedAverageSeconds, 3);
  assert.deepEqual(await worker.call("jobs"), []);
  assert.match(
    await worker.call("player_origin"),
    /^http:\/\/127\.0\.0\.1:\d+$/,
  );
  await worker.call("save_settings", { settings });
  assert.deepEqual(await worker.call("get_settings"), settings);
  await worker.call("save_settings", {
    settings: { ...settings, speedAverageSeconds: 5 },
  });
  assert.equal((await worker.call("get_settings")).speedAverageSeconds, 5);
  assert.equal(
    JSON.parse(readFileSync(join(data, "settings.json"), "utf8"))
      .speedAverageSeconds,
    5,
  );
  await assert.rejects(
    worker.call("save_settings", {
      settings: { ...settings, speedAverageSeconds: 0 },
    }),
    /Speed averaging/,
  );
  assert.equal((await worker.call("get_settings")).speedAverageSeconds, 5);
  await worker.call("save_settings", { settings });

  await assert.rejects(worker.call("analyze", { url: "file:///etc/passwd" }));
  await assert.rejects(worker.call("completed_path", { id: "missing" }));
  await assert.rejects(worker.call("session_snapshot"));
  await worker.call("save_settings", {
    settings: { ...settings, browser: "app" },
  });
  await assert.rejects(worker.call("enqueue", { request }), /Connect YouTube/);
  assert.deepEqual(
    await worker.call("jobs"),
    [],
    "failed authentication must not leave a queued row",
  );
  await worker.call("save_settings", { settings });
  console.log(
    "WORKER_SMOKE_OK: settings, player, URL validation, private IPC, anonymous/authenticated session boundary",
  );
  const analyzeIndex = process.argv.indexOf("--analyze-url");
  if (analyzeIndex !== -1) {
    const video = await worker.call("analyze", {
      url: process.argv[analyzeIndex + 1],
    });
    assert(video.formats.length > 0);
    console.log(`REQUESTED_VIDEO_ANALYZE_OK: ${video.formats.length} formats`);
  }
  if (process.argv.includes("--network")) {
    const video = await worker.call("analyze", { url: request.url });
    assert.equal(video.id, "aqz-KE-bpKQ");
    assert(
      video.formats.some((f) => f.height === 144 && /^avc/.test(f.vcodec)),
    );
    console.log(`NETWORK_ANALYZE_OK: ${video.formats.length} formats`);
    const terminal = new Map();
    worker.on("job", (j) => {
      if (["completed", "failed", "canceled"].includes(j.state))
        terminal.set(j.id, j);
    });
    const id = await worker.call("enqueue", {
      request: { ...request, duration: video.duration },
    });
    const deadline = Date.now() + 120_000;
    while (!terminal.has(id) && Date.now() < deadline)
      await new Promise((r) => setTimeout(r, 200));
    const result = terminal.get(id);
    assert.equal(
      result?.state,
      "completed",
      result?.message || "Download timed out",
    );
    assert.equal(readdirSync(data).filter((f) => f.endsWith(".mp4")).length, 1);
    assert(
      !readdirSync(data).some((f) => f.endsWith(".partial")),
      "staging cleanup",
    );
    await worker.call("reveal", { id }).then(
      () => assert.fail("OS reveal belongs to Electron"),
      () => {},
    );
    assert.equal(await worker.call("completed_path", { id }), result.path);
    assert.deepEqual(await worker.call("clear_completed"), [id]);
    assert.deepEqual(await worker.call("jobs"), []);
    console.log(
      `NETWORK_CLIP_OK: five-second precise H.264/AAC clip, FFprobe verification, publication, cleanup, clear queue (${result.message})`,
    );
  }
} finally {
  await worker.stop();
  rmSync(data, { recursive: true, force: true });
}
