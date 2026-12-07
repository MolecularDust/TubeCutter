// Read public YouTube watch-page availability with a fresh, unsigned Chromium profile.
import { app, BrowserWindow } from "electron";
import { mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
const profile = mkdtempSync(join(tmpdir(), "tubecutter-watch-diagnostic-"));
app.setPath("userData", profile);
app.setPath("sessionData", join(profile, "Chromium"));
const watchdog = setTimeout(() => {
  console.log("PUBLIC_WATCH_DIAGNOSTIC", JSON.stringify({status: "PAGE_LOAD_TIMEOUT"}));
  app.exit(1);
}, 45000);
process.on("exit", () => {
  try {
    rmSync(profile, { recursive: true, force: true });
  } catch {}
});
await app.whenReady();
const window = new BrowserWindow({
  show: false,
  webPreferences: {
    sandbox: true,
    contextIsolation: true,
    nodeIntegration: false,
  },
});
window.webContents.setAudioMuted(true);
try {
  void window
    .loadURL("https://www.youtube.com/watch?v=28ZjrtD_iL0")
    .catch(() => {});
  let result;
  for (let i = 0; i < 60; i++) {
    await new Promise((resolve) => setTimeout(resolve, 500));
    result = await window.webContents.executeJavaScript(`(() => {
   const p=globalThis.ytInitialPlayerResponse?.playabilityStatus || document.querySelector('#movie_player')?.getPlayerResponse?.()?.playabilityStatus;
   if(!p) return null;
   const reason=String(p.reason||'').toLowerCase();
   return {status:['OK','ERROR','LOGIN_REQUIRED','UNPLAYABLE','LIVE_STREAM_OFFLINE','CONTENT_CHECK_REQUIRED','AGE_CHECK_REQUIRED'].includes(p.status)?p.status:'UNKNOWN',embeddingFlag:typeof p.playableInEmbed==='boolean'?p.playableInEmbed:null,reason:reason.includes('bot')?'bot_check':reason.includes('sign in')?'sign_in_required':reason.includes('age')?'age_restriction':reason.includes('embed')?'embedding_restriction':reason?'other_restriction':null};
  })()`);
    if (result) break;
  }
  console.log(
    "PUBLIC_WATCH_DIAGNOSTIC",
    JSON.stringify(result || { status: "UNKNOWN" }),
  );
} catch {
  console.log("PUBLIC_WATCH_DIAGNOSTIC: page could not load");
  process.exitCode = 1;
}
clearTimeout(watchdog);
window.destroy();
app.quit();
