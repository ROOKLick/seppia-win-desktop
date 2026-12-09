//! Engine lifecycle: real seppia.exe process control + health probing.
//! Mirrors the v1 C++ launcher behavior (production command line parity).

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use tauri::Manager;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EngineInfo {
    pub status: String, // stopped | starting | running | error
    pub phase: String,
    pub model: String,
    pub port: u16,
    pub version: String,
    pub url: String,
}

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn engine_root(install_root: &str) -> PathBuf {
    Path::new(install_root).join("engine")
}

fn engine_exe(install_root: &str) -> PathBuf {
    engine_root(install_root).join("seppia.exe")
}

/// Is the engine binary present at <install_root>\engine\seppia.exe?
#[tauri::command]
pub fn engine_present() -> bool {
    let s = crate::config::settings();
    engine_exe(&s.install_root).exists()
}

pub fn health_json(port: u16) -> Option<serde_json::Value> {
    let url = format!("http://127.0.0.1:{port}/health");
    let resp = ureq::get(&url).timeout(Duration::from_millis(700)).call().ok()?;
    if resp.status() != 200 {
        return None;
    }
    let text = resp.into_string().ok()?;
    serde_json::from_str(&text).ok()
}

/// Windows: is a PID alive? (tasklist probe — only used when health is down,
/// so the process-spawn cost is negligible.) Exact token match: PID 123 must
/// not match a line about PID 1234.
fn pid_alive(pid: u32) -> bool {
    let out = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) => {
            let s = String::from_utf8_lossy(&o.stdout).into_owned();
            let hit = s.split_whitespace().any(|t| t == pid.to_string());
            hit && !s.contains("No tasks")
        }
        Err(_) => false,
    }
}

fn pid_listening_on(port: u16) -> Option<u32> {
    let out = Command::new("netstat")
        .args(["-ano", "-p", "TCP"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    for line in text.lines() {
        if !line.contains("LISTENING") {
            continue;
        }
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 5 {
            continue;
        }
        // local address is cols[1], e.g. 0.0.0.0:8003 or [::]:8003 or 127.0.0.1:8003
        if cols[1].ends_with(&format!(":{port}")) {
            if let Ok(pid) = cols[4].parse::<u32>() {
                return Some(pid);
            }
        }
    }
    None
}

fn read_version(install_root: &str) -> String {
    for p in [
        engine_root(install_root).join(".seppia_version"),
        PathBuf::from(install_root).join(".seppia_version"),
    ] {
        if let Ok(s) = std::fs::read_to_string(&p) {
            let t = s.trim().to_string();
            if !t.is_empty() {
                return t;
            }
        }
    }
    String::new()
}

fn taskkill_tree(pid: u32) -> bool {
    let st = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    matches!(st, Ok(o) if o.status.success())
}

fn build_args(p: &crate::config::ParamsDto) -> Vec<String> {
    let mut a: Vec<String> = vec!["serve".into(), p.model_path.clone()];
    a.push("--ctx".into());
    a.push(p.ctx.to_string());
    if !p.quant.is_empty() {
        a.push("--quant".into());
        a.push(p.quant.clone());
    }
    if p.embed_host {
        a.push("--embed-host".into());
        a.push("on".into());
    }
    if p.drafter && !p.drafter_path.is_empty() {
        a.push("--drafter".into());
        a.push("dflash2".into());
        a.push("--drafter-path".into());
        a.push(p.drafter_path.clone());
    }
    if p.vision && !p.vision_path.is_empty() {
        a.push("--vision".into());
        a.push(p.vision_path.clone());
    }
    if !p.vram_budget.is_empty() {
        a.push("--vram-budget".into());
        a.push(p.vram_budget.clone());
    }
    a.push("--moe-host-mb".into());
    a.push(p.moe_host_mb.to_string());
    a.push("--max-queue".into());
    a.push(p.max_queue.to_string());
    if !p.model_id.is_empty() {
        a.push("--model-id".into());
        a.push(p.model_id.clone());
    }
    a.push("--host".into());
    a.push(p.host.clone());
    a.push("--port".into());
    a.push(p.port.to_string());
    for tok in p.extra_args.split_whitespace() {
        a.push(tok.to_string());
    }
    a
}

fn info(status: &str, phase: &str, model: &str, port: u16, version: &str) -> EngineInfo {
    EngineInfo {
        status: status.into(),
        phase: phase.into(),
        model: model.into(),
        port,
        version: version.into(),
        url: format!("http://127.0.0.1:{port}"),
    }
}

#[tauri::command]
pub async fn get_engine(app: tauri::AppHandle) -> Result<EngineInfo, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let s = crate::config::settings();
        let p = crate::config::params();
        let version = read_version(&s.install_root);
        let pid = *app
            .state::<crate::state::AppState>()
            .engine_pid
            .lock()
            .unwrap_or_else(|e| e.into_inner());

        if let Some(h) = health_json(p.port) {
            let model = h
                .get("model")
                .and_then(|m| m.as_str())
                .unwrap_or(&p.model_id)
                .to_string();
            return Ok(info("running", "serving", &model, p.port, &version));
        }
        // health down: are we (or anything) still holding the process/port?
        let alive = pid.filter(|x| pid_alive(*x)).is_some()
            || pid_listening_on(p.port).is_some();
        if alive {
            return Ok(info("starting", "loading", &p.model_id, p.port, &version));
        }
        Ok(info("stopped", "idle", &p.model_id, p.port, &version))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Last N lines of a log file — surfaced when the engine dies right after spawn.
fn read_log_tail(path: &Path, n: usize) -> String {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return "(no log)".into(),
    };
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return "(log empty)".into();
    }
    lines[lines.len().saturating_sub(n)..].join("\n")
}

#[tauri::command]
pub async fn start_engine(app: tauri::AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let s = crate::config::settings();
        let mut p = crate::config::params();
        if health_json(p.port).is_some() {
            return Ok("already running".to_string());
        }
        let exe = engine_exe(&s.install_root);
        if !exe.exists() {
            return Err(format!(
                "engine not found: {} — run first-launch setup to install it",
                exe.display()
            ));
        }
        // Model file must exist before we spawn — a missing path makes seppia
        // die instantly with nothing visible (its stderr used to go to null).
        if p.model_path.trim().is_empty() || !Path::new(&p.model_path).exists() {
            match crate::config::find_model(&s.install_root) {
                Some(mp) => {
                    // self-heal: persist the corrected path so the UI shows it too
                    p.model_path = mp.to_string_lossy().into_owned();
                    let mut cfg = crate::config::load();
                    if let Some(pp) = cfg.params.as_mut() {
                        pp.model_path = p.model_path.clone();
                    }
                    let _ = crate::config::save(&cfg);
                }
                None => {
                    return Err(format!(
                        "model file not found under {}\\models — download one first",
                        s.install_root
                    ))
                }
            }
        }
        if p.drafter && !p.drafter_path.is_empty() && !Path::new(&p.drafter_path).exists() {
            return Err(format!("drafter path not found: {}", p.drafter_path));
        }
        if p.vision && !p.vision_path.is_empty() && !Path::new(&p.vision_path).exists() {
            return Err(format!("vision path not found: {}", p.vision_path));
        }
        // Engine output goes to a log file — a startup crash must be diagnosable.
        let log_path = engine_root(&s.install_root).join("engine.log");
        let mut log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .map_err(|e| format!("cannot open engine log {}: {e}", log_path.display()))?;
        use std::io::Write;
        let _ = writeln!(
            log,
            "--- launcher: spawning {} with {} args @ {}",
            exe.display(),
            build_args(&p).len(),
            chrono_now()
        );
        let args = build_args(&p);
        let mut cmd = Command::new(&exe);
        cmd.args(&args)
            .current_dir(engine_root(&s.install_root))
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::from(
                log.try_clone().map_err(|e| format!("log clone: {e}"))?,
            ))
            .stderr(std::process::Stdio::from(log));
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        let child = cmd.spawn().map_err(|e| format!("spawn failed: {e}"))?;
        let pid = child.id();
        *app
            .state::<crate::state::AppState>()
            .engine_pid
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(pid);
        // detach: let it run beyond this command; health polling reflects truth
        std::mem::forget(child);
        // Watch the pad: a bad model/quant/dll kills the engine within seconds.
        // If it is gone, report the log tail instead of pretending it started.
        std::thread::sleep(Duration::from_millis(3000));
        if pid_alive(pid) || pid_listening_on(p.port).is_some() {
            return Ok(format!("starting (pid {pid})"));
        }
        *app
            .state::<crate::state::AppState>()
            .engine_pid
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = None;
        Err(format!(
            "engine exited immediately after launch — last log:\n{}",
            read_log_tail(&log_path, 8)
        ))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Compact local timestamp for the engine log header (no chrono dependency).
fn chrono_now() -> String {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("t+{t}s")
}

#[tauri::command]
pub async fn stop_engine(app: tauri::AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let p = crate::config::params();
        let st = app.state::<crate::state::AppState>();
        let pid = *st.engine_pid.lock().unwrap_or_else(|e| e.into_inner());
        let target = pid.filter(|x| pid_alive(*x)).or_else(|| pid_listening_on(p.port));
        match target {
            Some(tp) => {
                let ok = taskkill_tree(tp);
                *st.engine_pid.lock().unwrap_or_else(|e| e.into_inner()) = None;
                if ok {
                    Ok(format!("stopped (pid {tp})"))
                } else {
                    Err(format!("taskkill failed for pid {tp}"))
                }
            }
            None => {
                *st.engine_pid.lock().unwrap_or_else(|e| e.into_inner()) = None;
                Ok("already stopped".to_string())
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn restart_engine(app: tauri::AppHandle) -> Result<String, String> {
    let _ = stop_engine(app.clone()).await;
    // wait for the port to actually release (max ~10s)
    let deadline = Instant::now() + Duration::from_secs(10);
    let p = crate::config::params();
    while Instant::now() < deadline {
        if health_json(p.port).is_none() && pid_listening_on(p.port).is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(400));
    }
    start_engine(app).await
}