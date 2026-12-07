import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
export async function seekSmoke(main, origin) {
  main.focus();
  main.webContents.focus();
  const ui = (code) => main.webContents.executeJavaScript(code, true);
  await ui("document.getElementById('url').focus()");
  await main.webContents.insertText(
    "https://www.youtube.com/watch?v=M7lc1UVf-VE",
  );
  await ui("document.querySelector('.url-row button:last-child').click()");
  let frame;
  for (let i = 0; i < 60; i++) {
    await wait(500);
    frame = main.webContents.mainFrame.framesInSubtree.find((f) =>
      f.url.startsWith(origin + "/player?"),
    );
    if (
      (frame && process.env.TUBECUTTER_ELECTRON_MOCK_PLAYER) ||
      (frame &&
        (await ui("!document.querySelector('.playhead-handle').disabled")))
    )
      break;
  }
  assert(frame, "YouTube player loaded");
  if (process.env.TUBECUTTER_ELECTRON_MOCK_PLAYER) {
    // Keep UI/persistence checks repeatable when YouTube rejects anonymous embeds.
    // The real loopback host still handles every seek/play/pause message.
    await frame.executeJavaScript(`(() => {
      onYouTubeIframeAPIReady = () => {};
      player?.destroy?.();
      player = new class {
        state = -1; time = 0; muted = false;
        getPlayerState() { return this.state; }
        getCurrentTime() { return this.time; }
        isMuted() { return this.muted; }
        mute() { this.muted = true; }
        unMute() { this.muted = false; }
        seekTo(time) { this.time = time; }
        loadVideoById({startSeconds}) { this.time = startSeconds; this.playVideo(); }
        playVideo() { this.state = 1; send('state', 1); }
        pauseVideo() { this.state = 2; send('state', 2); }
      };
      send('ready', true);
    })()`);
    await wait(100);
  }
  assert(
    await ui("!document.querySelector('.playhead-handle').disabled"),
    "YouTube player ready",
  );
  const playerState = () =>
    frame.executeJavaScript(
      "({state:player.getPlayerState(),time:player.getCurrentTime()})",
    );
  const toggle = () =>
    ui("document.querySelector('.seek-playback-option input').click()");
  const seek = async (fraction) => {
    await ui(
      "document.querySelector('.timeline').scrollIntoView({block:'center'})",
    );
    const { x, y, duration } = await ui(
      `(() => {const t=document.querySelector('.timeline'); const r=t.getBoundingClientRect();return {x:r.left+r.width*${fraction},y:r.top+r.height/2,duration:Number(document.querySelector('.playhead-handle').getAttribute('aria-valuemax'))}})()`,
    );
    main.webContents.sendInputEvent({
      type: "mouseDown",
      x: Math.round(x),
      y: Math.round(y),
      button: "left",
      clickCount: 1,
    });
    main.webContents.sendInputEvent({
      type: "mouseUp",
      x: Math.round(x),
      y: Math.round(y),
      button: "left",
      clickCount: 1,
    });
    await wait(100);
    return fraction * duration;
  };
  const expectPlayback = async (playing, position) => {
    let last;
    for (let i = 0; i < 30; i++) {
      await wait(300);
      last = await playerState();
      if (
        (playing ? last.state === 1 : [2, 5].includes(last.state)) &&
        Math.abs(last.time - position) < 4
      ) {
        if (!playing) {
          await wait(700);
          assert.notEqual(
            (await playerState()).state,
            1,
            "seek remains paused",
          );
        }
        return;
      }
    }
    if (process.env.TUBECUTTER_SEEK_SCREENSHOT)
      writeFileSync(
        process.env.TUBECUTTER_SEEK_SCREENSHOT,
        (await main.webContents.capturePage()).toPNG(),
      );
    throw new Error(
      `Seek playback mismatch: expected playing=${playing}, at=${position}; got ${JSON.stringify(last)}`,
    );
  };
  assert.equal(
    await ui("document.querySelector('.seek-playback-option input').checked"),
    true,
    "enabled by default",
  );
  await toggle();
  await expectPlayback(false, await seek(0.12));
  console.log("SEEK_PAUSED_OK: first seek before playback");
  await toggle();
  await expectPlayback(true, await seek(0.2));
  await toggle();
  await expectPlayback(false, await seek(0.3));
  await ui("document.querySelector('.preview-button').click()");
  await expectPlayback(true, 0);
  await expectPlayback(false, await seek(0.4));
  assert.equal(
    await ui(
      "document.querySelector('.preview-button').textContent.includes('Stop')",
    ),
    false,
  );
  await toggle();
  await expectPlayback(true, await seek(0.5));
  main.webContents.sendInputEvent({ type: "keyDown", keyCode: "Right" });
  main.webContents.sendInputEvent({ type: "keyUp", keyCode: "Right" });
  await wait(700);
  assert.equal(
    (await playerState()).state,
    1,
    "keyboard seek follows preference",
  );
  await toggle();
  for (const width of [760, 1080]) {
    main.setSize(width, 900);
    await wait(200);
    const layout = await ui(
      "(() => {const a=document.querySelector('.seek-playback-option').getBoundingClientRect(),b=document.querySelector('.preview-button').getBoundingClientRect();return {above:a.bottom<=b.top, fits:a.right<=innerWidth}})()",
    );
    assert(layout.above && layout.fits, `checkbox layout at ${width}px`);
  }
  if (process.env.TUBECUTTER_SEEK_SCREENSHOT)
    writeFileSync(
      process.env.TUBECUTTER_SEEK_SCREENSHOT,
      (await main.webContents.capturePage()).toPNG(),
    );
  await new Promise((resolve) => {
    main.webContents.once("did-finish-load", resolve);
    main.webContents.reload();
  });
  assert.equal(
    await ui("document.querySelector('.seek-playback-option input').checked"),
    false,
    "preference survives reload",
  );
  console.log(
    `SEEK_CONTROL_OK${process.env.TUBECUTTER_ELECTRON_MOCK_PLAYER ? " (simulated player)" : ""}: paused/playing/selection-preview modes, keyboard, saved preference, desktop and narrow layout`,
  );
}
