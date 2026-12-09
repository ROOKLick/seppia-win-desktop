//! Model catalog + hardware scan + two-tier recommendations.
//!
//! Pattern taken from the Olares "llm-init / Model Console" approach:
//! a declarative catalog (repo:quant pins, per-file sizes, VRAM needs) plus
//! a scan→recommend→auto-download pipeline. Two families (uncensored /
//! standard) x two tiers (balanced / max-that-runs) = 4 recommendation cards.
//!
//! VRAM model (calibrated on the production rig):
//!   - shard weights load to VRAM (moe-host-mb 0), the n-gram table streams
//!     from host RAM (seppia README: "20.5B n-gram table at 0.00 GiB VRAM")
//!   - KV at 1M ctx fp8 ≈ 24 GB, scaling linearly with ctx
//!   - +2.5 GB for DFlash2 drafter, vision projector, CUDA overhead
//! Measured: Q8_K_XL (40.5G weights) @1M → 67.4 GB used on a 95.6 GB card.

use serde::Serialize;
use std::path::{Path, PathBuf};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const HF_DIRECT: &str = "https://huggingface.co";
const HF_MIRROR: &str = "https://hf-mirror.com";
const KV_GB_PER_1M: f64 = 24.0;
const OVERHEAD_GB: f64 = 2.5;
const BALANCED_BUDGET: f64 = 0.75;
const MAX_BUDGET: f64 = 0.92;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FileSpec {
    pub name: String,
    #[serde(rename = "sizeGB")]
    pub size_gb: f64,
    pub direct_url: String,
    pub mirror_url: String,
    pub rel_dir: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RecCard {
    pub id: String,
    pub family: String,
    pub family_label: String,
    pub tier: String,
    pub tier_label: String,
    pub repo: String,
    pub quant: String,
    pub model_id: String,
    pub ctx: u64,
    #[serde(rename = "weightsGB")]
    pub weights_gb: f64,
    #[serde(rename = "vramNeededGB")]
    pub vram_needed_gb: f64,
    pub vram_budget: String,
    #[serde(rename = "totalGB")]
    pub total_gb: f64,
    pub disk_ok: bool,
    pub installed: bool,
    pub active: bool,
    pub files: Vec<FileSpec>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HardwareInfo {
    pub gpu_name: String,
    #[serde(rename = "vramTotalGB")]
    pub vram_total_gb: f64,
    #[serde(rename = "ramTotalGB")]
    pub ram_total_gb: f64,
    #[serde(rename = "diskFreeGB")]
    pub disk_free_gb: f64,
    pub cpu_cores: u32,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RecommendationSet {
    pub hardware: HardwareInfo,
    pub cards: Vec<RecCard>,
}

struct QuantEntry {
    quant: &'static str,
    repo: &'static str,
    dir: &'static str,
    weights_gb: f64,
    files: &'static [(&'static str, f64)],
    model_id: &'static str,
}

// Measured from the hf API on 2026-12-08 (hf-mirror). shard1 = VRAM weights,
// shard2 = n-gram table streamed from RAM. BF16: shard1+2 = weights (71.85).
const UNCENSORED: &[QuantEntry] = &[
    QuantEntry { quant: "UD-Q8_K_XL", repo: "SC117/Qwen4-35B-A3B-abliterated-UD-GGUF", dir: "UD-Q8_K_XL", weights_gb: 40.53, model_id: "Qwen4-35B-A3B-abliterated",
        files: &[("Qwen4-35B-A3B-abliterated-UD-Q8_K_XL-00001-of-00002.gguf", 40.53), ("Qwen4-35B-A3B-abliterated-UD-Q8_K_XL-00002-of-00002.gguf", 21.76)] },
    QuantEntry { quant: "UD-Q6_K_XL", repo: "SC117/Qwen4-35B-A3B-abliterated-UD-GGUF", dir: "UD-Q6_K_XL", weights_gb: 30.45, model_id: "Qwen4-35B-A3B-abliterated",
        files: &[("Qwen4-35B-A3B-abliterated-UD-Q6_K_XL-00001-of-00002.gguf", 30.45), ("Qwen4-35B-A3B-abliterated-UD-Q6_K_XL-00002-of-00002.gguf", 21.76)] },
    QuantEntry { quant: "UD-Q5_K_XL", repo: "SC117/Qwen4-35B-A3B-abliterated-UD-GGUF", dir: "UD-Q5_K_XL", weights_gb: 27.84, model_id: "Qwen4-35B-A3B-abliterated",
        files: &[("Qwen4-35B-A3B-abliterated-UD-Q5_K_XL-00001-of-00002.gguf", 27.84), ("Qwen4-35B-A3B-abliterated-UD-Q5_K_XL-00002-of-00002.gguf", 15.36)] },
    QuantEntry { quant: "UD-Q4_K_XL", repo: "SC117/Qwen4-35B-A3B-abliterated-UD-GGUF", dir: "UD-Q4_K_XL", weights_gb: 24.72, model_id: "Qwen4-35B-A3B-abliterated",
        files: &[("Qwen4-35B-A3B-abliterated-UD-Q4_K_XL-00001-of-00002.gguf", 24.72), ("Qwen4-35B-A3B-abliterated-UD-Q4_K_XL-00002-of-00002.gguf", 11.52)] },
    QuantEntry { quant: "UD-Q4_K_M", repo: "SC117/Qwen4-35B-A3B-abliterated-UD-GGUF", dir: "UD-Q4_K_M", weights_gb: 23.66, model_id: "Qwen4-35B-A3B-abliterated",
        files: &[("Qwen4-35B-A3B-abliterated-UD-Q4_K_M-00001-of-00002.gguf", 23.66), ("Qwen4-35B-A3B-abliterated-UD-Q4_K_M-00002-of-00002.gguf", 11.52)] },
    QuantEntry { quant: "UD-IQ4_XS", repo: "SC117/Qwen4-35B-A3B-abliterated-UD-GGUF", dir: "UD-IQ4_XS", weights_gb: 20.52, model_id: "Qwen4-35B-A3B-abliterated",
        files: &[("Qwen4-35B-A3B-abliterated-UD-IQ4_XS-00001-of-00002.gguf", 20.52), ("Qwen4-35B-A3B-abliterated-UD-IQ4_XS-00002-of-00002.gguf", 11.52)] },
    QuantEntry { quant: "UD-Q3_K_XL", repo: "SC117/Qwen4-35B-A3B-abliterated-UD-GGUF", dir: "UD-Q3_K_XL", weights_gb: 19.36, model_id: "Qwen4-35B-A3B-abliterated",
        files: &[("Qwen4-35B-A3B-abliterated-UD-Q3_K_XL-00001-of-00002.gguf", 19.36), ("Qwen4-35B-A3B-abliterated-UD-Q3_K_XL-00002-of-00002.gguf", 11.52)] },
    QuantEntry { quant: "UD-Q2_K_XL", repo: "SC117/Qwen4-35B-A3B-abliterated-UD-GGUF", dir: "UD-Q2_K_XL", weights_gb: 16.16, model_id: "Qwen4-35B-A3B-abliterated",
        files: &[("Qwen4-35B-A3B-abliterated-UD-Q2_K_XL-00001-of-00002.gguf", 16.16), ("Qwen4-35B-A3B-abliterated-UD-Q2_K_XL-00002-of-00002.gguf", 11.52)] },
    QuantEntry { quant: "UD-IQ2_XS", repo: "SC117/Qwen4-35B-A3B-abliterated-UD-GGUF", dir: "UD-IQ2_XS", weights_gb: 12.95, model_id: "Qwen4-35B-A3B-abliterated",
        files: &[("Qwen4-35B-A3B-abliterated-UD-IQ2_XS-00001-of-00002.gguf", 12.95), ("Qwen4-35B-A3B-abliterated-UD-IQ2_XS-00002-of-00002.gguf", 11.52)] },
];

const STANDARD: &[QuantEntry] = &[
    QuantEntry { quant: "UD-Q8_K_XL", repo: "unsloth/Qwen4-35B-A3B-GGUF", dir: "UD-Q8_K_XL", weights_gb: 40.53, model_id: "Qwen4-35B-A3B",
        files: &[("Qwen4-35B-A3B-UD-Q8_K_XL-00001-of-00002.gguf", 40.53), ("Qwen4-35B-A3B-UD-Q8_K_XL-00002-of-00002.gguf", 21.76)] },
    QuantEntry { quant: "Q8_0", repo: "unsloth/Qwen4-35B-A3B-GGUF", dir: "Q8_0", weights_gb: 38.23, model_id: "Qwen4-35B-A3B",
        files: &[("Qwen4-35B-A3B-Q8_0-00001-of-00002.gguf", 38.23), ("Qwen4-35B-A3B-Q8_0-00002-of-00002.gguf", 21.76)] },
    QuantEntry { quant: "UD-Q6_K_XL", repo: "unsloth/Qwen4-35B-A3B-GGUF", dir: "UD-Q6_K_XL", weights_gb: 30.45, model_id: "Qwen4-35B-A3B",
        files: &[("Qwen4-35B-A3B-UD-Q6_K_XL-00001-of-00002.gguf", 30.45), ("Qwen4-35B-A3B-UD-Q6_K_XL-00002-of-00002.gguf", 21.76)] },
    QuantEntry { quant: "UD-Q5_K_XL", repo: "unsloth/Qwen4-35B-A3B-GGUF", dir: "UD-Q5_K_XL", weights_gb: 27.84, model_id: "Qwen4-35B-A3B",
        files: &[("Qwen4-35B-A3B-UD-Q5_K_XL-00001-of-00002.gguf", 27.84), ("Qwen4-35B-A3B-UD-Q5_K_XL-00002-of-00002.gguf", 15.36)] },
    QuantEntry { quant: "UD-Q4_K_XL", repo: "unsloth/Qwen4-35B-A3B-GGUF", dir: "UD-Q4_K_XL", weights_gb: 24.72, model_id: "Qwen4-35B-A3B",
        files: &[("Qwen4-35B-A3B-UD-Q4_K_XL-00001-of-00002.gguf", 24.72), ("Qwen4-35B-A3B-UD-Q4_K_XL-00002-of-00002.gguf", 11.52)] },
    QuantEntry { quant: "UD-IQ4_XS", repo: "unsloth/Qwen4-35B-A3B-GGUF", dir: "UD-IQ4_XS", weights_gb: 20.52, model_id: "Qwen4-35B-A3B",
        files: &[("Qwen4-35B-A3B-UD-IQ4_XS-00001-of-00002.gguf", 20.52), ("Qwen4-35B-A3B-UD-IQ4_XS-00002-of-00002.gguf", 11.52)] },
    QuantEntry { quant: "UD-Q3_K_XL", repo: "unsloth/Qwen4-35B-A3B-GGUF", dir: "UD-Q3_K_XL", weights_gb: 19.36, model_id: "Qwen4-35B-A3B",
        files: &[("Qwen4-35B-A3B-UD-Q3_K_XL-00001-of-00002.gguf", 19.36), ("Qwen4-35B-A3B-UD-Q3_K_XL-00002-of-00002.gguf", 11.52)] },
    QuantEntry { quant: "UD-IQ3_XXS", repo: "unsloth/Qwen4-35B-A3B-GGUF", dir: "UD-IQ3_XXS", weights_gb: 17.21, model_id: "Qwen4-35B-A3B",
        files: &[("Qwen4-35B-A3B-UD-IQ3_XXS-00001-of-00002.gguf", 17.21), ("Qwen4-35B-A3B-UD-IQ3_XXS-00002-of-00002.gguf", 11.52)] },
    QuantEntry { quant: "UD-IQ2_XS", repo: "unsloth/Qwen4-35B-A3B-GGUF", dir: "UD-IQ2_XS", weights_gb: 12.95, model_id: "Qwen4-35B-A3B",
        files: &[("Qwen4-35B-A3B-UD-IQ2_XS-00001-of-00002.gguf", 12.95), ("Qwen4-35B-A3B-UD-IQ2_XS-00002-of-00002.gguf", 11.52)] },
];

// extras shipped with every apply (mmproj from the family repo root; DFlash2 drafter)
const MMPROJ: (&str, f64) = ("mmproj-BF16.gguf", 0.90);
const DFLASH2_REPO: &str = "RadixArk/Qwen4-35B-A3B-Dflash2";
const DFLASH2_FILES: &[(&str, f64)] = &[("model.safetensors", 0.79), ("config.json", 0.001)];

fn r1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

pub fn scan_hardware() -> HardwareInfo {
    // GPU + VRAM via nvidia-smi (same pattern as monitor.rs)
    let mut gpu_name = String::from("unknown GPU");
    let mut vram_total_gb = 0.0f64;
    for exe in ["nvidia-smi", "C:\\Windows\\System32\\nvidia-smi.exe"] {
        let Ok(out) = std::process::Command::new(exe)
            .args([
                "--query-gpu=name,memory.total",
                "--format=csv,noheader,nounits",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        else {
            continue;
        };
        if out.status.success() {
            if let Some(line) = String::from_utf8_lossy(&out.stdout).lines().find(|l| l.contains(','))
            {
                let c: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                if c.len() >= 2 {
                    gpu_name = c[0].to_string();
                    vram_total_gb = r1(c[1].parse::<f64>().unwrap_or(0.0) / 1024.0);
                }
            }
            break;
        }
    }
    // RAM + cores via sysinfo
    let mut sys = sysinfo::System::new_all();
    sys.refresh_memory();
    sys.refresh_cpu();
    let ram_total_gb = r1(sys.total_memory() as f64 / 1024.0f64.powi(3));
    let cpu_cores = sys.cpus().len() as u32;
    // disk free on the install root drive
    let root = crate::config::settings().install_root;
    let drive = Path::new(&root).components().next().map(|c| c.as_os_str().to_string_lossy().to_string());
    let mut disk_free_gb = 0.0f64;
    if let Some(d) = drive {
        let d = d.trim_end_matches(':').to_string();
        if let Some(usage) = disk_free(&format!("{d}:\\")).or_else(|| disk_free(&format!("\\\\.\\{d}:"))) {
            disk_free_gb = r1(usage as f64 / 1024.0f64.powi(3));
        }
    }
    // temporary debug trace
    let _ = std::fs::write(
        std::env::temp_dir().join("seppia_scan.json"),
        format!(
            "{{\"gpu\":\"{gpu_name}\",\"vram_raw\":{vr},\"ram_bytes\":{rb},\"disk_free_raw\":{df},\"cores\":{cc}}}",
            gpu_name = gpu_name,
            vr = vram_total_gb,
            rb = ram_total_gb * 1024.0f64.powi(3),
            df = disk_free_gb,
            cc = cpu_cores,
        ),
    );
    HardwareInfo { gpu_name, vram_total_gb, ram_total_gb, disk_free_gb, cpu_cores }
}

#[cfg(windows)]
fn disk_free(path: &str) -> Option<u64> {
    extern "system" {
        fn GetDiskFreeSpaceExW(name: *const u16, free: *mut u64, total: *mut u64, largest: *mut u64) -> i32;
    }
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let mut free = 0u64;
    let mut total = 0u64;
    let mut largest = 0u64;
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, &mut total, &mut largest) };
    if ok != 0 {
        Some(free)
    } else {
        None
    }
}

fn kv_gb_for(ctx: u64) -> f64 {
    KV_GB_PER_1M * (ctx as f64 / 1_048_576.0)
}

fn file_under_models(root: &str, name: &str, expect_gb: f64) -> bool {
    let models = Path::new(root).join("models");
    let expect = (expect_gb * 1e9) as u64;
    fn walk(dir: &Path, name: &str, expect: u64) -> bool {
        let Ok(rd) = std::fs::read_dir(dir) else { return false };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                if walk(&p, name, expect) {
                    return true;
                }
            } else if p.file_name().map(|f| f.to_string_lossy() == name).unwrap_or(false) {
                if let Ok(m) = p.metadata() {
                    if m.len() >= expect.saturating_mul(99) / 100 {
                        return true;
                    }
                }
            }
        }
        false
    }
    walk(&models, name, expect)
}

fn pick_budget(entries: &[QuantEntry], budget_gb: f64, ctx: u64) -> Option<(usize, f64)> {
    // entries are quality-ordered; take the first that fits
    for (i, e) in entries.iter().enumerate() {
        let need = e.weights_gb + kv_gb_for(ctx) + OVERHEAD_GB;
        if need <= budget_gb {
            return Some((i, need));
        }
    }
    None
}

fn build_card(
    id: &str,
    family_key: &str,
    family_label: &str,
    tier: &str,
    tier_label: &str,
    entries: &[QuantEntry],
    hw: &HardwareInfo,
    ctx: u64,
    budget_frac: f64,
) -> Option<RecCard> {
    let budget = hw.vram_total_gb * budget_frac;
    let (idx, need) = pick_budget(entries, budget, ctx)?;
    let e = &entries[idx];
    let root = crate::config::settings().install_root.clone();
    let rel_dir = format!("models/{}/{}", family_key, e.dir);
    let mut files: Vec<FileSpec> = e
        .files
        .iter()
        .map(|(name, gb)| FileSpec {
            name: name.to_string(),
            size_gb: *gb,
            direct_url: format!("{}/{}/resolve/main/{rel_dir}/{name}", HF_DIRECT, e.repo, rel_dir = rel_dir, name = name),
            mirror_url: format!("{}/{}/resolve/main/{rel_dir}/{name}", HF_MIRROR, e.repo),
            rel_dir: rel_dir.clone(),
        })
        .collect();
    // mmproj from repo root
    let mp_rel = format!("models/{}", family_key);
    files.push(FileSpec {
        name: MMPROJ.0.to_string(),
        size_gb: MMPROJ.1,
        direct_url: format!("{}/{}/resolve/main/{}", HF_DIRECT, e.repo, MMPROJ.0),
        mirror_url: format!("{}/{}/resolve/main/{}", HF_MIRROR, e.repo, MMPROJ.0),
        rel_dir: mp_rel.clone(),
    });
    let total_gb: f64 = files.iter().map(|f| f.size_gb).sum();
    let installed = files
        .iter()
        .all(|f| file_under_models(&root, &f.name, f.size_gb));
    let params = crate::config::params();
    let active = params.model_path.contains(&e.files[0].0) || params.model_id == e.model_id && params.model_path.contains(e.dir);
    let disk_ok = hw.disk_free_gb <= 0.0 || (total_gb + 10.0) <= hw.disk_free_gb;
    Some(RecCard {
        id: id.to_string(),
        family: family_key.to_string(),
        family_label: family_label.to_string(),
        tier: tier.to_string(),
        tier_label: tier_label.to_string(),
        repo: e.repo.to_string(),
        quant: e.quant.to_string(),
        model_id: e.model_id.to_string(),
        ctx,
        weights_gb: r1(e.weights_gb),
        vram_needed_gb: r1(need),
        vram_budget: format!("{}gb", (need + 6.0).ceil() as u32),
        total_gb: r1(total_gb),
        disk_ok,
        installed,
        active,
        files,
    })
}

pub fn recommendations() -> RecommendationSet {
    let hw = scan_hardware();
    let mut cards = Vec::new();
    for (fk, fl, entries) in [
        ("uncensored", "uncensored", UNCENSORED),
        ("standard", "standard", STANDARD),
    ] {
        // balanced: comfortable ctx (512K) within 75% budget
        if let Some(c) = build_card(
            &format!("{fk}-balanced"), fk, fl, "balanced", "Balanced", entries, &hw, 524_288, BALANCED_BUDGET,
        ) {
            cards.push(c);
        }
        // max that runs: 1M ctx within 92% budget
        if let Some(c) = build_card(
            &format!("{fk}-max"), fk, fl, "max", "Max", entries, &hw, 1_048_576, MAX_BUDGET,
        ) {
            cards.push(c);
        }
    }
    RecommendationSet { hardware: hw, cards }
}

/// Download every file of a recommendation card (skipping installed ones)
/// into `<install_root>/models/<family>/<quant>/`, mmproj into `models/<family>/`.
/// Returns the number of files queued.
pub fn queue_download(app: &tauri::AppHandle, card_id: &str) -> Result<usize, String> {
    let set = recommendations();
    let card = set.cards.iter().find(|c| c.id == card_id).ok_or("unknown card")?;
    let root = crate::config::settings().install_root;
    let mut queued = 0;
    for f in &card.files {
        if file_under_models(&root, &f.name, f.size_gb) {
            continue;
        }
        let dir = Path::new(&root).join(&f.rel_dir);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        super::downloads::add_uri_pair(
            app,
            &f.direct_url,
            &f.mirror_url,
            &f.name,
            &dir.to_string_lossy(),
        )?;
        queued += 1;
    }
    Ok(queued)
}

/// Write engine params so this recommendation becomes the active model.
/// Also queues the DFlash2 drafter pack if not present.
pub fn apply_recommendation(app_for_queue: &tauri::AppHandle, card_id: &str) -> Result<String, String> {
    let set = recommendations();
    let card = set.cards.iter().find(|c| c.id == card_id).ok_or("unknown card")?;
    if !card.installed {
        return Err("not installed yet — download first".into());
    }
    let root = crate::config::settings().install_root;
    let models = Path::new(&root).join("models");
    // locate the downloaded weights file
    let wname = &card.files[0].name;
    let weights_path = find_file(&models, wname).ok_or("weights file missing")?;
    let mm_name = card.files.iter().rev().find(|f| f.name == MMPROJ.0).map(|f| f.name.clone());
    let mm_path = mm_name.as_ref().and_then(|n| find_file(&models, n));
    // DFlash2 drafter (shared)
    let d2_dir = models.join("DFlash2");
    let d2_ok = DFLASH2_FILES.iter().all(|(n, gb)| {
        let p = d2_dir.join(n);
        let expect = (gb * 1e9) as u64;
        p.exists()
            && (expect < 1_000_000
                || p.metadata().map(|m| m.len() >= expect * 99 / 100).unwrap_or(false))
    });
    if !d2_ok {
        // auto-queue the drafter pack so the next restart uses DFlash2
        for (n, _gb) in DFLASH2_FILES {
            let _ = std::fs::create_dir_all(&d2_dir);
            let _ = super::downloads::add_uri_pair(
                app_for_queue,
                &format!("{HF_DIRECT}/{DFLASH2_REPO}/resolve/main/{n}"),
                &format!("{HF_MIRROR}/{DFLASH2_REPO}/resolve/main/{n}"),
                n,
                &d2_dir.to_string_lossy(),
            );
        }
    }
    let use_drafter = d2_ok;

    let mut p = crate::config::params();
    p.model_path = weights_path.to_string_lossy().into_owned();
    p.model_id = card.model_id.clone();
    p.ctx = card.ctx;
    p.vram_budget = card.vram_budget.clone();
    p.quant = "kv=fp8".into();
    p.moe_host_mb = 0;
    p.embed_host = true;
    p.drafter = use_drafter;
    if use_drafter {
        p.drafter_path = d2_dir.to_string_lossy().into_owned();
    }
    p.vision = mm_path.is_some();
    if let Some(mp) = &mm_path {
        p.vision_path = mp.to_string_lossy().into_owned();
    }
    crate::config::save_params(p)?;
    Ok(card.id.clone())
}

fn find_file(dir: &Path, name: &str) -> Option<PathBuf> {
    let rd = std::fs::read_dir(dir).ok()?;
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(hit) = find_file(&p, name) {
                return Some(hit);
            }
        } else if p.file_name().map(|f| f == name).unwrap_or(false) {
            return Some(p);
        }
    }
    None
}

#[tauri::command]
pub async fn get_recommendations() -> Result<RecommendationSet, String> {
    tauri::async_runtime::spawn_blocking(recommendations)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn download_recommendation(app: tauri::AppHandle, card_id: String) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || queue_download(&app, &card_id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn apply_model(app: tauri::AppHandle, card_id: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || apply_recommendation(&app, &card_id))
        .await
        .map_err(|e| e.to_string())?
}