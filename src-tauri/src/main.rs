#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const HUB_VERSION: &str = "1.0.0";

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct HubConfig {
    #[serde(default)]
    onboarding_done: bool,
    #[serde(default = "default_true")]
    launch_in_hub: bool,
    #[serde(default)]
    auto_launch_app: Option<String>,
    #[serde(default)]
    hub_asset_updated_at: Option<String>,
}

impl Default for HubConfig {
    fn default() -> Self {
        Self {
            onboarding_done: false,
            launch_in_hub: true,
            auto_launch_app: None,
            hub_asset_updated_at: None,
        }
    }
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct PrereqStatus {
    node_version: Option<String>,
    ytdlp_version: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct AppEntry {
    id: String,
    name: String,
    category: String,
    status: String, // "available" | "coming_soon"
    repo: Option<String>,
    accent: String,
    installed: bool,
    external_link: bool,
    install_path: Option<String>,
    installed_version: Option<String>,
    latest_version: Option<String>,
    update_available: bool,
    rust_pip_ready: bool,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct HubState {
    hub_version: String,
    hub_update_available: bool,
    hub_latest_updated_at: Option<String>,
    hub_root: String,
    apps_dir: String,
    onboarding_done: bool,
    launch_in_hub: bool,
    auto_launch_app: Option<String>,
    prereqs: PrereqStatus,
    apps: Vec<AppEntry>,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct LaunchResult {
    embedded: bool,
    url: Option<String>,
    message: String,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ProgressEvent {
    app_id: String,
    percent: u8,
    message: String,
}

fn hub_root_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            // If running from target/debug or target/release during dev, step up to project root
            if dir.ends_with("target\\debug")
                || dir.ends_with("target\\release")
                || dir.ends_with("target/debug")
                || dir.ends_with("target/release")
            {
                if let Some(root) = dir.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
                    return root.to_path_buf();
                }
            }
            return dir.to_path_buf();
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn apps_dir() -> PathBuf {
    let p = hub_root_dir().join("apps");
    let _ = fs::create_dir_all(&p);
    p
}

fn config_path() -> PathBuf {
    hub_root_dir().join("hub-config.json")
}

fn load_config() -> HubConfig {
    if let Ok(raw) = fs::read_to_string(config_path()) {
        if let Ok(cfg) = serde_json::from_str::<HubConfig>(&raw) {
            return cfg;
        }
    }
    HubConfig::default()
}

fn save_config(cfg: &HubConfig) {
    if let Ok(txt) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(config_path(), txt);
    }
}

fn run_hidden_cmd(program: &str, args: &[&str], cwd: Option<&Path>) -> Result<String, String> {
    let mut cmd = Command::new(program);
    cmd.args(args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok(stdout)
    } else {
        Err(if !stderr.is_empty() { stderr } else { stdout })
    }
}

const MAX_TT_SLOTS: usize = 3;
const MAX_YT_SLOTS: usize = 4;
static PREREQS_CACHE: Mutex<Option<PrereqStatus>> = Mutex::new(None);
static TT_SLOT_LOADED: [std::sync::atomic::AtomicBool; MAX_TT_SLOTS] = [
    std::sync::atomic::AtomicBool::new(false),
    std::sync::atomic::AtomicBool::new(false),
    std::sync::atomic::AtomicBool::new(false),
];
static YT_SLOT_LOADED: [std::sync::atomic::AtomicBool; MAX_YT_SLOTS] = [
    std::sync::atomic::AtomicBool::new(false),
    std::sync::atomic::AtomicBool::new(false),
    std::sync::atomic::AtomicBool::new(false),
    std::sync::atomic::AtomicBool::new(false),
];
static ACTIVE_YT_SLOT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn check_prereqs_fresh() -> PrereqStatus {
    let (node_version, ytdlp_version) = std::thread::scope(|s| {
        let h_node = s.spawn(|| {
            run_hidden_cmd("node", &["-v"], None)
                .ok()
                .and_then(|s| s.lines().next().map(|l| l.trim().to_string()))
                .filter(|s| !s.is_empty())
        });
        let h_ytdlp = s.spawn(|| {
            run_hidden_cmd("yt-dlp", &["--version"], None)
                .ok()
                .and_then(|s| s.lines().next().map(|l| l.trim().to_string()))
                .filter(|s| !s.is_empty())
        });
        (
            h_node.join().ok().flatten(),
            h_ytdlp.join().ok().flatten(),
        )
    });
    let st = PrereqStatus {
        node_version,
        ytdlp_version,
    };
    if let Ok(mut g) = PREREQS_CACHE.lock() {
        *g = Some(st.clone());
    }
    st
}

fn check_prereqs() -> PrereqStatus {
    if let Ok(g) = PREREQS_CACHE.lock() {
        if let Some(ref cached) = *g {
            return cached.clone();
        }
    }
    check_prereqs_fresh()
}

fn read_package_version(dir: &Path) -> Option<String> {
    let raw = fs::read_to_string(dir.join("package.json")).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    val.get("version")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_start_matches('v').to_string())
}

fn compare_semver(a: &str, b: &str) -> i32 {
    let pa: Vec<u32> = a
        .trim_start_matches('v')
        .split('.')
        .map(|x| x.parse::<u32>().unwrap_or(0))
        .collect();
    let pb: Vec<u32> = b
        .trim_start_matches('v')
        .split('.')
        .map(|x| x.parse::<u32>().unwrap_or(0))
        .collect();
    for i in 0..3 {
        let va = *pa.get(i).unwrap_or(&0);
        let vb = *pb.get(i).unwrap_or(&0);
        if va > vb {
            return 1;
        }
        if va < vb {
            return -1;
        }
    }
    0
}

fn locate_tiktok_scroller() -> Option<(PathBuf, bool)> {
    // 1. Portable apps/tiktok-scroller inside MediaSource
    let portable = apps_dir().join("tiktok-scroller");
    if portable.join("server.js").exists() {
        return Some((portable, false));
    }
    // 2. Sibling ../TikTokScroller (auto-detect existing installation!)
    if let Some(parent) = hub_root_dir().parent() {
        let sibling = parent.join("TikTokScroller");
        if sibling.join("server.js").exists() {
            return Some((sibling, true));
        }
    }
    // 3. Direct child ./TikTokScroller
    let direct = hub_root_dir().join("TikTokScroller");
    if direct.join("server.js").exists() {
        return Some((direct, true));
    }
    None
}

fn locate_youtube_service() -> Option<(PathBuf, bool)> {
    let portable = apps_dir().join("youtube-pip");
    if portable.join("server.js").exists() {
        return Some((portable, false));
    }
    if let Some(parent) = hub_root_dir().parent() {
        let sibling = parent.join("YouTubeService");
        if sibling.join("server.js").exists() {
            return Some((sibling, true));
        }
    }
    let direct = hub_root_dir().join("YouTubeService");
    if direct.join("server.js").exists() {
        return Some((direct, true));
    }
    None
}

fn ensure_youtube_server_running(dir: &Path) -> Result<String, String> {
    let health_url = "http://127.0.0.1:47842/api/health";
    if ureq::get(health_url).timeout(Duration::from_millis(800)).call().is_ok() {
        return Ok("http://127.0.0.1:47842".to_string());
    }
    let server_js = dir.join("server.js");
    if !server_js.exists() {
        return Err("server.js not found in YouTubeService folder.".to_string());
    }
    let mut cmd = Command::new("node");
    cmd.arg(&server_js).current_dir(dir);
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn().map_err(|e| format!("Failed to start YouTube Node.js server: {}", e))?;
    for _ in 0..50 {
        thread::sleep(Duration::from_millis(80));
        if ureq::get(health_url).timeout(Duration::from_millis(350)).call().is_ok() {
            return Ok("http://127.0.0.1:47842".to_string());
        }
    }
    Err("YouTube Service server did not respond on port 47842.".to_string())
}

fn fetch_github_latest_version(repo: &str) -> (Option<String>, Option<String>) {
    let mut ver: Option<String> = None;
    let mut sha: Option<String> = None;
    let pkg_url = format!("https://raw.githubusercontent.com/{}/main/package.json", repo);
    if let Ok(resp) = ureq::get(&pkg_url)
        .set("User-Agent", "MediaSource-Hub")
        .timeout(std::time::Duration::from_secs(6))
        .call()
    {
        if let Ok(val) = resp.into_json::<serde_json::Value>() {
            if let Some(v) = val.get("version").and_then(|v| v.as_str()) {
                ver = Some(v.trim().trim_start_matches('v').to_string());
            }
        }
    }
    let commit_url = format!("https://api.github.com/repos/{}/commits/main", repo);
    if let Ok(resp) = ureq::get(&commit_url)
        .set("User-Agent", "MediaSource-Hub")
        .timeout(std::time::Duration::from_secs(6))
        .call()
    {
        if let Ok(val) = resp.into_json::<serde_json::Value>() {
            if let Some(s) = val.get("sha").and_then(|v| v.as_str()) {
                sha = Some(s.chars().take(7).collect());
            }
        }
    }
    (ver, sha)
}

fn read_local_commit(dir: &Path) -> Option<String> {
    // Fast zero-process .git/HEAD read (<0.1ms instead of spawning git.exe)
    let git_dir = dir.join(".git");
    if git_dir.is_dir() {
        if let Ok(head) = fs::read_to_string(git_dir.join("HEAD")) {
            let head = head.trim();
            if let Some(ref_path) = head.strip_prefix("ref: ") {
                if let Ok(sha) = fs::read_to_string(git_dir.join(ref_path.trim())) {
                    let s: String = sha.trim().chars().take(7).collect();
                    if s.len() >= 7 {
                        return Some(s);
                    }
                }
            } else if head.len() >= 7 {
                return Some(head.chars().take(7).collect());
            }
        }
    }
    fs::read_to_string(dir.join(".hub-commit"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn build_apps_catalog(
    tt_remote: (Option<String>, Option<String>),
    yt_remote: (Option<String>, Option<String>),
) -> Vec<AppEntry> {
    let tt_loc = locate_tiktok_scroller();
    let (tt_installed, tt_external, tt_path, tt_ver, tt_local_sha, tt_rust_ready) = match tt_loc {
        Some((p, is_ext)) => {
            let ver = read_package_version(&p);
            let sha = read_local_commit(&p);
            let rust_ready = p.join("pip-tauri").join("tt-doomscroll-pip.exe").exists();
            (true, is_ext, Some(p.to_string_lossy().to_string()), ver, sha, rust_ready)
        }
        None => (false, false, None, None, None, false),
    };

    let (tt_latest, tt_remote_sha) = tt_remote;
    let semver_newer = match (&tt_latest, &tt_ver) {
        (Some(lat), Some(cur)) => compare_semver(lat, cur) > 0,
        _ => false,
    };
    let commit_newer = match (&tt_remote_sha, &tt_local_sha) {
        (Some(r), Some(l)) => r != l,
        (Some(_), None) => tt_installed,
        _ => false,
    };
    let tt_update = tt_installed && (semver_newer || commit_newer);
    let tt_latest_display = match (&tt_latest, &tt_remote_sha) {
        (Some(v), Some(s)) => Some(format!("{} ({})", v, s)),
        (Some(v), None) => Some(v.clone()),
        (None, Some(s)) => Some(s.clone()),
        (None, None) => None,
    };

    let yt_loc = locate_youtube_service();
    let (yt_installed, yt_external, yt_path, yt_ver, yt_local_sha, yt_rust_ready) = match yt_loc {
        Some((p, is_ext)) => {
            let ver = read_package_version(&p);
            let sha = read_local_commit(&p);
            let rust_ready = p.join("pip-tauri").join("yt-pip.exe").exists();
            (true, is_ext, Some(p.to_string_lossy().to_string()), ver, sha, rust_ready)
        }
        None => (false, false, None, None, None, false),
    };
    let (yt_latest, yt_remote_sha) = yt_remote;
    let yt_semver_newer = match (&yt_latest, &yt_ver) {
        (Some(lat), Some(cur)) => compare_semver(lat, cur) > 0,
        _ => false,
    };
    let yt_commit_newer = match (&yt_remote_sha, &yt_local_sha) {
        (Some(r), Some(l)) => r != l,
        (Some(_), None) => yt_installed,
        _ => false,
    };
    let yt_update = yt_installed && (yt_semver_newer || yt_commit_newer);
    let yt_latest_display = match (&yt_latest, &yt_remote_sha) {
        (Some(v), Some(s)) => Some(format!("{} ({})", v, s)),
        (Some(v), None) => Some(v.clone()),
        (None, Some(s)) => Some(s.clone()),
        (None, None) => None,
    };

    vec![
        AppEntry {
            id: "tiktok-scroller".to_string(),
            name: "TikTok Scroller".to_string(),
            category: "media".to_string(),
            status: "available".to_string(),
            repo: Some("Faustias/TikTok-Scroller".to_string()),
            accent: "#fe2c55".to_string(),
            installed: tt_installed,
            external_link: tt_external,
            install_path: tt_path,
            installed_version: tt_ver,
            latest_version: tt_latest_display,
            update_available: tt_update,
            rust_pip_ready: tt_rust_ready,
        },
        AppEntry {
            id: "youtube-pip".to_string(),
            name: "YouTube PiP & Feed".to_string(),
            category: "media".to_string(),
            status: "available".to_string(),
            repo: Some("Faustias/YT-Together".to_string()),
            accent: "#ff0033".to_string(),
            installed: yt_installed,
            external_link: yt_external,
            install_path: yt_path,
            installed_version: yt_ver,
            latest_version: yt_latest_display,
            update_available: yt_update,
            rust_pip_ready: yt_rust_ready,
        },
        AppEntry {
            id: "watch-together".to_string(),
            name: "Watch Together".to_string(),
            category: "social".to_string(),
            status: "coming_soon".to_string(),
            repo: None,
            accent: "#7c5cff".to_string(),
            installed: false,
            external_link: false,
            install_path: None,
            installed_version: None,
            latest_version: None,
            update_available: false,
            rust_pip_ready: false,
        },
        AppEntry {
            id: "listen-together".to_string(),
            name: "Listen Together".to_string(),
            category: "social".to_string(),
            status: "coming_soon".to_string(),
            repo: None,
            accent: "#25f4ee".to_string(),
            installed: false,
            external_link: false,
            install_path: None,
            installed_version: None,
            latest_version: None,
            update_available: false,
            rust_pip_ready: false,
        },
    ]
}

fn check_hub_remote_release() -> Option<String> {
    let url = "https://api.github.com/repos/Faustias/MediaSource/releases/latest";
    let resp = ureq::get(url)
        .set("User-Agent", "MediaSource-Hub")
        .timeout(Duration::from_secs(6))
        .call()
        .ok()?;
    let val: serde_json::Value = resp.into_json().ok()?;
    let assets = val.get("assets")?.as_array()?;
    for a in assets {
        if a.get("name").and_then(|v| v.as_str()) == Some("MediaSource.exe") {
            if let Some(u) = a.get("updated_at").and_then(|v| v.as_str()) {
                return Some(u.to_string());
            }
        }
    }
    None
}

fn build_hub_state(check_remote: bool) -> HubState {
    let cfg = load_config();
    // Run all remote GitHub checks in parallel (3x faster update check!)
    let (hub_remote_ts, tt_remote, yt_remote) = if check_remote {
        std::thread::scope(|s| {
            let h_hub = s.spawn(check_hub_remote_release);
            let h_tt = s.spawn(|| fetch_github_latest_version("Faustias/TikTok-Scroller"));
            let h_yt = s.spawn(|| fetch_github_latest_version("Faustias/YT-Together"));
            (
                h_hub.join().ok().flatten(),
                h_tt.join().ok().unwrap_or((None, None)),
                h_yt.join().ok().unwrap_or((None, None)),
            )
        })
    } else {
        (None, (None, None), (None, None))
    };

    let mut hub_update_available = false;
    let mut hub_latest_updated_at = None;
    if let Some(remote_ts) = hub_remote_ts {
        hub_latest_updated_at = Some(remote_ts.clone());
        hub_update_available = match &cfg.hub_asset_updated_at {
            Some(saved) => saved != &remote_ts,
            None => true,
        };
    }
    HubState {
        hub_version: HUB_VERSION.to_string(),
        hub_update_available,
        hub_latest_updated_at,
        hub_root: hub_root_dir().to_string_lossy().to_string(),
        apps_dir: apps_dir().to_string_lossy().to_string(),
        onboarding_done: cfg.onboarding_done,
        launch_in_hub: cfg.launch_in_hub,
        auto_launch_app: cfg.auto_launch_app,
        prereqs: check_prereqs(),
        apps: build_apps_catalog(tt_remote, yt_remote),
    }
}

#[tauri::command]
async fn self_update_hub(app: AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let emit_prog = |pct: u8, msg: &str| {
            let _ = app.emit(
                "hub-progress",
                ProgressEvent {
                    app_id: "media-source".to_string(),
                    percent: pct,
                    message: msg.to_string(),
                },
            );
        };

        emit_prog(15, "Checking latest MediaSource release...");
        let remote_ts = check_hub_remote_release();
        let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
        let tmp_path = exe_path.with_extension("exe.new");
        let old_path = exe_path.with_extension("exe.old");

        emit_prog(40, "Downloading MediaSource.exe...");
        let dl_url = "https://github.com/Faustias/MediaSource/releases/latest/download/MediaSource.exe";
        let ps = format!(
            "$ErrorActionPreference='Stop'; Invoke-WebRequest -UseBasicParsing -Uri '{}' -OutFile '{}' -TimeoutSec 90",
            dl_url,
            tmp_path.to_string_lossy().replace('\'', "''")
        );
        run_hidden_cmd("powershell", &["-NoProfile", "-Command", &ps], None)?;

        if !tmp_path.exists() {
            return Err("Downloaded MediaSource.exe.new not found.".to_string());
        }

        emit_prog(85, "Applying update & restarting MediaSource...");
        let _ = fs::remove_file(&old_path);
        fs::rename(&exe_path, &old_path).map_err(|e| format!("Failed to rename running exe: {}", e))?;
        if let Err(e) = fs::rename(&tmp_path, &exe_path) {
            let _ = fs::rename(&old_path, &exe_path);
            return Err(format!("Failed to move new exe into place: {}", e));
        }

        let mut cfg = load_config();
        if let Some(ts) = remote_ts {
            cfg.hub_asset_updated_at = Some(ts);
            save_config(&cfg);
        }

        emit_prog(100, "Restarting MediaSource...");
        let _ = Command::new(&exe_path).spawn();
        thread::sleep(Duration::from_millis(250));
        std::process::exit(0);
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_hub_state() -> Result<HubState, String> {
    tauri::async_runtime::spawn_blocking(|| build_hub_state(false))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn check_all_updates() -> Result<HubState, String> {
    tauri::async_runtime::spawn_blocking(|| build_hub_state(true))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_onboarding_done(done: bool) -> HubState {
    let mut cfg = load_config();
    cfg.onboarding_done = done;
    save_config(&cfg);
    build_hub_state(false)
}

#[tauri::command]
fn set_launch_in_hub(enabled: bool) -> HubState {
    let mut cfg = load_config();
    cfg.launch_in_hub = enabled;
    save_config(&cfg);
    build_hub_state(false)
}

#[tauri::command]
fn set_auto_launch_app(app_id: Option<String>) -> HubState {
    let mut cfg = load_config();
    cfg.auto_launch_app = app_id.filter(|s| !s.trim().is_empty());
    save_config(&cfg);
    build_hub_state(false)
}

fn ensure_tiktok_server_running(dir: &Path) -> Result<String, String> {
    let health_url = "http://127.0.0.1:47832/api/health";
    if ureq::get(health_url).timeout(Duration::from_millis(800)).call().is_ok() {
        return Ok("http://127.0.0.1:47832".to_string());
    }
    let server_js = dir.join("server.js");
    if !server_js.exists() {
        return Err("server.js not found in TikTok Scroller folder.".to_string());
    }
    let mut cmd = Command::new("node");
    cmd.arg(&server_js).current_dir(dir);
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn().map_err(|e| format!("Failed to start Node.js server: {}", e))?;

    for _ in 0..50 {
        thread::sleep(Duration::from_millis(80));
        if ureq::get(health_url).timeout(Duration::from_millis(350)).call().is_ok() {
            return Ok("http://127.0.0.1:47832".to_string());
        }
    }
    Err("TikTok Scroller server did not respond on port 47832.".to_string())
}

#[tauri::command]
async fn install_or_update_app(app: AppHandle, app_id: String) -> Result<HubState, String> {
    tauri::async_runtime::spawn_blocking(move || install_or_update_app_sync(app, app_id))
        .await
        .map_err(|e| e.to_string())?
}

fn install_or_update_app_sync(app: AppHandle, app_id: String) -> Result<HubState, String> {
    if app_id != "tiktok-scroller" && app_id != "youtube-pip" {
        return Err("This module is coming soon and not published yet.".to_string());
    }

    let emit_prog = |pct: u8, msg: &str| {
        let _ = app.emit(
            "hub-progress",
            ProgressEvent {
                app_id: app_id.clone(),
                percent: pct,
                message: msg.to_string(),
            },
        );
    };

    if app_id == "youtube-pip" {
        let target_dir = match locate_youtube_service() {
            Some((p, _)) => p,
            None => apps_dir().join("youtube-pip"),
        };
        fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
        emit_prog(15, "Downloading YouTube Service from GitHub...");
        let target_str = target_dir.to_string_lossy().replace('\'', "''");
        let updated_via_git = if target_dir.join(".git").exists() {
            run_hidden_cmd("git", &["pull", "--ff-only"], Some(&target_dir)).is_ok()
        } else {
            false
        };
        if !updated_via_git {
            let ps = format!(
                "$ErrorActionPreference='Stop'; \
                $tmp = Join-Path ([System.IO.Path]::GetTempPath()) ('ms-yt-' + [System.Guid]::NewGuid().ToString('N')); \
                New-Item -ItemType Directory -Force -Path $tmp | Out-Null; \
                $zip = Join-Path $tmp 'repo.zip'; \
                Invoke-WebRequest -UseBasicParsing -Uri 'https://github.com/Faustias/YT-Together/archive/refs/heads/main.zip' -OutFile $zip -TimeoutSec 60; \
                Expand-Archive -Path $zip -DestinationPath $tmp -Force; \
                $src = Get-ChildItem -Path $tmp -Directory | Select-Object -First 1; \
                Get-ChildItem -Path $src.FullName -Force | Where-Object {{ $_.Name -ne 'data' }} | ForEach-Object {{ Copy-Item -Path $_.FullName -Destination '{0}' -Recurse -Force }}; \
                Remove-Item -Path $tmp -Recurse -Force -ErrorAction SilentlyContinue",
                target_str
            );
            run_hidden_cmd("powershell", &["-NoProfile", "-Command", &ps], None)?;
        }
        emit_prog(65, "Downloading YouTube Rust PiP module...");
        let dest_exe = target_dir.join("pip-tauri").join("yt-pip.exe");
        let _ = fs::create_dir_all(dest_exe.parent().unwrap_or(&target_dir));
        let exe_str = dest_exe.to_string_lossy().replace('\'', "''");
        let ps_exe = format!(
            "$ErrorActionPreference='Stop'; \
            $rel = Invoke-RestMethod -Uri 'https://api.github.com/repos/Faustias/YT-Together/releases/latest' -Headers @{{ 'User-Agent' = 'MediaSource-Hub' }} -TimeoutSec 15; \
            $asset = $rel.assets | Where-Object {{ $_.name -match 'yt-pip.*\\.exe$' }} | Select-Object -First 1; \
            if ($asset -and $asset.browser_download_url) {{ \
              $tmp = '{0}.new'; \
              Invoke-WebRequest -UseBasicParsing -Uri $asset.browser_download_url -OutFile $tmp -TimeoutSec 60; \
              if (Test-Path '{0}.old') {{ Remove-Item -Force '{0}.old' -ErrorAction SilentlyContinue }}; \
              if (Test-Path '{0}') {{ Move-Item -Force '{0}' '{0}.old' -ErrorAction SilentlyContinue }}; \
              Move-Item -Force $tmp '{0}'; \
            }}",
            exe_str
        );
        let _ = run_hidden_cmd("powershell", &["-NoProfile", "-Command", &ps_exe], None);
        emit_prog(85, "Restarting YouTube Service server...");
        let _ = run_hidden_cmd(
            "powershell",
            &[
                "-NoProfile",
                "-Command",
                "Get-CimInstance Win32_Process -Filter \"Name='node.exe'\" | Where-Object { $_.CommandLine -like '*YouTubeService*server.js*' -or $_.CommandLine -like '*youtube-pip*server.js*' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }",
            ],
            None,
        );
        let _ = ensure_youtube_server_running(&target_dir);
        if let (_, Some(sha)) = fetch_github_latest_version("Faustias/YT-Together") {
            let _ = fs::write(target_dir.join(".hub-commit"), sha);
        }
        emit_prog(100, "YouTube Service updated!");
        return Ok(build_hub_state(false));
    }

    let target_dir = match locate_tiktok_scroller() {
        Some((p, _)) => p,
        None => apps_dir().join("tiktok-scroller"),
    };
    fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;

    emit_prog(15, "Downloading TikTok Scroller from GitHub...");
    let target_str = target_dir.to_string_lossy().replace('\'', "''");

    // Prefer git pull if .git exists; otherwise download main.zip and overlay preserving data/ and *.lnk
    let updated_via_git = if target_dir.join(".git").exists() {
        run_hidden_cmd("git", &["pull", "--ff-only"], Some(&target_dir)).is_ok()
    } else {
        false
    };

    if !updated_via_git {
        let ps = format!(
            "$ErrorActionPreference='Stop'; \
            $tmp = Join-Path ([System.IO.Path]::GetTempPath()) ('ms-dl-' + [System.Guid]::NewGuid().ToString('N')); \
            New-Item -ItemType Directory -Force -Path $tmp | Out-Null; \
            $zip = Join-Path $tmp 'repo.zip'; \
            Invoke-WebRequest -UseBasicParsing -Uri 'https://github.com/Faustias/TikTok-Scroller/archive/refs/heads/main.zip' -OutFile $zip -TimeoutSec 60; \
            Expand-Archive -Path $zip -DestinationPath $tmp -Force; \
            $src = Get-ChildItem -Path $tmp -Directory | Select-Object -First 1; \
            Get-ChildItem -Path $src.FullName -Force | Where-Object {{ $_.Name -ne 'data' -and $_.Extension -ne '.lnk' }} | ForEach-Object {{ Copy-Item -Path $_.FullName -Destination '{0}' -Recurse -Force }}; \
            Remove-Item -Path $tmp -Recurse -Force -ErrorAction SilentlyContinue",
            target_str
        );
        run_hidden_cmd("powershell", &["-NoProfile", "-Command", &ps], None)?;
    }

    emit_prog(65, "Downloading Rust Desktop & DoomScroll PiP module...");
    let dest_exe = target_dir.join("pip-tauri").join("tt-doomscroll-pip.exe");
    let _ = fs::create_dir_all(dest_exe.parent().unwrap_or(&target_dir));
    let exe_str = dest_exe.to_string_lossy().replace('\'', "''");
    let ps_exe = format!(
        "$ErrorActionPreference='Stop'; \
        $rel = Invoke-RestMethod -Uri 'https://api.github.com/repos/Faustias/TikTok-Scroller/releases/latest' -Headers @{{ 'User-Agent' = 'MediaSource-Hub' }} -TimeoutSec 15; \
        $asset = $rel.assets | Where-Object {{ $_.name -match 'tt-doomscroll-pip.*\\.exe$' }} | Select-Object -First 1; \
        if ($asset -and $asset.browser_download_url) {{ \
          $tmp = '{0}.new'; \
          Invoke-WebRequest -UseBasicParsing -Uri $asset.browser_download_url -OutFile $tmp -TimeoutSec 60; \
          if (Test-Path '{0}.old') {{ Remove-Item -Force '{0}.old' -ErrorAction SilentlyContinue }}; \
          if (Test-Path '{0}') {{ Move-Item -Force '{0}' '{0}.old' -ErrorAction SilentlyContinue }}; \
          Move-Item -Force $tmp '{0}'; \
        }}",
        exe_str
    );
    let _ = run_hidden_cmd("powershell", &["-NoProfile", "-Command", &ps_exe], None);

    emit_prog(85, "Restarting TikTok Scroller server to apply update...");
    let _ = run_hidden_cmd(
        "powershell",
        &[
            "-NoProfile",
            "-Command",
            "Get-CimInstance Win32_Process -Filter \"Name='node.exe'\" | Where-Object { $_.CommandLine -like '*TikTokScroller*server.js*' -or $_.CommandLine -like '*tiktok-scroller*server.js*' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }",
        ],
        None,
    );
    let _ = ensure_tiktok_server_running(&target_dir);

    emit_prog(95, "Saving version metadata...");
    if let (_, Some(sha)) = fetch_github_latest_version("Faustias/TikTok-Scroller") {
        let _ = fs::write(target_dir.join(".hub-commit"), sha);
    }

    emit_prog(100, "TikTok Scroller updated & restarted!");
    Ok(build_hub_state(false))
}

#[tauri::command]
async fn launch_app(app_id: String) -> Result<LaunchResult, String> {
    tauri::async_runtime::spawn_blocking(move || launch_app_sync(app_id))
        .await
        .map_err(|e| e.to_string())?
}

fn launch_app_sync(app_id: String) -> Result<LaunchResult, String> {
    if app_id == "youtube-pip" {
        let (dir, _) = locate_youtube_service()
            .ok_or_else(|| "YouTube Service folder not found.".to_string())?;
        let url = ensure_youtube_server_running(&dir)?;
        let cfg = load_config();
        if cfg.launch_in_hub {
            return Ok(LaunchResult {
                embedded: true,
                url: Some(url),
                message: "Opened YouTube Service inside MediaSource".to_string(),
            });
        }
        let _ = Command::new("cmd.exe").args(["/C", "start", "", &url]).spawn();
        return Ok(LaunchResult {
            embedded: false,
            url: Some(url),
            message: "Opened YouTube Service in browser".to_string(),
        });
    }
    if app_id != "tiktok-scroller" {
        return Err("This module is not installed yet.".to_string());
    }
    let (dir, _) = locate_tiktok_scroller()
        .ok_or_else(|| "TikTok Scroller is not installed. Click Install first.".to_string())?;

    let cfg = load_config();
    if cfg.launch_in_hub {
        let url = ensure_tiktok_server_running(&dir)?;
        return Ok(LaunchResult {
            embedded: true,
            url: Some(url),
            message: "Opened TikTok Scroller inside MediaSource".to_string(),
        });
    }

    let vbs = dir.join("TikTokScroller.vbs");
    let bat = dir.join("Start-TikTokScroller.bat");

    if vbs.exists() {
        let mut cmd = Command::new("wscript.exe");
        cmd.arg(&vbs).current_dir(&dir);
        #[cfg(windows)]
        {
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        cmd.spawn().map_err(|e| e.to_string())?;
        return Ok(LaunchResult {
            embedded: false,
            url: None,
            message: "Launched TikTok Scroller".to_string(),
        });
    }
    if bat.exists() {
        let mut cmd = Command::new("cmd.exe");
        cmd.args(["/C", &bat.to_string_lossy()]).current_dir(&dir);
        #[cfg(windows)]
        {
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        cmd.spawn().map_err(|e| e.to_string())?;
        return Ok(LaunchResult {
            embedded: false,
            url: None,
            message: "Launched TikTok Scroller".to_string(),
        });
    }

    Err("Launcher script not found in TikTok Scroller directory.".to_string())
}

#[tauri::command]
fn uninstall_app(app_id: String) -> Result<HubState, String> {
    if app_id != "tiktok-scroller" {
        return Err("Nothing to uninstall for this module.".to_string());
    }
    let Some((dir, is_ext)) = locate_tiktok_scroller() else {
        return Ok(build_hub_state(false));
    };
    if is_ext {
        return Err(format!(
            "TikTok Scroller was auto-detected outside MediaSource/apps ({}). Delete it manually if needed.",
            dir.to_string_lossy()
        ));
    }
    fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(build_hub_state(false))
}

#[tauri::command]
fn open_app_folder(app_id: String) -> Result<(), String> {
    let dir = if app_id == "tiktok-scroller" {
        locate_tiktok_scroller()
            .map(|(p, _)| p)
            .unwrap_or_else(apps_dir)
    } else if app_id == "youtube-pip" {
        locate_youtube_service()
            .map(|(p, _)| p)
            .unwrap_or_else(apps_dir)
    } else {
        apps_dir()
    };
    Command::new("explorer.exe")
        .arg(&dir)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn install_prerequisite(tool: String) -> Result<HubState, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let pkg_id = match tool.as_str() {
            "nodejs" => "OpenJS.NodeJS.LTS",
            "ytdlp" => "yt-dlp.yt-dlp",
            _ => return Err("Unknown tool".to_string()),
        };
        let _ = run_hidden_cmd(
            "winget",
            &[
                "install",
                "--id",
                pkg_id,
                "-e",
                "--accept-package-agreements",
                "--accept-source-agreements",
            ],
            None,
        );
        let _ = check_prereqs_fresh();
        Ok(build_hub_state(false))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn tiktok_stage_show(
    window: tauri::Window,
    slot: Option<usize>,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) -> Result<(), String> {
    let idx = slot.unwrap_or(0).min(MAX_TT_SLOTS - 1);
    for i in 0..MAX_TT_SLOTS {
        if i != idx {
            if let Some(other) = window.get_webview(&format!("tiktok_stage_{}", i)) {
                let _ = other.eval("window.__ttStageHidden=true;document.querySelectorAll('video').forEach(v=>{try{v.pause();}catch{}});");
                let _ = other.hide();
            }
        }
    }
    if let Some(tt) = window.get_webview(&format!("tiktok_stage_{}", idx)) {
        if !TT_SLOT_LOADED[idx].swap(true, std::sync::atomic::Ordering::SeqCst) {
            if let Ok(u) = "https://www.tiktok.com/foryou".parse() {
                let _ = tt.navigate(u);
            }
        }
        let _ = tt.set_position(tauri::LogicalPosition::new(x, y + 38.0));
        let _ = tt.set_size(tauri::LogicalSize::new(w.max(200.0), h.max(200.0)));
        let _ = tt.eval("window.__ttStageHidden=false;");
        let _ = tt.show();
    }
    Ok(())
}

#[tauri::command]
async fn tiktok_stage_hide(window: tauri::Window, slot: Option<usize>) -> Result<(), String> {
    let range = match slot {
        Some(i) => i.min(MAX_TT_SLOTS - 1)..(i.min(MAX_TT_SLOTS - 1) + 1),
        None => 0..MAX_TT_SLOTS,
    };
    for i in range {
        if let Some(tt) = window.get_webview(&format!("tiktok_stage_{}", i)) {
            let _ = tt.eval("window.__ttStageHidden=true;document.querySelectorAll('video').forEach(v=>{try{v.pause();}catch{}});");
            let _ = tt.hide();
        }
    }
    Ok(())
}

#[tauri::command]
async fn tiktok_stage_unload(window: tauri::Window, slot: Option<usize>) -> Result<(), String> {
    let idx = slot.unwrap_or(0).min(MAX_TT_SLOTS - 1);
    TT_SLOT_LOADED[idx].store(false, std::sync::atomic::Ordering::SeqCst);
    if let Some(tt) = window.get_webview(&format!("tiktok_stage_{}", idx)) {
        let _ = tt.eval("window.__ttStageHidden=true;document.querySelectorAll('video').forEach(v=>{try{v.pause();}catch{}});");
        let _ = tt.hide();
        if let Ok(u) = "about:blank".parse() {
            let _ = tt.navigate(u);
        }
    }
    Ok(())
}

#[tauri::command]
async fn tiktok_stage_pip(window: tauri::Window, slot: Option<usize>) -> Result<(), String> {
    let idx = slot.unwrap_or(0).min(MAX_TT_SLOTS - 1);
    if let Some(tt) = window.get_webview(&format!("tiktok_stage_{}", idx)) {
        let js = "(()=>{const u=/\\/video\\/\\d+/i.test(location.href)?location.href:'https://www.tiktok.com/foryou';document.querySelectorAll('video').forEach(v=>{try{v.pause();}catch{}});fetch('http://127.0.0.1:47832/api/doomscroll/config',{method:'PATCH',headers:{'Content-Type':'application/json'},body:JSON.stringify({source:'tiktok-live'})}).then(()=>fetch('http://127.0.0.1:47832/api/doomscroll/launch-tauri',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({targetUrl:u})})).catch(()=>{});})();";
        let _ = tt.eval(js);
    }
    Ok(())
}

#[tauri::command]
async fn youtube_stage_show(
    window: tauri::Window,
    slot: Option<usize>,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
) -> Result<(), String> {
    if YT_BORDERLESS_FS.load(std::sync::atomic::Ordering::SeqCst) {
        return Ok(());
    }
    let idx = slot.unwrap_or(0).min(MAX_YT_SLOTS - 1);
    ACTIVE_YT_SLOT.store(idx, std::sync::atomic::Ordering::SeqCst);
    for i in 0..MAX_YT_SLOTS {
        if i != idx {
            if let Some(other) = window.get_webview(&format!("youtube_stage_{}", i)) {
                let _ = other.eval("window.__ytStageHidden=true;document.querySelectorAll('video').forEach(v=>{try{v.pause();}catch{}});");
                let _ = other.hide();
            }
        }
    }
    if let Some(yt) = window.get_webview(&format!("youtube_stage_{}", idx)) {
        if !YT_SLOT_LOADED[idx].swap(true, std::sync::atomic::Ordering::SeqCst) {
            if let Ok(u) = "https://www.youtube.com/".parse() {
                let _ = yt.navigate(u);
            }
        }
        let _ = yt.set_position(tauri::LogicalPosition::new(x, y + 38.0));
        let _ = yt.set_size(tauri::LogicalSize::new(w.max(200.0), h.max(200.0)));
        let _ = yt.eval("window.__ytStageHidden=false;window.__ytForcePushState?.();");
        let _ = yt.show();
    }
    Ok(())
}

#[tauri::command]
async fn youtube_stage_launch_pip(window: tauri::Window, slot: Option<usize>) -> Result<(), String> {
    let idx = slot.unwrap_or_else(|| ACTIVE_YT_SLOT.load(std::sync::atomic::Ordering::SeqCst)).min(MAX_YT_SLOTS - 1);
    if let Some(yt) = window.get_webview(&format!("youtube_stage_{}", idx)) {
        let _ = yt.eval("window.__ytLaunchPipNow?.();");
    }
    Ok(())
}

#[tauri::command]
async fn youtube_stage_hide(window: tauri::Window, slot: Option<usize>) -> Result<(), String> {
    let range = match slot {
        Some(i) => i.min(MAX_YT_SLOTS - 1)..(i.min(MAX_YT_SLOTS - 1) + 1),
        None => 0..MAX_YT_SLOTS,
    };
    for i in range {
        if let Some(yt) = window.get_webview(&format!("youtube_stage_{}", i)) {
            let _ = yt.eval("window.__ytStageHidden=true;document.querySelectorAll('video').forEach(v=>{try{v.pause();}catch{}});");
            let _ = yt.hide();
        }
    }
    Ok(())
}

#[tauri::command]
async fn youtube_stage_unload(window: tauri::Window, slot: Option<usize>) -> Result<(), String> {
    let idx = slot.unwrap_or(0).min(MAX_YT_SLOTS - 1);
    YT_SLOT_LOADED[idx].store(false, std::sync::atomic::Ordering::SeqCst);
    if ACTIVE_YT_SLOT.load(std::sync::atomic::Ordering::SeqCst) == idx {
        YT_BORDERLESS_FS.store(false, std::sync::atomic::Ordering::SeqCst);
    }
    if let Some(yt) = window.get_webview(&format!("youtube_stage_{}", idx)) {
        let _ = yt.eval("window.__ytStageHidden=true;document.querySelectorAll('video').forEach(v=>{try{v.pause();v.muted=true;v.removeAttribute('src');v.load();}catch{}});");
        let _ = yt.hide();
        if let Ok(u) = "about:blank".parse() {
            let _ = yt.navigate(u);
        }
    }
    Ok(())
}

static SAVED_FS_BOUNDS: Mutex<Option<(bool, i32, i32, u32, u32)>> = Mutex::new(None);
static YT_BORDERLESS_FS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[tauri::command]
async fn youtube_stage_fullscreen(window: tauri::Window, enabled: bool) -> Result<(), String> {
    // Use Borderless Windowed Fullscreen (instead of DWM Exclusive set_fullscreen) so WebView2 NEVER freezes
    // and never set always_on_top so the user can freely minimize / Alt+Tab / Win+D!
    YT_BORDERLESS_FS.store(enabled, std::sync::atomic::Ordering::SeqCst);
    if enabled {
        let was_max = window.is_maximized().unwrap_or(false);
        if let (Ok(pos), Ok(size)) = (window.outer_position(), window.outer_size()) {
            if let Ok(mut g) = SAVED_FS_BOUNDS.lock() {
                if g.is_none() {
                    *g = Some((was_max, pos.x, pos.y, size.width, size.height));
                }
            }
        }
        if was_max {
            let _ = window.unmaximize();
        }
        let _ = window.set_always_on_top(false);
        if let Ok(Some(mon)) = window.current_monitor() {
            let mp = *mon.position();
            let ms = *mon.size();
            let _ = window.set_position(tauri::PhysicalPosition::new(mp.x, mp.y));
            let _ = window.set_size(tauri::PhysicalSize::new(ms.width, ms.height));
            let active_yt_label = format!("youtube_stage_{}", ACTIVE_YT_SLOT.load(std::sync::atomic::Ordering::SeqCst));
            if let Some(yt) = window.get_webview(&active_yt_label) {
                let _ = yt.set_position(tauri::PhysicalPosition::new(0, 0));
                let _ = yt.set_size(tauri::PhysicalSize::new(ms.width, ms.height));
                let _ = yt.show();
            }
        }
    } else {
        let _ = window.set_always_on_top(false);
        if let Ok(mut g) = SAVED_FS_BOUNDS.lock() {
            if let Some((was_max, x, y, w, h)) = g.take() {
                if was_max {
                    let _ = window.maximize();
                } else {
                    let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
                    let _ = window.set_size(tauri::PhysicalSize::new(w, h));
                }
            }
        }
    }
    Ok(())
}

#[tauri::command]
async fn youtube_stage_focus(window: tauri::Window) -> Result<(), String> {
    let _ = window.unminimize();
    let _ = window.set_focus();
    Ok(())
}

#[tauri::command]
fn win_drag(window: tauri::Window) {
    let _ = window.start_dragging();
}

#[tauri::command]
fn win_minimize(window: tauri::Window) {
    let _ = window.minimize();
}

#[tauri::command]
fn win_toggle_maximize(window: tauri::Window) {
    if window.is_maximized().unwrap_or(false) {
        let _ = window.unmaximize();
    } else {
        let _ = window.maximize();
    }
}

#[tauri::command]
fn win_close(window: tauri::Window) {
    let _ = window.close();
    std::process::exit(0);
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_hub_state,
            check_all_updates,
            self_update_hub,
            set_onboarding_done,
            set_launch_in_hub,
            set_auto_launch_app,
            install_or_update_app,
            launch_app,
            uninstall_app,
            open_app_folder,
            install_prerequisite,
            tiktok_stage_show,
            tiktok_stage_hide,
            tiktok_stage_unload,
            tiktok_stage_pip,
            youtube_stage_show,
            youtube_stage_hide,
            youtube_stage_unload,
            youtube_stage_launch_pip,
            youtube_stage_fullscreen,
            youtube_stage_focus,
            win_drag,
            win_minimize,
            win_toggle_maximize,
            win_close,
        ])
        .setup(|app| {
            let window = tauri::window::WindowBuilder::new(app, "main")
                .title("MediaSource")
                .inner_size(1200.0, 780.0)
                .min_inner_size(820.0, 560.0)
                .decorations(false)
                .resizable(true)
                .shadow(true)
                .center()
                .build()?;

            // Share the exact same WebView2 data_directory across BOTH child webviews in this window
            // Respect multi-account active profileName from TikTokScroller/data/store.json when present
            let shared_profile: Option<PathBuf> = locate_tiktok_scroller()
                .map(|(dir, _)| {
                    let mut folder = "tauri-webview-profile".to_string();
                    if let Ok(raw) = fs::read_to_string(dir.join("data").join("store.json")) {
                        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                            let active_id = val.get("activeAccountId").and_then(|v| v.as_str()).unwrap_or("default");
                            if let Some(arr) = val.get("tiktokAccounts").and_then(|v| v.as_array()) {
                                if let Some(found) = arr.iter().find(|a| a.get("id").and_then(|v| v.as_str()) == Some(active_id)) {
                                    if let Some(pf) = found.get("profileName").and_then(|v| v.as_str()) {
                                        if !pf.is_empty() && !pf.contains("..") && !pf.contains('/') && !pf.contains('\\') {
                                            folder = pf.to_string();
                                        }
                                    }
                                }
                            }
                        }
                    }
                    let prof = dir.join("data").join(folder);
                    let _ = fs::create_dir_all(&prof);
                    prof
                });

            const WV_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --disable-background-networking --disable-component-update --disable-extensions";
            let mut ui_builder = tauri::webview::WebviewBuilder::new(
                "main_ui",
                WebviewUrl::App("index.html".into()),
            )
            .additional_browser_args(WV_ARGS);
            if let Some(ref prof) = shared_profile {
                ui_builder = ui_builder.data_directory(prof.clone());
            }
            let ui_wv = window.add_child(
                ui_builder,
                tauri::LogicalPosition::new(0.0, 0.0),
                tauri::LogicalSize::new(1200.0, 780.0),
            )?;

            // Pre-create hidden tiktok_stage on about:blank (0 MB RAM & <5ms startup; lazy-navigates on first open!)
            let blank_url: tauri::Url = "about:blank".parse().unwrap();
            let tt_init_script = r#"(()=>{
if(location.href==='about:blank'||window.__msTtInit)return;window.__msTtInit=true;
const API='http://127.0.0.1:47832';
const __injTtCss=()=>{const p=document.head||document.documentElement;if(!p||document.getElementById('__ms-tt-css'))return;const s=document.createElement('style');s.id='__ms-tt-css';s.textContent='html,body{margin:0!important;padding:0!important;background:#0b0c10!important;scrollbar-width:none!important}::-webkit-scrollbar{display:none!important}[class*="DownloadApp"],[class*="GetApp"],[class*="Promo"],[class*="BottomBanner"]{display:none!important}';p.appendChild(s);};
if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',__injTtCss,{once:true});else __injTtCss();setInterval(__injTtCss,4000);
const feedItems=[];
const origFetch=window.fetch;
if(typeof origFetch==='function'){window.fetch=function(...args){const p=origFetch.apply(this,args);try{const u=typeof args[0]==='string'?args[0]:(args[0]?.url||'');if(/\/api\/(recommend|post|favorite|related)\/item_list/i.test(u)){p.then(r=>r.clone().json()).then(j=>{const arr=j?.itemList||j?.items||[];for(const it of arr){const id=String(it?.id||it?.aweme_id||'');if(/^[678]\d{17,19}$/.test(id)){feedItems.push({id,author:String(it?.author?.uniqueId||'').toLowerCase(),desc:String(it?.desc||'').trim().slice(0,80).toLowerCase()});if(feedItems.length>200)feedItems.shift();}}}).catch(()=>{});}}catch{}return p;};}
let lastUrl='',lastPaused=null,lastPushAt=0,lastCmdId=0,suppressUntil=0;
if(typeof window.__ttStageHidden==='undefined')window.__ttStageHidden=false;
const findActiveVideo=()=>{const vids=Array.from(document.querySelectorAll('video'));let best=null,bestScore=-1e9;const midY=window.innerHeight/2;for(const v of vids){const r=v.getBoundingClientRect();if(r.height<80||r.width<80)continue;if(r.bottom<window.innerHeight*0.15||r.top>window.innerHeight*0.85)continue;const dist=Math.abs((r.top+r.bottom)/2-midY);const score=(v.paused?0:400)-dist;if(score>bestScore){bestScore=score;best=v;}}return best;};
const findIdInFiber=(startNode)=>{try{let node=startNode,rk=null;for(let up=0;up<12&&node&&!rk;up++){rk=Object.keys(node).find(k=>k.startsWith('__reactFiber'));if(!rk)node=node.parentElement;}if(!rk||!node)return null;const scanObj=(obj,d)=>{if(!obj||typeof obj!=='object'||d>2)return null;for(const[k,val]of Object.entries(obj)){if(typeof val==='string'||typeof val==='number'){const s=String(val);if(/^[678]\d{17,19}$/.test(s)&&/id$/i.test(k)){return{id:s,author:String(obj.author?.uniqueId||obj.authorName||obj.uniqueId||'')};}}else if(val&&typeof val==='object'&&d<2&&!Array.isArray(val)&&!(val instanceof Node)&&k!=='children'&&k!=='_owner'&&k!=='return'&&k!=='child'&&k!=='sibling'){const sub=scanObj(val,d+1);if(sub)return sub;}}return null;};let f=node[rk];for(let i=0;i<35&&f;i++,f=f.return){const hit=scanObj(f.memoizedProps,0);if(hit)return hit;}}catch{}return null;};
const extractInfo=(v)=>{if(v&&v.currentSrc&&v.__ttCachedSrc===v.currentSrc&&v.__ttCachedInfo&&v.__ttCachedInfo.url)return v.__ttCachedInfo;const box=v?(v.closest('[data-e2e="recommend-list-item-container"], article, [class*="DivItemContainer"]')||document):document;let url=/\/(video|photo)\/\d+/i.test(location.href)?location.href.split('?')[0]:'';if(!url){const a=box.querySelector('a[href*="/video/"], a[href*="/photo/"]');if(a&&a.href)url=a.href.split('?')[0];}let author='';const authorEl=box.querySelector('[data-e2e="video-author-uniqueid"], a[href^="/@"]');if(authorEl){const href=authorEl.getAttribute('href')||'';const m=href.match(/^\/@([^/?#]+)/);author=m?m[1]:(authorEl.textContent||'').trim().replace(/^@/,'');}const title=(box.querySelector('[data-e2e="video-desc"]')?.textContent||'').trim().slice(0,200);if(!url){let vidId='';const idRe=/(?:^|[^\d])([678]\d{17,19})(?:[^\d]|$)/;let cur=v;for(let i=0;i<16&&cur&&!vidId;i++){const idAttr=(cur.id||'')+' '+(cur.getAttribute?.('data-e2e-vid')||'')+' '+(cur.getAttribute?.('data-item-id')||'');const m=idAttr.match(idRe);if(m)vidId=m[1];cur=cur.parentElement;}if(!vidId){const xg=box.querySelector('[id*="xgwrapper"], [id*="video"], [data-e2e-vid]');const m=((xg?.id||'')+' '+(xg?.getAttribute?.('data-e2e-vid')||'')).match(idRe);if(m)vidId=m[1];}if(!vidId){const ff=(v&&findIdInFiber(v))||(box!==document&&findIdInFiber(box));if(ff&&ff.id){vidId=ff.id;if(!author&&ff.author)author=ff.author;}}if(!vidId&&feedItems.length>0&&(author||title)){const aLow=author.toLowerCase();const tLow=title.slice(0,40).toLowerCase();const hit=feedItems.find(it=>(aLow&&it.author===aLow&&(!tLow||it.desc.includes(tLow.slice(0,18))))||(tLow.length>12&&it.desc.includes(tLow)));if(hit)vidId=hit.id;}if(vidId)url='https://www.tiktok.com/@'+(author||'i')+'/video/'+vidId;}const res={url,author,title};if(v&&url&&v.currentSrc){v.__ttCachedSrc=v.currentSrc;v.__ttCachedInfo=res;}return res;};
document.addEventListener('visibilitychange',()=>{if(document.visibilityState!=='visible')return;const v=findActiveVideo();if(!v||v.paused)return;v.style.transform='translateZ(0.01px)';requestAnimationFrame(()=>{v.style.transform='';});const bf=v.getVideoPlaybackQuality?.()?.totalVideoFrames??-1;setTimeout(()=>{if(document.visibilityState!=='visible'||v.paused)return;const af=v.getVideoPlaybackQuality?.()?.totalVideoFrames??-1;if(bf>=0&&af===bf){try{const t=v.currentTime;v.pause();v.currentTime=Math.max(0,t-0.02);v.play().catch(()=>{});}catch{}}},450);});
setInterval(()=>{if(window.__ttStageHidden||document.visibilityState!=='visible')return;const v=findActiveVideo();if(!v)return;const info=extractInfo(v);if(!info.url)return;const now=Date.now();const changed=info.url!==lastUrl||(now>=suppressUntil&&Boolean(v.paused)!==lastPaused);if(changed||now-lastPushAt>=1100){lastUrl=info.url;lastPaused=Boolean(v.paused);lastPushAt=now;const upcoming=[];try{const cm=info.url.match(/\/(?:video|photo)\/(\d+)/i);const cid=cm?cm[1]:'';if(cid&&feedItems.length>0){const fi=feedItems.findIndex(it=>it.id===cid);if(fi>=0){for(let k=1;k<=3&&fi+k<feedItems.length;k++){const nxt=feedItems[fi+k];upcoming.push('https://www.tiktok.com/@'+(nxt.author||'i')+'/video/'+nxt.id);}}}}catch{}fetch(API+'/api/together/tiktok-live-state',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({url:info.url,author:info.author,title:info.title,paused:Boolean(v.paused),currentTime:Number.isFinite(v.currentTime)?v.currentTime:0,upcoming})}).catch(()=>{});}},750);
setInterval(()=>{if(window.__ttStageHidden||document.visibilityState!=='visible')return;fetch(API+'/api/together/tiktok-live-cmd?since='+lastCmdId).then(r=>r.ok?r.json():null).then(d=>{if(!d||!Array.isArray(d.commands)||d.commands.length===0)return;lastCmdId=d.latestId||lastCmdId;for(const c of d.commands){if(c.cmd==='playback'){const v=findActiveVideo();if(!v)continue;suppressUntil=Date.now()+900;if(typeof c.currentTime==='number'&&Number.isFinite(c.currentTime)&&(c.seek||Math.abs(v.currentTime-c.currentTime)>0.45)){try{v.currentTime=c.currentTime;}catch{}}if(c.paused){try{v.pause();}catch{}lastPaused=true;}else{try{v.play().catch(()=>{});}catch{}lastPaused=false;}}else if(c.cmd==='step'){const key=c.delta>0?'ArrowDown':'ArrowUp';const code=c.delta>0?40:38;document.dispatchEvent(new KeyboardEvent('keydown',{key,code:key,keyCode:code,which:code,bubbles:true}));}else if(c.cmd==='reaction'&&c.emoji){if(!document.getElementById('__tt-tg-react-css')){const st=document.createElement('style');st.id='__tt-tg-react-css';st.textContent='@keyframes __ttTgFly{0%{opacity:0;transform:translate(0,14px) scale(0.5)}16%{opacity:1;transform:translate(calc(var(--d,0px)*0.25),-36px) scale(1.15)}80%{opacity:1}100%{opacity:0;transform:translate(var(--d,0px),-300px) scale(0.95)}}';(document.head||document.documentElement).appendChild(st);}const el=document.createElement('div');const lp=18+Math.random()*64;const dr=Math.round((Math.random()-0.5)*80);el.style.cssText='position:fixed;bottom:92px;left:'+lp+'%;z-index:2147483647;pointer-events:none;display:flex;flex-direction:column;align-items:center;gap:2px;--d:'+dr+'px;animation:__ttTgFly 2.2s cubic-bezier(0.16,1,0.3,1) forwards;';const em=document.createElement('span');em.style.cssText='font-size:36px;filter:drop-shadow(0 4px 12px rgba(0,0,0,0.75));';em.textContent=String(c.emoji);const who=document.createElement('span');who.style.cssText='font-size:11px;font-weight:700;color:#fff;background:rgba(11,12,16,0.78);padding:2px 8px;border-radius:999px;font-family:Segoe UI,sans-serif;white-space:nowrap;';who.textContent=String(c.senderName||'');el.append(em,who);(document.body||document.documentElement).appendChild(el);setTimeout(()=>el.remove(),2250);}}}).catch(()=>{});},500);
})();"#;
            for slot in 0..MAX_TT_SLOTS {
                let mut tt_builder = tauri::webview::WebviewBuilder::new(
                    format!("tiktok_stage_{}", slot),
                    WebviewUrl::External(blank_url.clone()),
                )
                .additional_browser_args(WV_ARGS)
                .initialization_script(tt_init_script);
                if let Some(ref prof) = shared_profile {
                    tt_builder = tt_builder.data_directory(prof.clone());
                }
                if let Ok(tt_wv) = window.add_child(
                    tt_builder,
                    tauri::LogicalPosition::new(340.0, 120.0),
                    tauri::LogicalSize::new(820.0, 620.0),
                ) {
                    let _ = tt_wv.hide();
                }
            }

            // Pre-create hidden youtube_stage on about:blank (0 MB RAM & <5ms startup; lazy-navigates on first open!)
            let yt_init_script = r#"(()=>{
if(location.href==='about:blank'||window.__msYtInit)return;window.__msYtInit=true;
const API='http://127.0.0.1:47842';
if(typeof window.__ytStageHidden==='undefined')window.__ytStageHidden=false;
let __ytAdblockOn=true,__wasAd=false,__preAdMuted=false;
const __syncAb=()=>fetch(API+'/api/pip/state').then(r=>r.ok?r.json():null).then(s=>{if(s&&s.config){__ytAdblockOn=s.config.adblock!==false;document.documentElement.classList.toggle('__yt-ab-off',!__ytAdblockOn);}}).catch(()=>{});
__syncAb();setInterval(__syncAb,5000);
const __stripAds=(o)=>{if(!o||typeof o!=='object')return o;try{if('adPlacements'in o)o.adPlacements=[];if('playerAds'in o)o.playerAds=[];if('adSlots'in o)o.adSlots=[];delete o.adBreakHeartbeatParams;delete o.adBreakParams;if(o.auxiliaryUi?.messageRenderers?.enforcementMessageViewModel)delete o.auxiliaryUi.messageRenderers.enforcementMessageViewModel;if(o.playerResponse&&typeof o.playerResponse==='object')__stripAds(o.playerResponse);}catch{}return o;};
try{let __ipr=window.ytInitialPlayerResponse?__stripAds(window.ytInitialPlayerResponse):undefined;Object.defineProperty(window,'ytInitialPlayerResponse',{configurable:true,get(){return __ipr;},set(v){__ipr=__ytAdblockOn?__stripAds(v):v;}});}catch{}
const __ojp=JSON.parse;JSON.parse=function(t,r){const res=__ojp.call(this,t,r);try{if(__ytAdblockOn&&res&&typeof res==='object'&&(res.adPlacements||res.playerAds||res.adSlots||res.adBreakParams||res.playerResponse?.adPlacements))__stripAds(res);}catch{}return res;};
try{const __orj=Response.prototype.json;Response.prototype.json=async function(){const d=await __orj.call(this);try{if(__ytAdblockOn&&d&&typeof d==='object'&&(d.adPlacements||d.playerAds||d.adSlots||d.adBreakParams||d.playerResponse?.adPlacements))__stripAds(d);}catch{}return d;};}catch{}
const __isAdUrl=(u)=>/doubleclick\.net|googlesyndication\.com|googleadservices\.com|googleads\.|\/pagead\/|\/api\/stats\/ads|\/ptracking|\/get_midroll_info|\/youtubei\/v1\/log_event|play\.google\.com\/log/i.test(String(u||''));
try{const __xo=XMLHttpRequest.prototype.open,__xs=XMLHttpRequest.prototype.send;XMLHttpRequest.prototype.open=function(m,u,...rest){this.__abBlk=__ytAdblockOn&&__isAdUrl(u);if(this.__abBlk)return;return __xo.call(this,m,u,...rest);};XMLHttpRequest.prototype.send=function(b){if(this.__abBlk){try{Object.defineProperty(this,'readyState',{value:4,configurable:true});Object.defineProperty(this,'status',{value:200,configurable:true});Object.defineProperty(this,'responseText',{value:'{}',configurable:true});if(typeof this.onload==='function')this.onload();if(typeof this.onreadystatechange==='function')this.onreadystatechange();}catch{}return;}return __xs.call(this,b);};}catch{}
try{const __sb=navigator.sendBeacon?.bind(navigator);if(__sb)navigator.sendBeacon=(u,d)=>__ytAdblockOn&&__isAdUrl(u)?true:__sb(u,d);}catch{}
const __injYtCss=()=>{const p=document.head||document.documentElement;if(!p||document.getElementById('__ms-yt-ab-css'))return;const s=document.createElement('style');s.id='__ms-yt-ab-css';s.textContent='html:not(.__yt-ab-off) ytd-rich-item-renderer:has(ytd-ad-slot-renderer),html:not(.__yt-ab-off) ytd-rich-item-renderer:has(ytd-in-feed-ad-layout-renderer),html:not(.__yt-ab-off) ytd-ad-slot-renderer,html:not(.__yt-ab-off) ytd-in-feed-ad-layout-renderer,html:not(.__yt-ab-off) ytd-banner-promo-renderer,html:not(.__yt-ab-off) ytd-promoted-sparkles-web-renderer,html:not(.__yt-ab-off) ytd-display-ad-renderer,html:not(.__yt-ab-off) ytd-companion-slot-renderer,html:not(.__yt-ab-off) #masthead-ad,html:not(.__yt-ab-off) .ytp-ad-overlay-container,html:not(.__yt-ab-off) .ytp-ad-message-container,html:not(.__yt-ab-off) ytd-enforcement-message-view-model,html:not(.__yt-ab-off) tp-yt-paper-dialog:has(ytd-enforcement-message-view-model){display:none!important;}';p.appendChild(s);};
if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',__injYtCss,{once:true});else __injYtCss();setInterval(__injYtCss,4000);
const __of=window.fetch;if(typeof __of==='function'){window.fetch=async function(...args){const u=typeof args[0]==='string'?args[0]:(args[0]?.url||'');if(__ytAdblockOn&&__isAdUrl(u))return new Response('{}',{status:200,headers:{'Content-Type':'application/json'}});const resp=await __of.apply(this,args);try{if(__ytAdblockOn&&/\/youtubei\/v1\/(player|next)\b/i.test(u)){const txt=await resp.clone().text();if(txt&&(txt.includes('adPlacements')||txt.includes('playerAds')||txt.includes('adSlots')||txt.includes('adBreakParams'))){const j=__stripAds(__ojp(txt));return new Response(JSON.stringify(j),{status:resp.status,statusText:resp.statusText,headers:resp.headers});}}}catch{}return resp;};}
setInterval(()=>{if(!__ytAdblockOn||window.__ytStageHidden||document.hidden)return;if(!/\/(watch|shorts|live)\b/.test(location.pathname))return;const p=document.querySelector('.html5-video-player');const v=document.querySelector('video.html5-main-video')||document.querySelector('video');const isAd=Boolean(p&&(p.classList.contains('ad-showing')||p.classList.contains('ad-interrupting')));if(isAd){if(!__wasAd&&v){__wasAd=true;__preAdMuted=v.muted;}const sk=document.querySelector('.ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-ad-skip-button-slot button,button[id^="skip-button"],button[class*="skip-ad"]');if(sk){try{sk.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}));sk.dispatchEvent(new PointerEvent('pointerup',{bubbles:true}));sk.click();}catch{}}if(v){try{v.muted=true;v.playbackRate=16;if(Number.isFinite(v.duration)&&v.duration>0&&v.currentTime<v.duration)v.currentTime=v.duration;}catch{}}}else if(__wasAd){__wasAd=false;if(v){try{v.muted=__preAdMuted;v.playbackRate=1;if(v.paused)v.play().catch(()=>{});}catch{}}}},150);
// True monitor Fullscreen bridge
document.addEventListener('fullscreenchange',()=>{fetch(API+'/api/yt/fullscreen',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({fullscreen:Boolean(document.fullscreenElement)})}).catch(()=>{});});
// Hover-only "+ Queue" floating button (z-index above YouTube inline mini-preview so it NEVER disappears on hover!)
let __qBtn=null,__qTargetHref='',__qTargetTitle='',__qHideTimer=null;
const __ensureQBtn=()=>{if(__qBtn)return __qBtn;__qBtn=document.createElement('button');__qBtn.type='button';__qBtn.id='__ms-float-q';__qBtn.textContent='+ Queue';__qBtn.style.cssText='position:fixed;z-index:2147483645;display:none;padding:5px 10px;border-radius:8px;border:1px solid rgba(255,255,255,0.32);background:rgba(12,14,20,0.9);backdrop-filter:blur(8px);color:#fff;font:700 11.5px/1 Segoe UI,sans-serif;cursor:pointer;box-shadow:0 4px 14px rgba(0,0,0,0.55);transition:background 0.12s,transform 0.12s;';__qBtn.onmouseenter=()=>{clearTimeout(__qHideTimer);__qBtn.style.background='#ff0033';};__qBtn.onmouseleave=()=>{__qBtn.style.background='rgba(12,14,20,0.9)';__qHideTimer=setTimeout(()=>{__qBtn.style.display='none';},250);};__qBtn.onclick=(e)=>{e.preventDefault();e.stopPropagation();if(!__qTargetHref)return;fetch(API+'/api/queue',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({url:__qTargetHref,title:__qTargetTitle})}).then(()=>{__qBtn.textContent='✓ Added';setTimeout(()=>{__qBtn.textContent='+ Queue';},1300);}).catch(()=>{});};(document.body||document.documentElement).appendChild(__qBtn);return __qBtn;};
document.addEventListener('mousemove',(ev)=>{if(window.__ytStageHidden)return;const btn=__ensureQBtn();if(ev.target===btn)return;const el=ev.target;const preview=el?.closest?.('ytd-video-preview,#video-preview-container');const card=el?.closest?.('ytd-rich-item-renderer,ytd-video-renderer,ytd-compact-video-renderer,ytd-grid-video-renderer,yt-lockup-view-model');const host=preview||card;if(!host){clearTimeout(__qHideTimer);__qHideTimer=setTimeout(()=>{if(!btn.matches(':hover'))btn.style.display='none';},180);return;}const link=host.querySelector('a[href*="/watch?v="],a[href*="/shorts/"]');if(!link||!link.href)return;const box=(preview||card?.querySelector('ytd-thumbnail,yt-thumbnail-view-model,a#thumbnail')||host).getBoundingClientRect();if(box.width<80||box.height<50)return;clearTimeout(__qHideTimer);__qTargetHref=link.href;__qTargetTitle=(card?.querySelector('#video-title,.yt-lockup-metadata-view-model-wiz__title')?.textContent||link.getAttribute('title')||'').trim();btn.style.top=Math.max(6,Math.round(box.top+8))+'px';btn.style.left=Math.max(6,Math.round(box.right-82))+'px';btn.style.display='block';},true);
let lastVid='',lastPaused=null,lastPush=0,lastCmdId=0,suppressUntil=0,boundMainVid=null,inPipMirror=false,prePipMuted=false;
const getVidId=()=>{try{const u=new URL(location.href);const v=u.searchParams.get('v');if(v)return v;const m=u.pathname.match(/\/(?:shorts|live|embed)\/([A-Za-z0-9_-]{11})/);return m?m[1]:'';}catch{return '';}};
const showPipBadge=(on)=>{let b=document.getElementById('__ms-pip-badge');if(!on){if(b)b.remove();return;}if(b)return;b=document.createElement('div');b.id='__ms-pip-badge';b.style.cssText='position:fixed;top:64px;right:20px;z-index:2147483644;display:flex;align-items:center;gap:8px;padding:7px 12px;border-radius:999px;background:rgba(14,16,24,0.9);border:1px solid rgba(255,0,51,0.55);color:#fff;font:600 12px/1 Segoe UI,sans-serif;box-shadow:0 6px 20px rgba(0,0,0,0.5);';const sp=document.createElement('span');sp.textContent='📺 Playing in PiP';const rb=document.createElement('button');rb.type='button';rb.textContent='↩ Return here';rb.style.cssText='border:none;border-radius:6px;padding:4px 8px;background:#ff0033;color:#fff;font:700 11px Segoe UI,sans-serif;cursor:pointer;';rb.onclick=()=>{const v=document.querySelector('video.html5-main-video')||document.querySelector('video');fetch(API+'/api/pip/command',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({command:'return_to_app',videoId:getVidId(),currentTime:v?v.currentTime:0})});};b.append(sp,rb);(document.body||document.documentElement).appendChild(b);};
const pushMainState=(extra={})=>{const vid=getVidId();const v=document.querySelector('video.html5-main-video')||document.querySelector('video');if(!vid||!v)return;lastVid=vid;lastPaused=Boolean(v.paused);lastPush=Date.now();const title=(document.querySelector('h1.ytd-watch-metadata')?.textContent||document.title.replace(/ - YouTube$/i,'')).trim().slice(0,180);fetch(API+'/api/yt/live-state',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({videoId:vid,title,paused:Boolean(v.paused),currentTime:v.currentTime||0,duration:v.duration||0,source:'youtube-stage',...extra})}).catch(()=>{});};
window.__ytForcePushState=()=>{const vid=getVidId();if(!vid){lastVid='';lastPaused=null;fetch(API+'/api/yt/live-state',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({videoId:'',source:'youtube-stage'})}).catch(()=>{});return;}pushMainState();};
window.__ytLaunchPipNow=()=>{const vid=getVidId();const v=document.querySelector('video.html5-main-video')||document.querySelector('video');const t=(vid&&v&&Number.isFinite(v.currentTime))?v.currentTime:0;if(vid&&v){try{v.pause();}catch{}lastPaused=true;}fetch(API+'/api/pip/launch',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({videoId:vid||'',currentTime:t,explicit:true})}).catch(()=>{});};
const applyPendingTg=(v,vid)=>{try{const raw=sessionStorage.getItem('__ytTgPending');if(!raw)return;const p=JSON.parse(raw);if(!p||p.videoId!==vid||Date.now()-(p.ts||0)>12000){sessionStorage.removeItem('__ytTgPending');return;}sessionStorage.removeItem('__ytTgPending');suppressUntil=Date.now()+2000;if(typeof p.currentTime==='number'&&p.currentTime>1&&Math.abs((v.currentTime||0)-p.currentTime)>1.5)v.currentTime=p.currentTime;if(p.paused){v.pause();lastPaused=true;}else{v.play().catch(()=>{});lastPaused=false;}}catch{}};
setInterval(()=>{if(window.__ytStageHidden||document.visibilityState!=='visible')return;const vid=getVidId();if(!vid){if(lastVid){lastVid='';lastPaused=null;showPipBadge(false);inPipMirror=false;fetch(API+'/api/yt/live-state',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({videoId:'',source:'youtube-stage'})}).catch(()=>{});}return;}const v=document.querySelector('video.html5-main-video')||document.querySelector('video');if(!v)return;applyPendingTg(v,vid);if(boundMainVid!==v){boundMainVid=v;v.addEventListener('seeked',()=>{if(Date.now()>=suppressUntil)pushMainState({seek:true});});v.addEventListener('pause',()=>{if(Date.now()>=suppressUntil)pushMainState({pauseChanged:true});});v.addEventListener('play',()=>{if(Date.now()>=suppressUntil)pushMainState({pauseChanged:true});});v.addEventListener('ended',()=>{if(Date.now()>=suppressUntil)pushMainState({ended:true});});}const now=Date.now();const pauseChanged=now>=suppressUntil&&lastPaused!==null&&Boolean(v.paused)!==lastPaused;if(vid!==lastVid||pauseChanged||now-lastPush>=1100){pushMainState({pauseChanged});}},700);
setInterval(()=>{if(window.__ytStageHidden||document.visibilityState!=='visible')return;fetch(API+'/api/yt/live-cmd?since='+lastCmdId).then(r=>r.ok?r.json():null).then(d=>{if(!d||!Array.isArray(d.commands)||d.commands.length===0)return;lastCmdId=d.latestId||lastCmdId;for(const c of d.commands){if(c.target&&c.target!=='all'&&c.target!=='youtube-stage')continue;const v=document.querySelector('video.html5-main-video')||document.querySelector('video');if(c.cmd==='enter_pip_mode'){inPipMirror=true;suppressUntil=Date.now()+1200;if(v){try{v.pause();}catch{}lastPaused=true;}showPipBadge(true);}else if(c.cmd==='exit_pip_mode'){inPipMirror=false;showPipBadge(false);}else if(c.cmd==='pause_main'){if(v){try{v.pause();}catch{}lastPaused=true;}}else if(c.cmd==='resume_main'){inPipMirror=false;showPipBadge(false);suppressUntil=Date.now()+1800;if(c.videoId&&c.videoId!==getVidId()){location.href='https://www.youtube.com/watch?v='+encodeURIComponent(c.videoId)+'&t='+Math.floor(c.currentTime||0)+'s';}else if(v){try{v.muted=false;if(v.volume===0)v.volume=0.85;const mb=document.querySelector('.ytp-mute-button');if(mb&&/unmute|включить звук/i.test((mb.getAttribute('aria-label')||mb.getAttribute('data-title-no-tooltip')||''))){mb.click();}if(typeof c.currentTime==='number'&&Number.isFinite(c.currentTime))v.currentTime=c.currentTime;v.play().catch(()=>{});lastPaused=false;}catch{}}}else if(c.cmd==='open_video'&&c.videoId){suppressUntil=Date.now()+3500;if(c.videoId!==getVidId()){try{sessionStorage.setItem('__ytTgPending',JSON.stringify({videoId:c.videoId,currentTime:c.currentTime||0,paused:Boolean(c.paused),ts:Date.now()}));}catch{}const tPart=(typeof c.currentTime==='number'&&c.currentTime>1)?('&t='+Math.floor(c.currentTime)+'s'):'';location.href='https://www.youtube.com/watch?v='+encodeURIComponent(c.videoId)+tPart;}else if(v){try{if(typeof c.currentTime==='number'&&Number.isFinite(c.currentTime))v.currentTime=c.currentTime;if(c.paused){v.pause();lastPaused=true;}else{v.play().catch(()=>{});lastPaused=false;}}catch{}}}else if(c.cmd==='playback'&&v){suppressUntil=Date.now()+1100;if(typeof c.currentTime==='number'&&Number.isFinite(c.currentTime)){const diff=c.currentTime-(v.currentTime||0);if(c.seek||Math.abs(diff)>2.4){try{v.currentTime=c.currentTime;v.playbackRate=1;}catch{}}else if(!c.paused&&Math.abs(diff)>0.4){v.playbackRate=diff>0?1.08:0.93;}else{v.playbackRate=1;}}if(c.paused){try{v.pause();}catch{}lastPaused=true;}else{try{v.play().catch(()=>{});}catch{}lastPaused=false;}}else if(c.cmd==='reaction'&&c.emoji){if(!document.getElementById('__yt-tg-rcss')){const st=document.createElement('style');st.id='__yt-tg-rcss';st.textContent='@keyframes __ytTgFly{0%{opacity:0;transform:translate(0,14px) scale(0.5)}16%{opacity:1;transform:translate(calc(var(--d,0px)*0.25),-36px) scale(1.15)}80%{opacity:1}100%{opacity:0;transform:translate(var(--d,0px),-300px) scale(0.95)}}';(document.head||document.documentElement).appendChild(st);}const el=document.createElement('div');const lp=18+Math.random()*64,dr=Math.round((Math.random()-0.5)*80);el.style.cssText='position:fixed;bottom:92px;left:'+lp+'%;z-index:2147483647;pointer-events:none;display:flex;flex-direction:column;align-items:center;gap:2px;--d:'+dr+'px;animation:__ytTgFly 2.2s cubic-bezier(0.16,1,0.3,1) forwards;';const em=document.createElement('span');em.style.cssText='font-size:36px;filter:drop-shadow(0 4px 12px rgba(0,0,0,0.75));';em.textContent=String(c.emoji);const who=document.createElement('span');who.style.cssText='font-size:11px;font-weight:700;color:#fff;background:rgba(11,12,16,0.78);padding:2px 8px;border-radius:999px;font-family:Segoe UI,sans-serif;';who.textContent=String(c.senderName||'');el.append(em,who);(document.body||document.documentElement).appendChild(el);setTimeout(()=>el.remove(),2250);}}}).catch(()=>{});},500);
})();"#;
            for slot in 0..MAX_YT_SLOTS {
                let mut yt_builder = tauri::webview::WebviewBuilder::new(
                    format!("youtube_stage_{}", slot),
                    WebviewUrl::External(blank_url.clone()),
                )
                .additional_browser_args(WV_ARGS)
                .initialization_script(yt_init_script);
                if let Some(ref prof) = shared_profile {
                    yt_builder = yt_builder.data_directory(prof.clone());
                }
                if let Ok(yt_wv) = window.add_child(
                    yt_builder,
                    tauri::LogicalPosition::new(320.0, 90.0),
                    tauri::LogicalSize::new(860.0, 640.0),
                ) {
                    let _ = yt_wv.hide();
                }
            }

            let ui_resize = ui_wv.clone();
            let win_resize = window.clone();
            window.on_window_event(move |ev| {
                if let tauri::WindowEvent::Resized(size) = ev {
                    let _ = ui_resize.set_size(*size);
                    if size.width > 0 && size.height > 0 && YT_BORDERLESS_FS.load(std::sync::atomic::Ordering::SeqCst) {
                        let active_yt_label = format!("youtube_stage_{}", ACTIVE_YT_SLOT.load(std::sync::atomic::Ordering::SeqCst));
                        if let Some(yt) = win_resize.get_webview(&active_yt_label) {
                            let _ = yt.set_position(tauri::PhysicalPosition::new(0, 0));
                            let _ = yt.set_size(*size);
                        }
                    }
                }
            });

            #[cfg(windows)]
            {
                if let Ok(hwnd) = window.hwnd() {
                    unsafe {
                        use windows_sys::Win32::Graphics::Dwm::{
                            DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE,
                        };
                        let pref: i32 = 2; // DWMWCP_ROUND
                        let _ = DwmSetWindowAttribute(
                            hwnd.0 as windows_sys::Win32::Foundation::HWND,
                            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                            &pref as *const i32 as *const std::ffi::c_void,
                            std::mem::size_of::<i32>() as u32,
                        );
                    }
                }
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running MediaSource Hub");
}
