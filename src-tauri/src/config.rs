//! Persistent config: settings + engine params + aria2 secret.
//! Stored at %APPDATA%\SeppiaDesktop\config.json. Plain serde, no DB.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- DTOs

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsDto {
    pub language: String,
    pub view: String,
    pub autostart: bool,
    pub mirror: bool,
    pub install_root: String,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParamsDto {
    pub preset: String,
    pub port: u16,
    pub model_path: String,
    pub model_id: String,
    pub ctx: u64,
    pub vram_budget: String,
    pub quant: String,
    pub max_queue: u32,
    pub moe_host_mb: u64,
    pub host: String,
    pub embed_host: bool,
    pub drafter: bool,
    pub drafter_path: String,
    pub vision: bool,
    pub vision_path: String,
    pub extra_args: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StoredConfig {
    #[serde(default)]
    pub settings: Option<SettingsDto>,
    #[serde(default)]
    pub params: Option<ParamsDto>,
    /// persisted so a spawned aria2c keeps the same token across restarts
    #[serde(default)]
    pub aria_secret: Option<String>,
}

// ---------------------------------------------------------------- paths

pub fn config_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("SeppiaDesktop")
}

fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

pub fn load() -> StoredConfig {
    fs::read_to_string(config_path())
        .ok()
        .and_then(|t| serde_json::from_str::<StoredConfig>(&t).ok())
        .unwrap_or_default()
}

pub fn save(cfg: &StoredConfig) -> Result<(), String> {
    fs::create_dir_all(config_dir()).map_err(|e| e.to_string())?;
    let body = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(config_path(), body).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- defaults

fn default_install_root() -> String {
    let candidates = [
        "G:\\Nwe-ai-reasoning",
        "G:\\seppia-reasoning",
    ];
    for c in candidates {
        if Path::new(c).exists() {
            return c.to_string();
        }
    }
    // fall back: workspace next to the exe
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("workspace").to_string_lossy().into_owned()))
        .unwrap_or_else(|| ".".to_string())
}

pub fn settings() -> SettingsDto {
    load().settings.unwrap_or_else(|| SettingsDto {
        language: "zh-cn".into(),
        view: "dashboard".into(),
        autostart: false,
        mirror: true,
        install_root: default_install_root(),
        port: 8003,
    })
}

/// First .gguf under {root}\models — recursive, since the catalog lays models
/// out as models\{family}\{quant}\*.gguf. Prefers Qwen4-35B weights, then the
/// first shard, then the largest file. Vision projectors (mmproj) are excluded:
/// they are not a servable model on their own.
pub fn find_model(root: &str) -> Option<PathBuf> {
    let models = Path::new(root).join("models");
    if !models.exists() {
        return None;
    }
    let mut ggufs: Vec<PathBuf> = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p
                .extension()
                .map(|x| x.eq_ignore_ascii_case("gguf"))
                .unwrap_or(false)
            {
                let name = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if !name.starts_with("mmproj") {
                    out.push(p);
                }
            }
        }
    }
    walk(&models, &mut ggufs);
    if ggufs.is_empty() {
        return None;
    }
    ggufs.sort_by(|a, b| {
        let an = a.to_string_lossy().to_lowercase();
        let bn = b.to_string_lossy().to_lowercase();
        // 1) qwen4 weights first  2) first shard over later shards  3) largest
        let aq = !an.contains("qwen4-35b");
        let bq = !bn.contains("qwen4-35b");
        let a1 = !an.contains("00001");
        let b1 = !bn.contains("00001");
        aq.cmp(&bq)
            .then_with(|| a1.cmp(&b1))
            .then_with(|| {
                b.metadata()
                    .map(|m| m.len())
                    .unwrap_or(0)
                    .cmp(&a.metadata().map(|m| m.len()).unwrap_or(0))
            })
    });
    ggufs.into_iter().next()
}

pub fn params() -> ParamsDto {
    let s = settings();
    if let Some(p) = load().params {
        return p;
    }
    let root = PathBuf::from(&s.install_root);
    let models = root.join("models");
    let model_path = find_model(&s.install_root)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let model_id = if model_path.to_lowercase().contains("qwen4") {
        "Qwen4-35B-A3B-abliterated".to_string()
    } else {
        Path::new(&model_path)
            .file_stem()
            .map(|x| x.to_string_lossy().into_owned())
            .unwrap_or_else(|| "seppia-model".to_string())
    };
    let drafter_path = {
        let d = models.join("DFlash2");
        if d.exists() {
            d.to_string_lossy().into_owned()
        } else {
            String::new()
        }
    };
    let vision_path = fs::read_dir(&models)
        .ok()
        .and_then(|ent| {
            ent.flatten()
                .map(|e| e.path())
                .find(|p| {
                    p.file_name()
                        .map(|n| n.to_string_lossy().to_lowercase().starts_with("mmproj"))
                        .unwrap_or(false)
                })
                .map(|p| p.to_string_lossy().into_owned())
        })
        .unwrap_or_default();
    ParamsDto {
        preset: "full".into(),
        port: s.port,
        model_path,
        model_id,
        ctx: 1_048_576,
        vram_budget: "78gb".into(),
        quant: "kv=fp8".into(),
        max_queue: 4,
        moe_host_mb: 0,
        host: "127.0.0.1".into(),
        embed_host: true,
        drafter: !drafter_path.is_empty(),
        drafter_path,
        vision: !vision_path.is_empty(),
        vision_path,
        extra_args: String::new(),
    }
}

// ---------------------------------------------------------------- commands

#[tauri::command]
pub fn get_settings() -> SettingsDto {
    settings()
}

#[tauri::command]
pub fn save_settings(settings: SettingsDto) -> Result<(), String> {
    let mut cfg = load();
    let prev_auto = cfg.settings.as_ref().map(|s| s.autostart).unwrap_or(false);
    cfg.settings = Some(settings.clone());
    // keep params.port in sync when the user changes the service port
    if let Some(p) = cfg.params.as_mut() {
        if p.port == 0 {
            p.port = settings.port;
        }
    }
    save(&cfg)?;
    let auto_now = cfg.settings.as_ref().map(|s| s.autostart).unwrap_or(false);
    if auto_now != prev_auto || auto_now {
        apply_autostart(auto_now)?;
    }
    Ok(())
}

#[tauri::command]
pub fn get_params() -> ParamsDto {
    params()
}

#[tauri::command]
pub fn save_params(params: ParamsDto) -> Result<(), String> {
    let mut cfg = load();
    let prev_port = cfg.settings.as_ref().map(|s| s.port);
    cfg.params = Some(params.clone());
    if prev_port != Some(params.port) {
        if let Some(s) = cfg.settings.as_mut() {
            s.port = params.port;
        } else {
            let mut s = settings();
            s.port = params.port;
            cfg.settings = Some(s);
        }
    }
    save(&cfg)
}

// ---------------------------------------------------------------- autostart (HKCU Run)

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn apply_autostart(on: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    let value = "SeppiaDesktop";
    let status = if on {
        std::process::Command::new("reg")
            .args([
                "add", key, "/v", value, "/t", "REG_SZ",
                "/d", &format!("\"{}\"", exe.display()), "/f",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
    } else {
        std::process::Command::new("reg")
            .args(["delete", key, "/v", value, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
    };
    match status {
        Ok(st) if st.success() => Ok(()),
        // reg delete fails when the value does not exist — harmless
        Ok(_) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

// ---------------------------------------------------------------- aria2 secret

/// Stable per-install token for our aria2c RPC (port 6810, avoids clashing
/// with any other aria2 on 6800).
pub fn aria_secret() -> String {
    let mut cfg = load();
    if let Some(s) = cfg.aria_secret.clone() {
        if !s.is_empty() {
            return s;
        }
    }
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let secret = format!("seppia-aria2-{nonce:x}");
    cfg.aria_secret = Some(secret.clone());
    let _ = save(&cfg);
    secret
}