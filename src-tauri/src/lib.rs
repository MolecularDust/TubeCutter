mod download_files;
mod metadata;
mod model;
mod platform;
mod player;
mod session;
mod speed;
use model::*;
use std::{
    collections::HashMap,
    io::{BufRead, BufReader},
    path::PathBuf,
    process::Stdio,
    sync::{Arc, Mutex},
};
mod runtime;
use runtime as shell;
use shell::{Emitter, Manager, State};
#[cfg(all(feature = "electron-worker", not(feature = "tauri-shell")))]
mod worker;
#[cfg(all(feature = "electron-worker", not(feature = "tauri-shell")))]
pub use worker::run as run_worker;
struct Backend {
    settings: Mutex<Settings>,
    jobs: Arc<Mutex<HashMap<String, Job>>>,
    origin: String,
    sender: std::sync::mpsc::Sender<(String, Settings)>,
    analyzer: Arc<Mutex<Option<u32>>>,
    metadata: Arc<metadata::MetadataCache>,
}
fn settings_path(app: &shell::AppHandle) -> Result<PathBuf, String> {
    let p = app.path().app_config_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
    Ok(p.join("settings.json"))
}
fn auth(c: &mut std::process::Command, s: &Settings) -> Result<(), String> {
    if !s.browser.is_empty() {
        if !["opera", "chrome", "firefox", "safari"].contains(&s.browser.as_str()) {
            return Err("Unsupported browser".into());
        }
        c.args(["--cookies-from-browser", &s.browser]);
    } else if !s.cookies_file.is_empty() {
        let p = PathBuf::from(&s.cookies_file);
        if !p.is_file() {
            return Err("Imported cookies file is no longer accessible".into());
        }
        c.arg("--cookies").arg(p);
    }
    Ok(())
}
fn base(s: &Settings) -> Result<std::process::Command, String> {
    let mut c = platform::command("yt-dlp")?;
    // The Electron worker owns stdin for IPC. Media processes must see EOF.
    c.stdin(Stdio::null());
    c.args([
        "--ignore-config",
        "--no-playlist",
        "--no-warnings",
        "--no-plugin-dirs",
        "--compat-options",
        "prefer-legacy-http-handler",
        "--socket-timeout",
        "20",
        "--retries",
        "2",
    ]);
    if let Ok(p) = platform::binary("ffmpeg") {
        c.arg("--ffmpeg-location").arg(p.parent().unwrap());
    }
    if let Ok(p) = platform::binary("deno") {
        c.arg("--js-runtimes").arg(format!("deno:{}", p.display()));
    }
    match platform::cache_dir() {
        Some(dir) => c.arg("--cache-dir").arg(dir),
        None => c.arg("--no-cache-dir"),
    };
    auth(&mut c, s)?;
    Ok(c)
}
fn safe_error(text: &str) -> String {
    let t = text.to_lowercase();
    if t.contains("python shared library") || t.contains("different team ids") {
        "The bundled downloader cannot load Python under the current macOS signature. This package needs its sidecar signing configuration corrected; use the development build in the meantime.".into()
    } else if t.contains("certificate verify failed") {
        "The media server certificate could not be verified. Check the bundled certificate store and network trust settings. Certificate verification was not bypassed.".into()
    } else if t.contains("confirm you") && t.contains("bot") {
        "YouTube requires sign-in verification. Open Account & Settings, connect YouTube, then analyze again.".into()
    } else if t.contains("cookie") || t.contains("keychain") || t.contains("permission") {
        "Browser cookies are unavailable. Check the browser installation, macOS permissions, and cookie store; alternatively import a Netscape cookies file.".into()
    } else if t.contains("sign in") || t.contains("http error 403") || t.contains("private video") {
        "YouTube denied access. The video may require authentication, or this network may be restricted.".into()
    } else if t.contains("format") {
        "The exact requested format is unavailable. Choose a format listed by Analyze; no lower quality was substituted.".into()
    } else {
        "Media operation failed. Check connectivity, video availability, and media tool versions. No automatic whole-video fallback was attempted.".into()
    }
}
#[cfg_attr(feature = "tauri-shell", tauri::command)]
fn get_settings(s: State<Backend>) -> Settings {
    s.settings.lock().unwrap().clone()
}
#[cfg_attr(feature = "tauri-shell", tauri::command)]
fn save_settings(
    app: shell::AppHandle,
    s: State<Backend>,
    settings: Settings,
) -> Result<(), String> {
    if !settings.destination.is_empty() && !PathBuf::from(&settings.destination).is_dir() {
        return Err("Choose an existing destination folder".into());
    }
    if !settings.speed_average_seconds.is_finite()
        || !(0.5..=30.0).contains(&settings.speed_average_seconds)
    {
        return Err("Speed averaging must be between 0.5 and 30 seconds".into());
    }
    let path = settings_path(&app)?;
    std::fs::write(path, serde_json::to_vec_pretty(&settings).unwrap())
        .map_err(|e| e.to_string())?;
    *s.settings.lock().unwrap() = settings;
    Ok(())
}
#[cfg_attr(feature = "tauri-shell", tauri::command)]
#[cfg(feature = "tauri-shell")]
async fn pick_folder() -> Option<String> {
    rfd::AsyncFileDialog::new()
        .set_title("Choose download destination")
        .pick_folder()
        .await
        .map(|f| f.path().to_string_lossy().into_owned())
}
#[cfg_attr(feature = "tauri-shell", tauri::command)]
#[cfg(feature = "tauri-shell")]
async fn pick_cookies() -> Option<String> {
    rfd::AsyncFileDialog::new()
        .set_title("Import Netscape cookies file")
        .add_filter("Cookies text file", &["txt"])
        .pick_file()
        .await
        .map(|f| f.path().to_string_lossy().into_owned())
}
/// Open Google's own sign-in page in a persistent webview shared with the app. Credentials are
/// typed on Google's pages; the app never sees them. The window has no Tauri IPC capability.
/// Open Google sign-in in the default browser, where passkeys and security keys are supported.
/// The app never receives the login; choose that browser under Download authentication afterwards.
#[cfg_attr(feature = "tauri-shell", tauri::command)]
#[cfg(feature = "tauri-shell")]
fn open_browser_sign_in() -> Result<(), String> {
    const SIGN_IN: &str =
        "https://accounts.google.com/ServiceLogin?service=youtube&continue=https%3A%2F%2Fwww.youtube.com%2F";
    let mut command = if cfg!(target_os = "macos") {
        std::process::Command::new("/usr/bin/open")
    } else {
        // explorer.exe can open a folder for this URL instead of the browser.
        let mut c = std::process::Command::new("rundll32.exe");
        c.arg("url.dll,FileProtocolHandler");
        c
    };
    command
        .arg(SIGN_IN)
        .spawn()
        .map_err(|_| "Could not open the browser")?;
    Ok(())
}
// Async on purpose: a synchronous command that creates a webview window can deadlock on Windows.
#[cfg_attr(feature = "tauri-shell", tauri::command)]
#[cfg(feature = "tauri-shell")]
async fn youtube_sign_in_window(app: shell::AppHandle) -> Result<(), String> {
    show_session_window(app, url::Url::parse("https://accounts.google.com/").unwrap())
}
#[cfg_attr(feature = "tauri-shell", tauri::command)]
#[cfg(feature = "tauri-shell")]
async fn youtube_connect_window(app: shell::AppHandle) -> Result<(), String> {
    show_session_window(app, url::Url::parse("https://www.youtube.com/signin").unwrap())
}
#[cfg(feature = "tauri-shell")]
fn show_session_window(app: shell::AppHandle, url: url::Url) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("youtube-account") {
        window
            .navigate(url)
            .map_err(|_| "Could not load session page")?;
        window.show().map_err(|_| "Could not show session window")?;
        window
            .set_focus()
            .map_err(|_| "Could not focus session window")?;
    } else {
        // The default persistent website store is shared by app webviews; do not use an ephemeral profile.
        tauri::WebviewWindowBuilder::new(&app, "youtube-account", tauri::WebviewUrl::External(url))
            .title("TubeCutter — YouTube account")
            .inner_size(1080., 900.)
            .build()
            .map_err(|_| "Could not open the account window")?;
    }
    Ok(())
}
#[cfg_attr(feature = "tauri-shell", tauri::command)]
fn player_origin(s: State<Backend>) -> String {
    s.origin.clone()
}
#[cfg_attr(feature = "tauri-shell", tauri::command)]
async fn analyze(
    app: shell::AppHandle,
    url: String,
    s: State<'_, Backend>,
) -> Result<serde_json::Value, String> {
    let normalized = normalize(&url)?;
    let settings = s.settings.lock().unwrap().clone();
    let settings = session::prepare(&app, settings)?;
    let metadata = s.metadata.clone();
    let analyzer = s.analyzer.clone();
    {
        let mut active = analyzer.lock().unwrap();
        if active.is_some() {
            return Err("Video analysis is already running".into());
        }
        *active = Some(0);
    }
    let process = analyzer.clone();
    let result=shell::async_runtime::spawn_blocking(move || ->Result<serde_json::Value,String> {
        let mut command=base(&settings)?;
        command.args(["--dump-single-json","--skip-download","--",&normalized]).stdout(Stdio::piped()).stderr(Stdio::piped());
        let child=command.spawn().map_err(|_|"Cannot start yt-dlp")?;
        *process.lock().unwrap()=Some(child.id());
        let o=child.wait_with_output().map_err(|_|"Metadata worker stopped")?;
        if !o.status.success(){return Err(safe_error(&String::from_utf8_lossy(&o.stderr)))}
        let v:serde_json::Value=serde_json::from_slice(&o.stdout).map_err(|_|"Invalid metadata response")?;
        if v["is_live"].as_bool()==Some(true){return Err("Live videos are not supported; choose a finished video".into())}
        // Keep the full metadata so the download of this video can skip extracting it again.
        if let Some(id)=v["id"].as_str(){metadata.put(id,o.stdout.clone())}
        let formats=v["formats"].as_array().map(|a|a.iter().map(|f|serde_json::json!({"format_id":f["format_id"],"height":f["height"],"vcodec":f["vcodec"],"acodec":f["acodec"],"ext":f["ext"]})).collect::<Vec<_>>());
        Ok(serde_json::json!({"id":v["id"],"url":normalized,"title":v["title"],"channel":v["channel"],"duration":v["duration"],"thumbnail":v["thumbnail"],"formats":formats,"subtitles":v["subtitles"]}))
    }).await.map_err(|_|"Metadata worker stopped".to_string());
    *analyzer.lock().unwrap() = None;
    result?
}
fn update(
    app: &shell::AppHandle,
    jobs: &Arc<Mutex<HashMap<String, Job>>>,
    id: &str,
    f: impl FnOnce(&mut Job),
) {
    if let Some(j) = jobs.lock().unwrap().get_mut(id) {
        let canceled = j.state == "canceled";
        f(j);
        if canceled {
            j.state = "canceled".into();
        }
        if !j.hidden {
            let _ = app.emit("job", j.clone());
        }
    }
}
/// Run one queued job with a fresh cookie snapshot, reusing metadata from Analyze when available.
fn run_job(
    app: &shell::AppHandle,
    jobs: &Arc<Mutex<HashMap<String, Job>>>,
    id: &str,
    settings: Settings,
) {
    let settings = match session::prepare(app, settings) {
        Ok(settings) => settings,
        Err(e) => {
            update(app, jobs, id, |j| {
                if j.state != "canceled" {
                    j.state = "failed".into();
                    j.message = e;
                }
                j.pid = 0;
            });
            return;
        }
    };
    let video = jobs.lock().unwrap()[id].request.url.clone();
    let video = normalize(&video)
        .ok()
        .and_then(|u| u.rsplit('=').next().map(str::to_string));
    let cache = app.state::<Backend>().metadata.clone();
    let retry = match video.as_deref().and_then(|v| cache.get(v)) {
        Some(saved) => download(
            app.clone(),
            jobs.clone(),
            id.to_string(),
            settings.clone(),
            Some(saved),
        ),
        None => true,
    };
    if retry {
        // No saved metadata, or it no longer worked (for example its links expired).
        if let Some(v) = video.as_deref() {
            cache.forget(v);
        }
        download(app.clone(), jobs.clone(), id.to_string(), settings, None);
    }
}
/// Returns true when it used saved metadata and the download failed in a way a fresh extraction
/// might fix; the caller then runs it again without the saved metadata.
fn download(
    app: shell::AppHandle,
    jobs: Arc<Mutex<HashMap<String, Job>>>,
    id: String,
    s: Settings,
    saved: Option<Arc<Vec<u8>>>,
) -> bool {
    let r = jobs.lock().unwrap()[&id].request.clone();
    let mut files = None;
    let mut retry_fresh = false;
    let result = (|| -> Result<(), String> {
        let mut c = base(&s)?;
        let info_file = saved
            .as_ref()
            .and_then(|json| session::write_metadata(&app, json).ok());
        let destination = PathBuf::from(&r.destination)
            .canonicalize()
            .map_err(|_| "Destination is unavailable")?;
        files = Some(download_files::DownloadFiles::new(&destination)?);
        let staging = files.as_ref().unwrap();
        let template = format!("%(title).100B [%(id)s] - {}.%(ext)s", &id[..8]);
        c.arg("--paths").arg(&staging.directory);
        c.args(["--no-quiet","--newline","--progress","--no-overwrites","--restrict-filenames","--continue","--progress-template","download:PROGRESS|%(progress._percent_str)s|%(progress.speed)s|%(progress.downloaded_bytes)s|%(progress._eta_str)s","--print","after_move:FILE|%(filepath)s","-o"]).arg(template);
        let mut video = String::from("bv");
        if let Some(h) = r.resolution {
            video.push_str(&format!("[height={h}]"));
        }
        let codec = match r.codec.as_str() {
            "h264" => "avc1",
            "hevc" => "hev1|hvc1|hevc",
            "av1" => "av01",
            "vp9" => "vp09|vp9",
            _ => "",
        };
        if !codec.is_empty() {
            video.push_str(&format!("[vcodec~='^({codec})']"));
        }
        let format = if r.mode == "audio" {
            "ba".to_string()
        } else if r.audio == "none" {
            video.clone()
        } else {
            {
                let a = if r.audio == "original" && r.container == "mp4" {
                    "ba[acodec^=mp4a]"
                } else {
                    "ba"
                };
                let combined = video.replacen("bv", "b", 1);
                let combined = if r.audio == "original" && r.container == "mp4" {
                    format!("{combined}[acodec^=mp4a]")
                } else {
                    combined
                };
                format!("{video}+{a}/{combined}")
            }
        };
        c.args([
            "-f",
            &format,
            "--merge-output-format",
            &r.container,
            "--remux-video",
            &r.container,
        ]);
        if !r.subtitle.is_empty() {
            c.args(["--write-subs", "--sub-langs", &r.subtitle, "--embed-subs"]);
        }
        if let Some([a, b]) = r.section {
            c.args(["--download-sections", &format!("*{a}-{b}")]);
            if r.precise {
                c.arg("--force-keyframes-at-cuts");
                let encoder = match r.codec.as_str() {
                    "hevc" => "libx265",
                    "av1" => "libaom-av1",
                    "vp9" => "libvpx-vp9",
                    _ => "libx264",
                };
                c.args([
                    "--downloader-args",
                    &format!(
                        "ffmpeg_o:-progress pipe:1 -nostats -c:v {encoder} -crf 18 -c:a aac -f {}",
                        if r.container == "mkv" {
                            "matroska"
                        } else {
                            "mp4"
                        }
                    ),
                ]);
            } else {
                c.args(["--downloader-args", "ffmpeg_o:-progress pipe:1 -nostats"]);
            }
        }
        match &info_file {
            Some(file) => c.arg("--load-info-json").arg(&file.0),
            None => c.arg("--").arg(normalize(&r.url)?),
        };
        c.stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = c.spawn().map_err(|_| "Unable to start downloader")?;
        {
            let mut map = jobs.lock().unwrap();
            let j = map.get_mut(&id).unwrap();
            if j.state == "canceled" {
                let _ = platform::signal(child.id(), "cancel");
                let _ = child.wait();
                return Ok(());
            }
            j.pid = child.id();
            j.state = "downloading".into();
            if !j.hidden {
                let _ = app.emit("job", j.clone());
            }
        }
        let stderr = child.stderr.take().unwrap();
        let errors = std::thread::spawn(move || {
            let mut tail = String::new();
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                if tail.len() < 65536 {
                    tail.push_str(&line);
                    tail.push('\n');
                }
            }
            tail
        });
        let rate_start = std::time::Instant::now();
        let mut rate = speed::SpeedMeter::default();
        let backend = app.state::<Backend>();
        let speed_window = || backend.settings.lock().unwrap().speed_average_seconds;
        for line in BufReader::new(child.stdout.take().unwrap())
            .lines()
            .map_while(Result::ok)
        {
            if let Some(micros) = line.strip_prefix("out_time_us=") {
                if let (Ok(us), Some([a, b])) = (micros.parse::<f64>(), r.section) {
                    update(&app, &jobs, &id, |j| {
                        j.progress = (us / 1_000_000.0 / (b - a) * 100.).clamp(0., 99.9);
                        if r.precise {
                            j.state = "processing".into();
                        }
                    });
                }
            } else if let Some(bytes) = line.strip_prefix("total_size=") {
                if let Ok(bytes) = bytes.parse::<u64>() {
                    let speed = rate.observe(rate_start.elapsed().as_secs_f64(), bytes, speed_window());
                    update(&app, &jobs, &id, |j| {
                        j.bytes = format_size(bytes);
                        j.speed = speed.map(format_speed).unwrap_or_default();
                    });
                }
            } else if let Some(rest) = line.strip_prefix("PROGRESS|") {
                let p: Vec<_> = rest.split('|').collect();
                if p.len() == 4 {
                    let bytes = p[2].trim().parse::<u64>().ok();
                    let speed = bytes.and_then(|bytes|
                        rate.observe(rate_start.elapsed().as_secs_f64(), bytes, speed_window())
                    );
                    update(&app, &jobs, &id, |j| {
                        j.progress = p[0]
                            .trim()
                            .trim_end_matches('%')
                            .parse()
                            .unwrap_or(j.progress);
                        // Apply the same app-level window instead of yt-dlp's own estimate.
                        if let Some(bytes) = bytes {
                            j.bytes = format_size(bytes);
                            j.speed = speed.map(format_speed).unwrap_or_default();
                        }
                        j.eta = if p[3].trim() == "NA" {
                            String::new()
                        } else {
                            p[3].trim().into()
                        };
                    });
                }
            } else if let Some(path) = line.strip_prefix("FILE|") {
                update(&app, &jobs, &id, |j| j.path = path.into());
            } else if line.contains("[Merger]") {
                update(&app, &jobs, &id, |j| j.state = "merging".into());
            } else if line.contains("[Video") || line.contains("[ExtractAudio]") {
                update(&app, &jobs, &id, |j| j.state = "processing".into());
            }
        }
        let status = child
            .wait()
            .map_err(|_| "Downloader did not exit cleanly")?;
        let errors = errors.join().unwrap_or_default();
        update(&app, &jobs, &id, |j| j.pid = 0);
        if jobs.lock().unwrap()[&id].state == "canceled" {
            return Ok(());
        }
        if !status.success() {
            if let Some(dir) = platform::cache_dir() {
                use std::io::Write;
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(dir.with_file_name("last-error.log"))
                {
                    let _ = writeln!(
                        f,
                        "--- exit {status} (cached info: {}) ---\n{}",
                        info_file.is_some(),
                        redact(&errors)
                    );
                }
            }
            if info_file.is_some() && !errors.to_lowercase().contains("http error 429") {
                retry_fresh = true;
                return Ok(());
            }
            return Err(safe_error(&errors));
        }
        let path = jobs.lock().unwrap()[&id].path.clone();
        if path.is_empty() || !PathBuf::from(&path).is_file() {
            return Err("Downloader returned no output file".into());
        }
        if r.section.is_some() && !r.precise {
            normalize_fast(&app, &jobs, &id, &path, &r)?;
            if jobs.lock().unwrap()[&id].state == "canceled" {
                return Ok(());
            }
        }
        let probe = platform::command("ffprobe")?
            .args([
                "-v",
                "error",
                "-show_entries",
                "format=duration:stream=codec_type,codec_name,width,height,start_time,duration",
                "-of",
                "json",
                &path,
            ])
            .output()
            .map_err(|_| "Cannot inspect output")?;
        if !probe.status.success() {
            return Err("Output failed FFprobe inspection".into());
        }
        let data: serde_json::Value =
            serde_json::from_slice(&probe.stdout).map_err(|_| "Invalid inspection result")?;
        let streams = data["streams"].as_array().ok_or("Output has no streams")?;
        let has_audio = streams.iter().any(|s| s["codec_type"] == "audio");
        if r.mode == "audio" && streams.iter().any(|s| s["codec_type"] == "video") {
            return Err("Audio-only output unexpectedly contains video".into());
        }
        if r.mode == "video" && r.audio == "none" && has_audio {
            return Err("Output unexpectedly contains audio".into());
        }
        if (r.mode == "audio" || r.audio != "none") && !has_audio {
            return Err("Output audio stream is missing".into());
        }
        if r.mode == "video"
            && r.codec != "auto"
            && !streams
                .iter()
                .any(|s| s["codec_name"].as_str() == Some(r.codec.as_str()))
        {
            return Err("Output codec differs from the requested codec".into());
        }
        let duration = data["format"]["duration"]
            .as_str()
            .and_then(|v| v.parse::<f64>().ok())
            .ok_or("Output duration is missing")?;
        let expected = r.section.map(|[a, b]| b - a).unwrap_or(r.duration);
        let deviation = duration - expected;
        let message = format!(
            "Verified duration: {duration:.3}s (difference {deviation:+.3}s). {}",
            if r.section.is_some() && deviation.abs() > 0.25 {
                if r.precise {
                    "Warning: precise cut exceeds 250ms tolerance."
                } else {
                    "Fast Cut includes keyframe pre-roll. Use Precise Cut for exact boundaries."
                }
            } else {
                ""
            }
        );
        if let Some(h) = r.resolution {
            if r.mode == "video"
                && !data["streams"]
                    .as_array()
                    .unwrap_or(&vec![])
                    .iter()
                    .any(|v| v["height"].as_u64() == Some(h as u64))
            {
                return Err("Output dimensions differ from the requested resolution".into());
            }
        }
        // Serialize publishing and completion with Cancel: a canceled job never publishes output.
        let mut map = jobs.lock().unwrap();
        let j = map.get_mut(&id).ok_or("Unknown download")?;
        if j.state == "canceled" {
            return Ok(());
        }
        let custom_name = r
            .file_name
            .as_deref()
            .map(|name| output_file_name(name, &r.container))
            .transpose()?;
        let final_path = staging.publish(std::path::Path::new(&path), custom_name.as_deref())?;
        j.path = final_path.to_string_lossy().into_owned();
        j.state = "completed".into();
        j.progress = 100.;
        if let Ok(metadata) = std::fs::metadata(&final_path) {
            j.bytes = format_size(metadata.len());
        }
        j.speed.clear();
        j.eta.clear();
        j.message = message;
        j.pid = 0;
        if !j.hidden {
            let _ = app.emit("job", j.clone());
        }
        Ok(())
    })();
    // The worker reaches here only after its media processes have exited.
    if let Some(files) = files.as_ref() {
        let cleanup = files.cleanup();
        update(&app, &jobs, &id, |j| {
            if j.state == "canceled" {
                j.path.clear();
                j.speed.clear();
                j.eta.clear();
                j.pid = 0;
                j.message = match cleanup {
                    Ok(()) => "Canceled. Partial download files deleted.".into(),
                    Err(e) => e,
                };
            } else if let Err(e) = cleanup {
                j.message = format!("{} {e}", j.message);
            }
        });
    }
    if let Err(e) = result {
        update(&app, &jobs, &id, |j| {
            if j.state != "canceled" {
                j.state = "failed".into();
                j.message = e;
            }
            j.pid = 0;
        });
    }
    retry_fresh
}
// Some HTTP delivery formats retain a positive PTS origin when stream-copied.
// Normalize that origin locally without downloading or encoding any additional media.
fn normalize_fast(
    app: &shell::AppHandle,
    jobs: &Arc<Mutex<HashMap<String, Job>>>,
    id: &str,
    path: &str,
    request: &Request,
) -> Result<(), String> {
    let scan = platform::command("ffprobe")?
        .args([
            "-v",
            "error",
            "-select_streams",
            if request.mode == "audio" {
                "a:0"
            } else {
                "v:0"
            },
            "-read_intervals",
            "%+#64",
            "-show_entries",
            "packet=pts_time:format=duration",
            "-of",
            "json",
            path,
        ])
        .output()
        .map_err(|_| "Cannot inspect clip timestamps")?;
    let v: serde_json::Value =
        serde_json::from_slice(&scan.stdout).map_err(|_| "Cannot read clip timestamps")?;
    let first = v["packets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| p["pts_time"].as_str()?.parse::<f64>().ok())
        .filter(|n| n.is_finite())
        .reduce(f64::min)
        .ok_or("Clip has no media packets")?;
    let mut first = first;
    if request.mode == "audio" {
        if let Some([a, b]) = request.section {
            let duration = v["format"]["duration"]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .ok_or("Audio clip duration is unavailable")?;
            if (duration - (b - a)).abs() > 0.25 {
                if (duration - b).abs() < 0.25 && first.abs() < 0.25 {
                    first = a;
                } else {
                    return Err(
                        "Fast Cut audio timestamps could not be aligned. Use Precise Cut.".into(),
                    );
                }
            }
        }
    }
    if first <= 0.25 {
        return Ok(());
    }
    let p = PathBuf::from(path);
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .ok_or("Invalid clip extension")?;
    let temp = p.with_extension(format!("normalized.{ext}"));
    let child = platform::command("ffmpeg")?
        .args([
            "-v",
            "error",
            "-n",
            "-ss",
            &first.to_string(),
            "-i",
            path,
            "-map",
            "0",
            "-c",
            "copy",
            "-avoid_negative_ts",
            "make_zero",
        ])
        .arg(&temp)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "Cannot normalize clip timestamps")?;
    let canceled = {
        let mut map = jobs.lock().unwrap();
        let j = map.get_mut(id).unwrap();
        if j.state == "canceled" {
            true
        } else {
            j.pid = child.id();
            j.state = "processing".into();
            if !j.hidden {
                let _ = app.emit("job", j.clone());
            }
            false
        }
    };
    if canceled {
        let _ = platform::signal(child.id(), "cancel");
    }
    let output = child
        .wait_with_output()
        .map_err(|_| "Clip normalization worker stopped")?;
    update(app, jobs, id, |j| j.pid = 0);
    if jobs.lock().unwrap()[id].state == "canceled" {
        return Ok(());
    }
    if !output.status.success() {
        return Err("Cannot normalize clip timestamps. Use Precise Cut".into());
    }
    std::fs::rename(temp, p).map_err(|_| "Cannot finalize normalized clip")?;
    Ok(())
}

#[cfg_attr(feature = "tauri-shell", tauri::command)]
async fn enqueue(app: shell::AppHandle, s: State<'_, Backend>, request: Request) -> Result<String, String> {
    validate(&request)?;
    if !PathBuf::from(&request.destination).is_dir() {
        return Err("Choose an existing destination folder".into());
    }
    let settings = s.settings.lock().unwrap().clone();
    // Validate authentication before creating a visible queue row.
    session::preflight(&app, &settings)?;
    let id = uuid::Uuid::new_v4().to_string();
    let job = Job {
        id: id.clone(),
        title: request
            .file_name
            .as_deref()
            .map(|name| output_file_name(name, &request.container))
            .transpose()?
            .unwrap_or_else(|| request.title.clone()),
        state: "queued".into(),
        progress: 0.,
        speed: String::new(),
        bytes: String::new(),
        eta: String::new(),
        message: String::new(),
        path: String::new(),
        pid: 0,
        request,
        hidden: false,
    };
    s.jobs.lock().unwrap().insert(id.clone(), job.clone());
    let _ = app.emit("job", job);
    s.sender
        .send((id.clone(), settings))
        .map_err(|_| "Download worker is unavailable")?;
    Ok(id)
}
#[cfg_attr(feature = "tauri-shell", tauri::command)]
fn jobs(s: State<Backend>) -> Vec<Job> {
    s.jobs
        .lock()
        .unwrap()
        .values()
        .filter(|j| !j.hidden)
        .cloned()
        .collect()
}
#[cfg_attr(feature = "tauri-shell", tauri::command)]
fn control(
    app: shell::AppHandle,
    s: State<Backend>,
    id: String,
    action: String,
) -> Result<(), String> {
    if !["pause", "resume", "cancel"].contains(&action.as_str()) {
        return Err("Invalid queue action".into());
    }
    let mut map = s.jobs.lock().unwrap();
    let j = map.get_mut(&id).ok_or("Unknown download")?;
    if ["completed", "failed", "canceled"].contains(&j.state.as_str()) {
        return Err("Download is no longer active".into());
    }
    if j.pid == 0 && action != "cancel" {
        return Err("Wait until the download starts before pausing".into());
    }
    if j.pid != 0 {
        platform::signal(j.pid, &action)?;
    }
    j.state = match action.as_str() {
        "pause" => "paused",
        "resume" => "downloading",
        _ => "canceled",
    }
    .into();
    if !j.hidden {
        let _ = app.emit("job", j.clone());
    }
    Ok(())
}
#[cfg_attr(feature = "tauri-shell", tauri::command)]
fn clear_completed(s: State<Backend>) -> Vec<String> {
    clear_finished(&mut s.jobs.lock().unwrap())
}
#[cfg_attr(feature = "tauri-shell", tauri::command)]
async fn retry(app: shell::AppHandle, s: State<'_, Backend>, id: String) -> Result<String, String> {
    let request = {
        let map = s.jobs.lock().unwrap();
        let j = map.get(&id).ok_or("Unknown download")?;
        if j.state != "failed" {
            return Err("Only failed downloads can be retried".into());
        }
        j.request.clone()
    };
    enqueue(app, s, request).await
}
#[cfg_attr(feature = "tauri-shell", tauri::command)]
#[cfg(feature = "tauri-shell")]
fn reveal(s: State<Backend>, id: String) -> Result<(), String> {
    let map = s.jobs.lock().unwrap();
    let j = map.get(&id).ok_or("Unknown download")?;
    if j.state != "completed" || !PathBuf::from(&j.path).is_file() {
        return Err("Completed file is unavailable".into());
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("/usr/bin/open")
            .args(["-R", &j.path])
            .spawn()
            .map_err(|_| "Could not reveal file")?;
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Explorer needs the path quoted as one raw argument after /select,
        std::process::Command::new("explorer.exe")
            .raw_arg(format!("/select,\"{}\"", j.path))
            .spawn()
            .map_err(|_| "Could not reveal file")?;
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    return Err("Reveal is not implemented for this platform".into());
    Ok(())
}
#[cfg_attr(feature = "tauri-shell", tauri::command)]
#[cfg(feature = "tauri-shell")]
fn read_clipboard(app: shell::AppHandle) -> Result<String, String> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    let text = app.clipboard().read_text().map_err(|_| {
        "Could not read the clipboard. Copy a video link and try again.".to_string()
    })?;
    if text.trim().is_empty() {
        return Err("The clipboard contains no text. Copy a video link first.".into());
    }
    Ok(text.trim().to_string())
}
#[cfg(feature = "tauri-shell")]
pub fn run() {
    // On Windows ARM64 (seen on Snapdragon), scrolling and input stall for about two seconds
    // while the YouTube preview initializes its GPU compositing / DirectX surface.
    // Disabling GPU hardware acceleration in WebView2 (Test B) keeps the window completely responsive.
    // The variable replaces Tauri's default arguments, so they are repeated.
    #[cfg(all(windows, target_arch = "aarch64"))]
    if std::env::var_os("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").is_none() {
        std::env::set_var(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --site-per-process --disable-gpu",
        );
    }
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let settings = settings_path(app.handle())
                .ok()
                .and_then(|p| std::fs::read(p).ok())
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default();
            if let Ok(dir) = session::dir(app.handle()) {
                session::sweep_stale(&dir);
            }
            if let Ok(cache) = app.path().app_cache_dir() {
                platform::set_cache_dir(cache.join("yt-dlp"));
            }
            let jobs: Arc<Mutex<HashMap<String, Job>>> = Arc::new(Mutex::new(HashMap::new()));
            let (sender, receiver) = std::sync::mpsc::channel::<(String, Settings)>();
            let worker_jobs = jobs.clone();
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                for (id, settings) in receiver {
                    if worker_jobs
                        .lock()
                        .unwrap()
                        .get(&id)
                        .is_some_and(|j| j.state != "canceled")
                    {
                        run_job(&handle, &worker_jobs, &id, settings);
                    }
                }
            });
            app.manage(Backend {
                settings: Mutex::new(settings),
                jobs,
                sender,
                analyzer: Arc::new(Mutex::new(None)),
                metadata: Arc::new(metadata::MetadataCache::default()),
                origin: player::start().map_err(std::io::Error::other)?,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            read_clipboard,
            get_settings,
            save_settings,
            pick_folder,
            pick_cookies,
            open_browser_sign_in,
            youtube_sign_in_window,
            youtube_connect_window,
            player_origin,
            analyze,
            enqueue,
            jobs,
            control,
            clear_completed,
            retry,
            reveal
        ])
        .build(tauri::generate_context!())
        .expect("Unable to start TubeCutter");
    app.run(|app, event| {
        if let tauri::RunEvent::Exit = event {
            let s = app.state::<Backend>();
            if let Some(pid) = *s.analyzer.lock().unwrap() {
                if pid != 0 {
                    let _ = platform::signal(pid, "cancel");
                }
            }
            for j in s.jobs.lock().unwrap().values() {
                if j.pid != 0 {
                    let _ = platform::signal(j.pid, "cancel");
                }
            }
            if let Ok(dir) = session::dir(app) {
                session::remove_own(&dir);
            }
        }
    });
}

/// Strips session cookie values from yt-dlp's verbose output before it is written to the diagnostic log.
fn redact(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("-cookies ") {
        out.push_str(&rest[..i]);
        out.push_str("-cookies <redacted> ");
        let tail = &rest[i + 9..];
        let end = [" -headers", " -ss ", " -t ", " -i ", " -c "]
            .iter()
            .filter_map(|m| tail.find(m))
            .min()
            .unwrap_or(tail.len());
        rest = &tail[end + 1.min(tail.len() - end)..];
    }
    out.push_str(rest);
    out
}


#[cfg(test)]
mod error_tests {
    use super::*;
    #[test]
    fn sensitive_diagnostics_are_not_reflected() {
        let e = safe_error("Cookie decryption failed: SECRET_VALUE /private/auth-file.txt");
        assert!(!e.contains("SECRET_VALUE"));
        assert!(!e.contains("auth-file"));
        assert!(e.contains("Browser cookies"));
    }
    #[test]
    fn native_packaging_is_not_misreported_as_authentication() {
        let e = safe_error(
            "Failed to load Python shared library /private/temp/Python: different Team IDs",
        );
        assert!(e.contains("signature"));
        assert!(!e.contains("YouTube denied"));
    }
    #[test]
    fn macos_private_paths_do_not_imply_private_videos() {
        assert!(!safe_error("/private/var/tmp: unexpected failure").contains("YouTube denied"));
    }
}
