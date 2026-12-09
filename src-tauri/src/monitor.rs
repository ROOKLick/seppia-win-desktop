//! Live system telemetry. Preference order:
//!   1. the engine's own /v1/stats endpoint (GPU util/VRAM/temp/power, CPU/RAM,
//!      queue, KV ctx, decode tok/s — all from the running seppia);
//!   2. nvidia-smi + sysinfo fallback when the engine is down.

use serde::Serialize;
use std::time::Duration;
use tauri::Manager;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub gpu_name: String,
    pub gpu_util: f64,
    #[serde(rename = "vramUsedGB")]
    pub vram_used_gb: f64,
    #[serde(rename = "vramTotalGB")]
    pub vram_total_gb: f64,
    pub gpu_temp_c: f64,
    pub gpu_power_w: f64,
    pub gpu_power_cap_w: f64,
    pub cpu_pct: f64,
    #[serde(rename = "ramTotalGB")]
    pub ram_total_gb: f64,
    pub tok_per_sec: f64,
    /// Engine-reported live decode speed (live.tokens / live.s from /v1/stats,
    /// patched seppia builds). 0 when absent or between requests.
    pub live_tok_per_sec: f64,
    pub ctx_used: u64,
    pub ctx_total: u64,
    pub queue_waiting: u32,
    pub queue_running: u32,
    pub queue_max: u32,
}

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn r1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

fn r0(x: f64) -> f64 {
    x.round()
}

/// (cpu_pct, ram_total_gb) from sysinfo; CPU% needs two samples ~250ms apart.
fn cpu_ram_from_sysinfo(state: &crate::state::AppState) -> (f64, f64) {
    let mut sys = state.sys.lock().unwrap_or_else(|e| e.into_inner());
    sys.refresh_cpu();
    std::thread::sleep(Duration::from_millis(250));
    sys.refresh_cpu();
    sys.refresh_memory();
    let cpu = sys.global_cpu_info().cpu_usage() as f64;
    let ram = sys.total_memory() as f64 / GIB;
    (cpu.clamp(0.0, 100.0), ram)
}

/// nvidia-smi csv: (name, util, vram_used_GiB, vram_total_GiB, temp_c, power_w, power_cap_w)
fn nvidia_smi() -> Option<(String, f64, f64, f64, f64, f64, f64)> {
    let query = "--query-gpu=name,utilization.gpu,memory.used,memory.total,temperature.gpu,power.draw,power.limit".to_string();
    for exe in ["nvidia-smi", "C:\\Windows\\System32\\nvidia-smi.exe"] {
        let out = match std::process::Command::new(exe)
            .args([&query, "--format=csv,noheader,nounits"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            Ok(o) if o.status.success() => o,
            _ => continue,
        };
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let line = match text.lines().find(|l| l.contains(',')) {
            Some(l) => l,
            None => continue,
        };
        let c: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
        if c.len() < 7 {
            continue;
        }
        let parse = |x: &str| x.parse::<f64>().unwrap_or(0.0);
        return Some((
            c[0].to_string(),
            parse(c[1]),
            parse(c[2]) / 1024.0,
            parse(c[3]) / 1024.0,
            parse(c[4]),
            parse(c[5]),
            parse(c[6]),
        ));
    }
    None
}

fn path<'a>(v: &'a serde_json::Value, ks: &[&str]) -> Option<&'a serde_json::Value> {
    let mut cur = v;
    for k in ks {
        cur = cur.get(*k)?;
    }
    Some(cur)
}

fn f64_at(v: &serde_json::Value, ks: &[&str]) -> Option<f64> {
    path(v, ks)?.as_f64()
}

fn u64_at(v: &serde_json::Value, ks: &[&str]) -> Option<u64> {
    path(v, ks)?.as_u64()
}

/// Some engines report flags as booleans (seppia: queue.running is true/false,
/// not a count) — accept both shapes.
fn num_or_flag(v: &serde_json::Value, ks: &[&str]) -> Option<u64> {
    match path(v, ks) {
        Some(x) if x.is_boolean() => x.as_bool().map(|b| u64::from(b)),
        Some(x) => x.as_u64(),
        None => None,
    }
}

/// Best-effort read of seppia's /v1/stats. None ⇒ engine unreachable/unhelpful.
fn from_engine_stats(port: u16) -> Option<serde_json::Value> {
    let url = format!("http://127.0.0.1:{port}/v1/stats");
    let resp = ureq::get(&url).timeout(Duration::from_millis(900)).call().ok()?;
    let text = resp.into_string().ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    // require at least one meaningful field, else treat as engine-down
    let has_signal = u64_at(&v, &["queue", "max_queue"]).is_some()
        || f64_at(&v, &["gpu", "util_pct"]).is_some()
        || u64_at(&v, &["kv", "max_tokens"]).is_some();
    if !has_signal {
        return None;
    }
    Some(v)
}

fn build_from_stats(
    v: &serde_json::Value,
    smi: Option<&(String, f64, f64, f64, f64, f64, f64)>,
    cpu_fallback: f64,
    ram_fallback: f64,
) -> MonitorInfo {
    let gpu_name = path(v, &["gpu", "name"])
        .and_then(|x| x.as_str())
        .or_else(|| smi.map(|s| s.0.as_str()))
        .unwrap_or("GPU")
        .to_string();

    let smi_vram = smi.map(|s| (s.2, s.3));
    let (vram_used_gb, vram_total_gb) = match (
        f64_at(v, &["gpu", "vram_used_bytes"]),
        f64_at(v, &["gpu", "vram_total_bytes"]),
    ) {
        (Some(u), Some(t)) if t > 0.0 => (u / GIB, t / GIB),
        _ => smi_vram.unwrap_or((0.0, 0.0)),
    };

    let gpu_util = f64_at(v, &["gpu", "util_pct"]).or_else(|| smi.map(|s| s.1)).unwrap_or(0.0);
    let gpu_temp_c = f64_at(v, &["gpu", "temp_c"]).or_else(|| smi.map(|s| s.4)).unwrap_or(0.0);
    let (gpu_power_w, gpu_power_cap_w) = f64_at(v, &["gpu", "power_w"])
        .map(|w| (w, f64_at(v, &["gpu", "power_limit_w"]).unwrap_or(0.0)))
        .or_else(|| smi.map(|s| (s.5, s.6)))
        .unwrap_or((0.0, 0.0));

    let cpu_pct = f64_at(v, &["system", "cpu_pct"]).filter(|x| *x >= 0.0).unwrap_or(cpu_fallback);
    let ram_total_gb = f64_at(v, &["system", "ram_total_bytes"])
        .filter(|b| *b > 0.0)
        .map(|b| b / GIB)
        .unwrap_or(ram_fallback);

    let tok_per_sec = {
        // decode_tok_s is the last COMPLETED request's speed (seppia exposes no
        // live figure). Report it as-is even while a request is running: the
        // frontend turns it into a load-calibrated live estimate there.
        f64_at(v, &["last_request", "decode_tok_s"]).unwrap_or(0.0)
    };

    let live_tok_per_sec = {
        // patched seppia builds expose live decode telemetry ("live": {tokens, s})
        // updated per emitted token; tokens/s mirrors the engine's own web UI.
        let tokens = u64_at(v, &["live", "tokens"]).unwrap_or(0) as f64;
        let s = f64_at(v, &["live", "s"]).unwrap_or(0.0);
        if s >= 0.4 && tokens > 0.0 {
            tokens / s
        } else {
            0.0
        }
    };

    MonitorInfo {
        gpu_name,
        gpu_util: r0(gpu_util),
        vram_used_gb: r1(vram_used_gb),
        vram_total_gb: r1(vram_total_gb),
        gpu_temp_c: r0(gpu_temp_c),
        gpu_power_w: r0(gpu_power_w),
        gpu_power_cap_w: r0(gpu_power_cap_w),
        cpu_pct: r0(cpu_pct),
        ram_total_gb: r1(ram_total_gb),
        tok_per_sec: r0(tok_per_sec),
        live_tok_per_sec: r0(live_tok_per_sec),
        ctx_used: u64_at(v, &["kv", "used_tokens"]).unwrap_or(0),
        ctx_total: u64_at(v, &["kv", "max_tokens"]).unwrap_or(0),
        queue_waiting: u64_at(v, &["queue", "waiting"]).unwrap_or(0) as u32,
        queue_running: num_or_flag(v, &["queue", "running"]).unwrap_or(0) as u32,
        queue_max: u64_at(v, &["queue", "max_queue"]).unwrap_or(0) as u32,
    }
}

#[tauri::command]
pub async fn get_monitor(app: tauri::AppHandle) -> Result<MonitorInfo, String> {
    let port = crate::config::params().port;
    tauri::async_runtime::spawn_blocking(move || {
        let st = app.state::<crate::state::AppState>();
        let (cpu_fb, ram_fb) = cpu_ram_from_sysinfo(&st);

        if let Some(v) = from_engine_stats(port) {
            // stats carries full GPU telemetry — skip the nvidia-smi probe
            // unless something is missing (avoids a hidden process spawn on
            // every 2s poll; the probe itself is CREATE_NO_WINDOW regardless).
            let full = path(&v, &["gpu", "name"]).is_some()
                && f64_at(&v, &["gpu", "util_pct"]).is_some()
                && f64_at(&v, &["gpu", "vram_used_bytes"]).is_some()
                && f64_at(&v, &["gpu", "vram_total_bytes"]).is_some()
                && f64_at(&v, &["gpu", "temp_c"]).is_some()
                && f64_at(&v, &["gpu", "power_w"]).is_some()
                && f64_at(&v, &["gpu", "power_limit_w"]).is_some();
            let smi = if full { None } else { nvidia_smi() };
            return Ok(build_from_stats(&v, smi.as_ref(), cpu_fb, ram_fb));
        }

        // engine down → nvidia-smi + sysinfo only (values must be rounded too —
        // the fallback paths previously leaked raw f64 like 19.555664062)
        let ctx_total = crate::config::params().ctx;
        match nvidia_smi() {
            Some((name, util, vu, vt, temp, pw, cap)) => Ok(MonitorInfo {
                gpu_name: name,
                gpu_util: r0(util),
                vram_used_gb: r1(vu),
                vram_total_gb: r1(vt),
                gpu_temp_c: r0(temp),
                gpu_power_w: r0(pw),
                gpu_power_cap_w: r0(cap),
                cpu_pct: r0(cpu_fb),
                ram_total_gb: r1(ram_fb),
                tok_per_sec: 0.0,
                live_tok_per_sec: 0.0,
                ctx_used: 0,
                ctx_total,
                queue_waiting: 0,
                queue_running: 0,
                queue_max: 0,
            }),
            None => Ok(MonitorInfo {
                gpu_name: "GPU".into(),
                gpu_util: 0.0,
                vram_used_gb: 0.0,
                vram_total_gb: 0.0,
                gpu_temp_c: 0.0,
                gpu_power_w: 0.0,
                gpu_power_cap_w: 0.0,
                cpu_pct: r0(cpu_fb),
                ram_total_gb: r1(ram_fb),
                tok_per_sec: 0.0,
                live_tok_per_sec: 0.0,
                ctx_used: 0,
                ctx_total,
                queue_waiting: 0,
                queue_running: 0,
                queue_max: 0,
            }),
        }
    })
    .await
    .map_err(|e| e.to_string())?
}