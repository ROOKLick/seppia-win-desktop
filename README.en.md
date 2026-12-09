## License · 许可证

[![CC BY-NC-SA 4.0](docs/cc-by-nc-sa-4.0-88x31.png)](https://creativecommons.org/licenses/by-nc-sa/4.0/)

**This project is licensed under the [Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International Public License (CC BY-NC-SA 4.0)](https://creativecommons.org/licenses/by-nc-sa/4.0/legalcode.txt).**

- License deed: <https://creativecommons.org/licenses/by-nc-sa/4.0/>
- Full legal text: <https://creativecommons.org/licenses/by-nc-sa/4.0/legalcode.txt>
- The [LICENSE](LICENSE) file in this repository is a copy of the full legal text
- **Attribution (BY)** — you must give appropriate credit and link to the license
- **NonCommercial (NC)** — you may not use the material primarily for commercial advantage or monetary compensation
- **ShareAlike (SA)** — adaptations must be distributed under the same license

Third-party components (Seppia engine, Strata, aria2, Tauri, React, Vite, NSIS, Hugging Face model repositories, etc. — see "Third-party credits" at the bottom) keep their own licenses and terms, unaffected by this license.

---

# Seppia Desktop Launcher (Seppia-win-desktop)

> A graphical launcher / monitor / model manager for the local **Seppia** inference engine.
> Tauri 2 (Rust) + React 19 + TypeScript, industrial-cool UI, Simplified Chinese / Traditional Chinese / English (default Simplified Chinese).
> 中文版：[README.md](README.md)

![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-1f6feb)
![Tauri](https://img.shields.io/badge/Tauri-2-orange)
![React](https://img.shields.io/badge/React-19-61dafb)
![Rust](https://img.shields.io/badge/Rust-edition%202021-b7410e)
![Engine](https://img.shields.io/badge/Seppia-v0.5.0-22c55e)

## Screenshots

| Dashboard (live telemetry + current status) | Engine (full parameter panel) |
| :---: | :---: |
| ![Dashboard](docs/screenshots/01-dashboard.png) | ![Engine](docs/screenshots/02-engine.png) |

| Smart recommendations (hardware scan → 2 tiers × 2 families) | Downloads (one-click fetch, live progress) |
| :---: | :---: |
| ![Recommendations](docs/screenshots/03-recommendations.png) | ![Downloads](docs/screenshots/04-downloads-progress.png) |

| Console (unified log stream) | Settings (3 languages / theme / autostart / mirror) |
| :---: | :---: |
| ![Console](docs/screenshots/05-console.png) | ![Settings](docs/screenshots/06-settings.png) |


## Features

- **Industrial-cool UI**: graphite base + safety-orange accent, engineering grid background, square status lights, drafting corner marks; dark / light themes; default Simplified Chinese, switchable to 繁體中文 / English.
- **Live telemetry dashboard**: GPU utilization / VRAM / temperature / power, CPU / memory, decode speed (tok/s), KV context usage, request queue — prefers the engine's own `GET /v1/stats`; falls back to `nvidia-smi` + `sysinfo` when the engine is down. The top "current status" banner shows what the model is doing in real time (loading / generating / ready · idle / stopped / error), with a live speed estimate while generating.
- **Smart recommendations**: scans hardware on startup (GPU VRAM / RAM / disk / CPU) and recommends models by VRAM — **Balanced** (512K context, ≤75% VRAM budget) and **Max viable** (1M context, ≤92% budget) tiers, each with **abliterated** and **standard** families (4 recommendation cards); small-VRAM machines auto-step-down with clear prompts.
- **One-click downloads**: pulls from Hugging Face (`huggingface.co` primary + `hf-mirror.com` fallback, automatic source retry per task); aria2c driven over JSON-RPC (dedicated port 16810 + persistent token, **aria2c bundled with the installer**, no interference with other aria2 instances on the machine), multi-threaded, resumable, skips installed files; aria2 exits cleanly once the queue settles (and on app exit — no orphan background processes); auto-fetches the DFlash2 drafter and vision mmproj when applying a model. Raw archives (engine, updates) land in `<install root>\cache\`.
- **Full engine parameter management**: start / stop / restart seppia.exe + `/health` probe; exposes `--ctx`, `--vram-budget`, `--max-queue`, KV quantization, MoE host allocation, embed-host, drafter, vision, extra args; three presets (full 1M / daily 512K / light); all path fields use native dialogs; visible error banner + log file on start failure.
- **System tray + single instance + autostart**: tray-resident (show / quit), re-launch focuses the existing window; autostart via HKCU Run (off by default, settings toggle).
- **Engine self-deploy**: the Downloads page checks `engine\seppia.exe`; when missing, one click fetches the engine archive (GitHub Release direct + ghfast mirror fallback), then **auto-extracts** — locates the directory level holding `seppia.exe` inside the archive and moves that whole level into `engine\`, so it keeps working even if the engine archive layout changes.
- **Persistent config**: `config.json` auto-created **next to the executable** (install dir; language / default view / autostart / mirror toggle / install root / engine params), no %APPDATA%; no machine-specific hardcoded paths.
- **Chinese NSIS installer**: Simplified Chinese wizard with a license page (full CC BY-NC-SA 4.0 text) and a third-party open-source credits page, install-path selection, per-user install (no admin required).

## Recommendations: how it works

`src-tauri/src/catalog.rs` holds a declarative model catalog (sizes measured from the Hugging Face API); the algorithm:

```
VRAM needed(quant, ctx) = shard1 weights GB + 24GB × (ctx / 1M)   ← KV fp8 anchor, measured
                          + 2.5GB                                 ← DFlash2 + mmproj + CUDA overhead
Balanced  = best quality with need ≤ 75% × total VRAM (ctx 512K)
Max viable = best quality with need ≤ 92% × total VRAM (ctx 1M)
```

| Family | Hugging Face repository | Quantization ladder (measured sizes) |
|---|---|---|
| Abliterated | `SC117/Qwen4-35B-A3B-abliterated-UD-GGUF` | UD-IQ2_XS 24.5G → UD-Q8_K_XL 62.3G (9 rungs) |
| Standard | `unsloth/Qwen4-35B-A3B-GGUF` | same + Q8_0 / BF16 |
| Drafter | `RadixArk/Qwen4-35B-A3B-Dflash2` | 790 MB (attached automatically) |

The n-gram table (shard2) is streamed from host RAM by the engine and does not occupy VRAM (Seppia design), so the estimate counts only shard1 weights + KV. To add a model rung locally: append a `QuantEntry` to the `UNCENSORED` / `STANDARD` arrays.

## Architecture

```
┌─ frontend/  React 19 + Vite 6 + TypeScript
│   src/app      shell (hash router / theme / language / telemetry polling)
│   src/screens  Dashboard · Engine · Downloads · Console · Settings · Setup wizard
│   src/lib      api.ts (Tauri invoke bridge) · i18n · store · design tokens
│   src/components  ui primitives + PathInput (native path dialogs)
│
└─ src-tauri/  Rust (Tauri 2)
    main.rs      tray · single instance · command registration
    catalog.rs   hardware scan + model catalog + 2-tier recommendations + apply/download orchestration
    monitor.rs   telemetry (/v1/stats → nvidia-smi/sysinfo fallback)
    engine.rs    seppia.exe process control + /health
    downloads.rs aria2c JSON-RPC manager
    config.rs    persistent config + autostart registry
    state.rs     managed state
```

Ports:

| Port | Purpose |
|---|---|
| 8003 | Seppia engine (OpenAI-compatible `/v1`, default) |
| 16810 | aria2c JSON-RPC (dedicated to this app; avoids the common 6800/6810 range) |
| 1420 | Vite dev server (development only) |

## Build & run

Prerequisites: Windows 10/11 x64, [Rust](https://rustup.rs) (stable, MSVC), Node.js ≥ 20, WebView2 Runtime. The engine binary (seppia.exe) is not in this repository — deploy it to `<install root>\engine\` beforehand.

```bash
# Development (two terminals)
cd frontend
npm install
npm run dev            # vite http://localhost:1420
cd ../src-tauri
cargo tauri dev        # or npx tauri dev

# One-shot release build (output build\bin\seppia-desktop.exe, cache build\target)
build\build.bat

# Or manually:
cd frontend && npm run build
cd ../src-tauri
cargo build --release  # → build\target\release\seppia-desktop.exe
```

Chinese NSIS installer (output `installer\Seppia-win-desktop_v0.1b_x64-setup.exe`):

```bash
installer\build-installer.bat
```

Installer wizard: Welcome → **License (full CC BY-NC-SA 4.0 text)** → **Third-party open-source credits** → **Install path** → Install → Finish; Simplified Chinese UI, per-user install (no admin).

Post-install directory layout (install root can be changed in Settings):

```
<install root>\
├── engine\           # seppia.exe + CUDA runtime (deployed separately or auto-fetched)
├── models\
│   ├── <family>\<quant>\*.gguf
│   └── DFlash2\      # drafter acceleration model
└── (config.json lives next to the executable)
```

## Known limits & roadmap

Current version (v0.1b Beta), verified: telemetry / recommendations / downloads / engine start-stop / engine fetch + adaptive extraction / path pickers / tray / autostart / live speed estimate / NSIS installer (auto zh/en, aria2c bundled). In progress:

- Launcher self-update (GitHub Release latest comparison + SHA256; the engine fetch/extract pipeline is ready, being ported to the launcher itself)
- Crash dialog asking restart / quit
- Console wired to the engine's real log stream (`/v1/logs`)
- Setup wizard apikey field
- App icon is a placeholder (brand icon pending)

## Third-party credits

Open-source projects this project uses or references (each keeps its own license):

| Component | Purpose | Repository |
|---|---|---|
| Seppia | Inference engine (C++20 + CUDA, 1M context on one GPU) | <https://github.com/sfumato-ai/seppia> |
| Strata | UI design baseline (design tokens / component kit / icons / font), MIT | <https://github.com/Niko1221/Strata> |
| aria2 | Multi-threaded downloader (JSON-RPC controlled) | <https://github.com/aria2/aria2> |
| Tauri | Desktop app framework, MIT / Apache-2.0 | <https://github.com/tauri-apps/tauri> |
| React | UI framework, MIT | <https://github.com/facebook/react> |
| Vite | Build tool, MIT | <https://github.com/vitejs/vite> |
| NSIS | Installer, Zlib | <https://github.com/kichik/nsis> |
| Qwen4-35B-A3B abliterated | Model repository (Hugging Face) | <https://huggingface.co/SC117/Qwen4-35B-A3B-abliterated-UD-GGUF> |
| Qwen4-35B-A3B standard | Model repository (Hugging Face) | <https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF> |
| Qwen4-35B-A3B DFlash2 | Drafter model (Hugging Face) | <https://huggingface.co/RadixArk/Qwen4-35B-A3B-Dflash2> |

## License

See the "License · 许可证" block at the top of this file (CC BY-NC-SA 4.0, Copyright (c) 2026 Seppia-win-desktop contributors).
