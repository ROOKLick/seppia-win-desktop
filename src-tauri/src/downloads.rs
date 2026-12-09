//! Download manager: drives a local aria2c instance over JSON-RPC.
//! Uses port 6810 + a persisted token so it never collides with other
//! aria2 instances (v1 used 6800). Spawns aria2c on demand.

use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use tauri::Manager;

const RPC_PORT: u16 = 6810;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DlItem {
    pub gid: String,
    pub url: String,
    pub name: String,
    pub total_bytes: u64,
    pub completed_bytes: u64,
    pub status: String,
}

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn rpc_url() -> String {
    format!("http://127.0.0.1:{RPC_PORT}/jsonrpc")
}

fn rpc(method: &str, params: Value, timeout: Duration) -> Option<Value> {
    let body = json!({"jsonrpc":"2.0","id":"seppia","method":method,"params":params});
    let resp = ureq::post(&rpc_url())
        .timeout(timeout)
        .send_string(&body.to_string())
        .ok()?;
    let text = resp.into_string().ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    v.get("result").cloned().or_else(|| {
        // surface the error text to the caller as a None with log-free contract
        v.get("error").cloned()
    })
}

fn rpc_ok(method: &str, params: Value) -> Option<Value> {
    rpc(method, params, Duration::from_millis(4000))
}

fn token() -> String {
    format!("token:{}", crate::config::aria_secret())
}

fn download_dir(install_root: &str) -> PathBuf {
    let d = Path::new(install_root).join("models");
    let _ = std::fs::create_dir_all(&d);
    d
}

fn aria2_candidates(install_root: &str) -> Vec<PathBuf> {
    let mut v = vec![
        PathBuf::from("G:\\aria2\\aria2-1.37.0-win-64bit-build1\\aria2c.exe"),
        Path::new(install_root).join("engine").join("aria2c.exe"),
        PathBuf::from("aria2c.exe"), // resolved via PATH
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            v.push(dir.join("aria2c.exe"));
        }
    }
    v
}

/// Make sure an aria2c RPC is answering on RPC_PORT; spawn one if needed.
fn ensure_aria2(app: &tauri::AppHandle) -> Result<(), String> {
    if rpc("aria2.getVersion", json!([token()]), Duration::from_millis(900)).is_some() {
        return Ok(());
    }
    let s = crate::config::settings();
    let dir = download_dir(&s.install_root);
    for bin in aria2_candidates(&s.install_root) {
        let mut cmd = Command::new(&bin);
        cmd.args([
            "--enable-rpc",
            &format!("--rpc-listen-port={RPC_PORT}"),
            &format!("--rpc-secret={}", crate::config::aria_secret()),
            "--rpc-listen-all=false",
            "--file-allocation=falloc",
            "--continue=true",
            "--max-concurrent-downloads=4",
            "--summary-interval=0",
            &format!("--dir={}", dir.to_string_lossy()),
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        match cmd.spawn() {
            Ok(child) => {
                *app
                    .state::<crate::state::AppState>()
                    .aria_pid
                    .lock()
                    .unwrap_or_else(|e| e.into_inner()) = Some(child.id());
                std::mem::forget(child);
                // wait for RPC to come up
                let deadline = Instant::now() + Duration::from_secs(6);
                while Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(300));
                    if rpc("aria2.getVersion", json!([token()]), Duration::from_millis(800)).is_some()
                    {
                        return Ok(());
                    }
                }
                return Err(format!("aria2c spawned but RPC never answered: {}", bin.display()));
            }
            Err(_) => continue, // try next candidate
        }
    }
    Err("aria2c not found (checked PATH, install root, v1 known location)".to_string())
}

fn parse_len(v: &Value, key: &str) -> u64 {
    match v.get(key) {
        Some(Value::String(s)) => s.parse().unwrap_or(0),
        Some(Value::Number(n)) => n.as_u64().unwrap_or(0),
        _ => 0,
    }
}

fn map_entry(e: &Value) -> DlItem {
    let gid = e.get("gid").and_then(|g| g.as_str()).unwrap_or("?").to_string();
    let status = e.get("status").and_then(|s| s.as_str()).unwrap_or("unknown").to_string();
    let mut url = String::new();
    let mut name = String::new();
    if let Some(files) = e.get("files").and_then(|f| f.as_array()) {
        if let Some(first) = files.first() {
            // some aria2c builds expose files[].paths[] (array), others files[].path (string)
            let path_opt = first
                .get("paths")
                .and_then(|p| p.as_array())
                .and_then(|a| a.first())
                .and_then(|x| x.as_str())
                .or_else(|| first.get("path").and_then(|x| x.as_str()));
            if let Some(p) = path_opt {
                name = Path::new(p)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| p.to_string());
            }
            if let Some(u) = first
                .get("uris")
                .and_then(|u| u.as_array())
                .and_then(|a| a.first())
                .and_then(|x| x.get("uri"))
                .and_then(|x| x.as_str())
            {
                url = u.to_string();
            }
        }
    }
    if name.is_empty() {
        name = gid.clone();
    }
    DlItem {
        gid,
        url,
        name,
        total_bytes: parse_len(e, "totalLength"),
        completed_bytes: parse_len(e, "completedLength"),
        status,
    }
}

#[tauri::command]
pub async fn list_downloads(app: tauri::AppHandle) -> Result<Vec<DlItem>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        ensure_aria2(&app)?;
        let tok = json!([token()]);
        let mut out: Vec<DlItem> = Vec::new();
        if let Some(arr) = rpc_ok("aria2.tellActive", tok.clone()).and_then(|r| r.as_array().cloned())
        {
            for e in &arr {
                out.push(map_entry(e));
            }
        }
        if let Some(arr) = rpc_ok("aria2.tellStopped", json!([token(), 0, 50]))
            .and_then(|r| r.as_array().cloned())
        {
            for e in &arr {
                let mut item = map_entry(e);
                if item.status == "removed" {
                    continue;
                }
                if item.status == "complete" {
                    item.status = "complete".into();
                }
                out.push(item);
            }
        }
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn add_download(
    app: tauri::AppHandle,
    url: String,
    name: String,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        ensure_aria2(&app)?;
        let s = crate::config::settings();
        let dir = download_dir(&s.install_root);
        let mut opts = json!({"dir": dir.to_string_lossy()});
        if !name.trim().is_empty() {
            opts["out"] = json!(name.trim());
        }
        let params = json!([token(), [url], opts]);
        match rpc_ok("aria2.addUri", params) {
            Some(Value::String(gid)) => Ok(gid),
            Some(other) => Ok(other.to_string()),
            None => Err("aria2.addUri failed (RPC error or unreachable)".to_string()),
        }
    })
    .await
    .map_err(|e| e.to_string())?
}
/// Queue one file with TWO sources (direct + mirror) so aria2 falls back
/// automatically when the primary is unreachable. `dir` is absolute.
pub fn add_uri_pair(
    app: &tauri::AppHandle,
    direct: &str,
    mirror: &str,
    name: &str,
    dir: &str,
) -> Result<(), String> {
    // make sure aria2 answers before queueing (blocking context)
    let rt = tauri::async_runtime::block_on(async { ensure_aria2(app) });
    rt?;
    let opts = json!({"dir": dir, "out": name});
    let params = json!([token(), [direct, mirror], opts]);
    match rpc_ok("aria2.addUri", params) {
        Some(Value::String(_gid)) => Ok(()),
        Some(other) => Err(other.to_string()),
        None => Err("aria2.addUri failed".into()),
    }
}
