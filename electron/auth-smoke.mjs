// Exercise the real settings buttons and account IPC against synthetic provider pages.
// This runs only with a disposable smoke-test profile, without credentials or network traffic.
import { BrowserWindow } from "electron";
import assert from "node:assert/strict";
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
export async function authSmoke(main) {
  const ui = (code) => main.webContents.executeJavaScript(code, true);
  const ses = main.webContents.session;
  const visited = [];
  ses.protocol.handle("https", (request) => {
    const u = new URL(request.url);
    visited.push(u.hostname);
    const redirect = (url) =>
      new Response(null, { status: 302, headers: { Location: url } });
    if (u.hostname === "accounts.google.com")
      return redirect(
        "https://accounts.youtube.com/accounts/SetSID?fixture=example",
      );
    if (u.hostname === "accounts.youtube.com")
      return redirect("https://www.youtube.com/channel_switcher");
    if (u.hostname === "www.youtube.com" && u.pathname === "/signin")
      return redirect("https://accounts.google.com/ServiceLogin");
    return new Response("<h1>TubeCutter account test fixture</h1>", {
      headers: { "content-type": "text/html" },
    });
  });
  let account;
  try {
    await ui("document.querySelector('header button').click()");
    await wait(100);
    async function choose(browser) {
      await ui(
        `(() => {const s=document.getElementById('download-auth');s.value=${JSON.stringify(browser)};s.dispatchEvent(new Event('change',{bubbles:true}));})()`,
      );
      for (let i = 0; i < 30; i++) {
        await wait(50);
        if (
          await ui(
            `window.tubecutterDesktop.invoke('get_settings').then(s=>s.browser===${JSON.stringify(browser)})`,
          )
        )
          return;
      }
      throw new Error("Authentication choice was not saved");
    }
    await choose("opera");
    assert.equal(
      await ui("!!document.querySelector('[data-sign-in=browser]')"),
      process.platform !== "win32",
      "external browser action follows platform support for browser authentication",
    );
    await choose("app");
    assert.equal(
      await ui("!!document.querySelector('[data-sign-in=browser]')"),
      false,
      "app authentication hides external browser action",
    );
    async function loaded(path) {
      for (let i = 0; i < 100; i++) {
        await wait(50);
        account = BrowserWindow.getAllWindows().find(
          (w) => w !== main && !w.isDestroyed(),
        );
        if (
          account &&
          !account.webContents.isLoading() &&
          account.webContents.getURL() === path
        )
          return;
      }
      throw new Error("Account window did not finish its synthetic navigation");
    }
    await ui("document.querySelector('[data-sign-in=google]').click()");
    await loaded("https://www.youtube.com/channel_switcher");
    assert(
      visited.includes("accounts.youtube.com"),
      "Google-to-YouTube handoff is allowed",
    );
    assert.equal(
      account.webContents.session,
      ses,
      "account and preview use the same persistent Chromium session",
    );
    const id = account.id;
    assert.equal(
      await account.webContents.executeJavaScript(
        "typeof window.tubecutterDesktop==='undefined' && typeof process==='undefined' && typeof require==='undefined'",
      ),
      true,
      "account page has no app privileges",
    );
    await ui("document.querySelector('[data-sign-in=youtube]').click()");
    await loaded("https://www.youtube.com/channel_switcher");
    assert.equal(
      account.id,
      id,
      "Connect YouTube reuses the app account window",
    );
    await ui(
      "window.tubecutterDesktop.invoke('youtube_playback_window',{url:'https://www.youtube.com/watch?v=28ZjrtD_iL0&t=11864s&pp=fixture'})",
    );
    await loaded("https://www.youtube.com/watch?v=28ZjrtD_iL0");
    await assert.rejects(
      ui(
        "window.tubecutterDesktop.invoke('youtube_playback_window',{url:'https://untrusted.example/'})",
      ),
    );
    assert.equal(
      account.webContents.getURL(),
      "https://www.youtube.com/watch?v=28ZjrtD_iL0",
    );
    console.log(
      "AUTH_FLOW_OK: app-specific sign-in buttons, Google/YouTube redirects, shared session, remote isolation, validated in-app watch link",
    );
  } finally {
    account?.destroy();
    ses.protocol.unhandle("https");
  }
}
