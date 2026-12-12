import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
const script = readFileSync(
  new URL("../src-tauri/src/player.html", import.meta.url),
  "utf8",
).match(/<script>([\s\S]*?)<\/script>/)[1];
function fixture(state = -1) {
  let handler,
    poll,
    events,
    time = 0;
  const calls = [],
    messages = [],
    parent = { postMessage: (message) => messages.push(message) };
  const player = {
    getCurrentTime: () => time,
    getPlayerState: () => state,
    isMuted: () => false,
    mute: () => calls.push(["mute"]),
    unMute: () => calls.push(["unmute"]),
    loadVideoById: ({ startSeconds }) => {
      calls.push(["load", startSeconds]);
      state = 3;
    },
    seekTo: (value) => calls.push(["seek", value]),
    playVideo: () => {
      calls.push(["play"]);
      state = 3;
    },
    pauseVideo: () => {
      calls.push(["pause"]);
      state = 2;
    },
  };
  const context = {
    URLSearchParams,
    location: { search: "?token=fixture&id=aqz-KE-bpKQ" },
    parent,
    addEventListener: (_type, callback) => {
      handler = callback;
    },
    setInterval: (callback) => {
      poll = callback;
    },
    YT: {
      Player: function (_id, options) {
        events = options.events;
        return player;
      },
    },
  };
  runInNewContext(script, context);
  context.onYouTubeIframeAPIReady();
  return {
    calls,
    messages,
    poll: () => poll(),
    command: (action, value, token = "fixture") =>
      handler({ source: parent, data: { action, value, token } }),
    arrive: (position, nextState) => {
      time = position;
      state = nextState;
      events.onStateChange({ data: state });
    },
  };
}
test("first paused seek waits for its requested frame before pausing and reporting time", () => {
  const f = fixture();
  f.command("seek-paused", 40);
  assert.deepEqual(f.calls, [["mute"], ["load", 40]]);
  f.poll();
  assert.equal(f.messages.length, 0, "stale initial time is withheld");
  f.arrive(40, 1);
  assert.deepEqual(f.calls.slice(-2), [["pause"], ["unmute"]]);
  f.poll();
  assert.equal(f.messages.at(-1).value, 40);
});
test("seeking an already paused video does not start playback", () => {
  const f = fixture(2);
  f.command("seek-paused", 80);
  assert.deepEqual(f.calls, [["seek", 80]]);
  f.arrive(80, 2);
  assert.deepEqual(f.calls.at(-1), ["pause"]);
});
test("a newer play request cancels an outstanding paused seek", () => {
  const f = fixture();
  f.command("seek-paused", 40);
  f.command("seek", 100);
  f.command("play");
  f.arrive(100, 1);
  assert.equal(
    f.calls.some(([action]) => action === "pause"),
    false,
  );
});
test("paused seeking accepts the end state and ignores the wrong token", () => {
  const f = fixture(1);
  f.command("seek-paused", 100, "other");
  assert.equal(f.calls.length, 0);
  f.command("seek-paused", 100);
  f.arrive(100, 0);
  f.poll();
  assert.deepEqual(f.calls.at(-1), ["pause"]);
  assert.equal(f.messages.at(-1).value, 100);
});

test("paused seek recovers when the first load plays at the wrong timestamp", () => {
  const f = fixture();
  f.command("seek-paused", 40);
  f.command("seek-paused", 40);
  assert.deepEqual(f.calls, [["mute"], ["load", 40]]);
  f.arrive(0, 1);
  assert.deepEqual(f.calls.slice(-2), [["pause"], ["seek", 40]]);
  f.arrive(40, 2);
  assert.deepEqual(f.calls.at(-1), ["unmute"]);
  f.poll();
  assert.equal(f.messages.at(-1).value, 40);
});
