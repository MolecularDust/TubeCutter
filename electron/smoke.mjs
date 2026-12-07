import { writeFileSync } from "node:fs";
export async function smoke(main) {
  const result = await main.webContents.executeJavaScript(`(async () => ({
    bridge: !!window.tubecutterDesktop,
    nodeExposed: typeof process !== 'undefined',
    origin: await window.tubecutterDesktop.invoke('player_origin'),
    settings: await window.tubecutterDesktop.invoke('get_settings'),
    jobs: await window.tubecutterDesktop.invoke('jobs'),
    text: document.body.innerText.includes('TubeCutter'),
    denied: await window.tubecutterDesktop.invoke('session_snapshot').then(() => false, () => true)
  }))()`);
  if (
    !result.bridge ||
    result.nodeExposed ||
    !result.text ||
    !result.denied ||
    !/^http:\/\/127\.0\.0\.1:\d+$/.test(result.origin) ||
    result.jobs.length
  )
    throw new Error("Desktop smoke check failed");
  console.log(
    "ELECTRON_SMOKE_OK: isolated renderer, preload bridge, settings, player origin, queue, IPC allowlist",
  );
  if (process.env.TUBECUTTER_ELECTRON_AUTH_SMOKE) {
    main.show();
    const { authSmoke } = await import("./auth-smoke.mjs");
    await authSmoke(main);
  }
  if (process.env.TUBECUTTER_ELECTRON_SETTINGS_SMOKE) {
    main.show();
    const ui = (code) => main.webContents.executeJavaScript(code, true);
    const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
    await ui("document.querySelector('header button').click()");
    await wait(100);
    if (await ui("document.getElementById('speed-average').value !== '3'"))
      throw new Error("Speed averaging did not default to three seconds");
    await ui(
      "(() => {const select=document.getElementById('speed-average'); select.value='5'; select.dispatchEvent(new Event('change',{bubbles:true}));})()",
    );
    let saved = false;
    for (let i = 0; i < 30; i++) {
      await wait(100);
      saved = await ui(
        "window.tubecutterDesktop.invoke('get_settings').then(s => s.speedAverageSeconds === 5)",
      );
      if (saved) break;
    }
    if (!saved)
      throw new Error("Speed averaging was not saved from the settings UI");
    await new Promise((resolve) => {
      main.webContents.once("did-finish-load", resolve);
      main.webContents.reload();
    });
    await ui("document.querySelector('header button').click()");
    for (let i = 0; i < 30; i++) {
      await wait(100);
      if (await ui("document.getElementById('speed-average')?.value === '5'"))
        break;
    }
    if (await ui("document.getElementById('speed-average').value !== '5'"))
      throw new Error("Saved averaging interval did not survive reload");
    await ui(
      "document.getElementById('speed-average').scrollIntoView({block:'center'})",
    );
    console.log(
      "SPEED_SETTINGS_OK: three-second default, native settings UI, saved interval, reload persistence",
    );
  }
  if (process.env.TUBECUTTER_ELECTRON_SEEK_SMOKE) {
    main.show();
    const { seekSmoke } = await import("./seek-smoke.mjs");
    await seekSmoke(main, result.origin);
  }
  if (process.env.TUBECUTTER_ELECTRON_NETWORK_SMOKE) {
    main.show();
    await main.webContents.executeJavaScript(
      "document.getElementById('url').focus()",
    );
    await main.webContents.insertText(
      process.env.TUBECUTTER_TEST_VIDEO_URL ||
        "https://www.youtube.com/watch?v=aqz-KE-bpKQ",
    );
    await main.webContents.executeJavaScript(
      "document.querySelector('.url-row button:last-child').click()",
      true,
    );
    let playing = false;
    for (let i = 0; i < 50; i++) {
      await new Promise((resolve) => setTimeout(resolve, 1000));
      const frame = main.webContents.mainFrame.framesInSubtree.find((f) =>
        f.url.startsWith(result.origin + "/player?"),
      );
      if (!frame) continue;
      try {
        const state = await frame.executeJavaScript(
          "typeof player !== 'undefined' && player?.getPlayerState ? player.getPlayerState() : -9",
        );
        if (state === 1) {
          playing = true;
          break;
        }
        await frame.executeJavaScript("player?.playVideo?.()", true);
      } catch {
        /* the player can navigate while Chromium creates its frame */
      }
    }
    if (!playing) {
      const message = await main.webContents.executeJavaScript(
        "document.querySelector('.preview-error')?.innerText || ''",
      );
      throw new Error(
        `YouTube preview did not start playing${message ? ": " + message : ""}`,
      );
    }
    console.log(
      "ELECTRON_PLAYBACK_OK: real Analyze UI, loopback player, YouTube Chromium playback",
    );
  }
  if (process.env.TUBECUTTER_ELECTRON_SCREENSHOT) {
    main.show();
    await new Promise((resolve) => setTimeout(resolve, 500));
    writeFileSync(
      process.env.TUBECUTTER_ELECTRON_SCREENSHOT,
      (await main.webContents.capturePage()).toPNG(),
    );
  }
}
