import type { DlItem, EngineInfo, MonitorInfo } from './store';

/* Data layer. Phase 1 returns realistic mock data (so the dashboard looks live);
 * Phase 2 swaps the bodies for Tauri `invoke(...)` calls to the Rust backend —
 * the signatures stay identical, so no screen changes. Every function is async
 * and returns the same shape whether mocked or native. */

const hasTauri = (): boolean =>
  typeof window !== 'undefined' && '__TAURI__' in (window as unknown as Record<string, unknown>);

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke: vi } = await import('@tauri-apps/api/core');
  return vi<T>(cmd, args);
}

// small jitter so the monitor looks live during the mock phase
const jitter = (base: number, amp: number): number =>
  Math.max(0, base + (Math.random() - 0.5) * 2 * amp);

let mockStart = Date.now();

export async function getMonitor(): Promise<MonitorInfo> {
  if (hasTauri()) return invoke<MonitorInfo>('get_monitor');
  const t = (Date.now() - mockStart) / 1000;
  // Simulate a real work cycle: ~6s of generation every ~22s, otherwise idle.
  const cycle = t % 22;
  const active = cycle < 6;
  const burst = active ? Math.min(1, (6 - cycle) / 1.2, cycle / 0.8) : 0; // ramp in/out
  return {
    gpuName: 'NVIDIA RTX PRO 6000 Blackwell',
    gpuUtil: Math.round(active ? jitter(78, 8) : jitter(24, 6)),
    vramUsedGB: +(jitter(active ? 84 : 80, 1.2)).toFixed(1),
    vramTotalGB: 96,
    gpuTempC: Math.round(jitter(active ? 72 : 63, 3)),
    gpuPowerW: Math.round(jitter(active ? 420 : 260, 35)),
    gpuPowerCapW: 600,
    cpuPct: Math.round(jitter(active ? 30 : 14, 6)),
    ramTotalGB: 128,
    tokPerSec: active ? Math.round(jitter(126, 7)) : 0,
    liveTokPerSec: active ? Math.round(jitter(126, 7)) : 0,
    ctxUsed: Math.round(jitter(active ? 62000 : 44000, 3000)),
    ctxTotal: 262144,
    queueWaiting: active && burst > 0.5 && Math.random() < 0.35 ? 1 : 0,
    queueRunning: active ? 1 : 0,
    queueMax: 4,
  };
}

export async function getEngine(): Promise<EngineInfo> {
  if (hasTauri()) return invoke<EngineInfo>('get_engine');
  return {
    status: 'running',
    phase: 'serving',
    model: 'Qwen4-35B-A3B-abliterated · UD-Q8_K_XL',
    port: 8003,
    version: 'v0.5.0',
    url: 'http://127.0.0.1:8003',
  };
}

export async function enginePresent(): Promise<boolean> {
  if (hasTauri()) return invoke<boolean>('engine_present');
  return true;
}

export async function downloadEngine(): Promise<void> {
  if (hasTauri()) return invoke('download_engine');
}

export async function extractEngine(): Promise<string> {
  if (hasTauri()) return invoke<string>('extract_engine');
  return 'ok';
}

export async function aria2Quit(): Promise<void> {
  if (hasTauri()) return invoke('aria2_quit');
}

export async function getDownloads(): Promise<DlItem[]> {
  if (hasTauri()) return invoke<DlItem[]>('list_downloads');
  return [];
}

export async function startEngine(): Promise<void> {
  if (hasTauri()) return invoke('start_engine');
}
export async function stopEngine(): Promise<void> {
  if (hasTauri()) return invoke('stop_engine');
}
export async function restartEngine(): Promise<void> {
  if (hasTauri()) return invoke('restart_engine');
}

export async function addDownload(url: string, name: string): Promise<void> {
  if (hasTauri()) return invoke('add_download', { url, name });
}

export interface Settings {
  language: string;
  view: string;
  autostart: boolean;
  mirror: boolean;
  installRoot: string;
  port: number;
}

export async function getSettings(): Promise<Settings> {
  if (hasTauri()) return invoke<Settings>('get_settings');
  return {
    language: 'zh-cn',
    view: 'dashboard',
    autostart: false,
    mirror: true,
    installRoot: '',
    port: 8003,
  };
}

export async function saveSettings(s: Settings): Promise<void> {
  if (hasTauri()) return invoke('save_settings', { settings: s });
}

/* ---- engine parameters (Phase 2: real values from config.json via Tauri) ---- */
import type { LogLine, Params } from './store';
import { pushLog } from './store';

export const PRESETS: Record<string, Partial<Params>> = {
  full: { ctx: 1048576, vramBudget: '78gb', maxQueue: 4, quant: 'kv=fp8' },
  daily: { ctx: 524288, vramBudget: '48gb', maxQueue: 4, quant: 'kv=fp8' },
  lite: { ctx: 131072, vramBudget: '24gb', maxQueue: 2, quant: 'kv=q8_0' },
};

export async function getParams(): Promise<Params> {
  if (hasTauri()) return invoke<Params>('get_params');
  return {
    preset: 'full',
    port: 8003,
    modelPath: '',
    modelId: 'Qwen4-35B-A3B-abliterated',
    ctx: 1048576,
    vramBudget: '78gb',
    quant: 'kv=fp8',
    maxQueue: 4,
    moeHostMb: 0,
    host: '127.0.0.1',
    embedHost: true,
    drafter: true,
    drafterPath: '',
    vision: true,
    visionPath: '',
    extraArgs: '',
  };
}

export async function saveParams(p: Params): Promise<void> {
  if (hasTauri()) return invoke('save_params', { params: p });
}

/* ---- mock log stream (Phase 2: Rust backend pushes real engine logs) ---- */
let logFeedTimer = 0;
const MOCK_LINES: [LogLine['level'], string][] = [
  ['info', '[health] GET /health 200 · uptime 3h 12m'],
  ['ok', '[gpu] util steady · vram within budget'],
  ['info', '[queue] waiting 0 · running 0 · max 4'],
  ['info', '[aria2] RPC alive · port 6800 · no active transfers'],
  ['ok', '[engine] heartbeat ok · 123 tok/s'],
  ['info', '[sys] RAM 41.2/128 GB · CPU 18%'],
  ['warn', '[disk] G: free space below 20%'],
  ['info', '[health] GET /health 200 · slots 1/1 busy'],
];
let mockIdx = 0;
export function startLogFeed(): void {
  if (logFeedTimer) return;
  pushLog('ok', '[launcher] UI ready · engine attached :8003');
  logFeedTimer = window.setInterval(() => {
    const [lvl, text] = MOCK_LINES[mockIdx++ % MOCK_LINES.length];
    pushLog(lvl, text);
  }, 2600);
}
/* ---- native path picker (Tauri dialog plugin) ---- */
export interface PickOpts {
  directory?: boolean;
  filters?: { name: string; extensions: string[] }[];
  defaultPath?: string;
  title?: string;
}

export async function pickPath(opts: PickOpts = {}): Promise<string | null> {
  if (!hasTauri()) return null;
  const { open } = await import('@tauri-apps/plugin-dialog');
  const res = await open({
    directory: opts.directory ?? false,
    multiple: false,
    title: opts.title,
    defaultPath: opts.defaultPath,
    filters: opts.filters,
  });
  return typeof res === 'string' ? res : null;
}

/* ---- smart recommendations (Phase 2: real catalog via Tauri) ---- */
export interface RecFile {
  name: string;
  sizeGB: number;
  directUrl: string;
  mirrorUrl: string;
  relDir: string;
}
export interface RecCard {
  id: string;
  family: string;
  familyLabel: string;
  tier: string;
  tierLabel: string;
  repo: string;
  quant: string;
  modelId: string;
  ctx: number;
  weightsGB: number;
  vramNeededGB: number;
  vramBudget: string;
  totalGB: number;
  diskOk: boolean;
  installed: boolean;
  active: boolean;
  files: RecFile[];
}
export interface RecSet {
  hardware: {
    gpuName: string;
    vramTotalGB: number;
    ramTotalGB: number;
    diskFreeGB: number;
    cpuCores: number;
  };
  cards: RecCard[];
}

const MOCK_RECS: RecSet = {
  hardware: {
    gpuName: 'NVIDIA RTX PRO 6000 Blackwell',
    vramTotalGB: 95.6,
    ramTotalGB: 127.9,
    diskFreeGB: 337.5,
    cpuCores: 16,
  },
  cards: [
    { id: 'uncensored-balanced', family: 'uncensored', familyLabel: 'Uncensored', tier: 'balanced', tierLabel: 'Balanced', repo: 'SC117/Qwen4-35B-A3B-abliterated-UD-GGUF', quant: 'UD-Q8_K_XL', modelId: 'Qwen4-35B-A3B-abliterated', ctx: 524288, weightsGB: 40.5, vramNeededGB: 55.0, vramBudget: '61gb', totalGB: 63.2, diskOk: true, installed: true, active: true, files: [] },
    { id: 'uncensored-max', family: 'uncensored', familyLabel: 'Uncensored', tier: 'max', tierLabel: 'Max', repo: 'SC117/Qwen4-35B-A3B-abliterated-UD-GGUF', quant: 'UD-Q8_K_XL', modelId: 'Qwen4-35B-A3B-abliterated', ctx: 1048576, weightsGB: 40.5, vramNeededGB: 67.0, vramBudget: '73gb', totalGB: 63.2, diskOk: true, installed: true, active: true, files: [] },
    { id: 'standard-balanced', family: 'standard', familyLabel: 'Standard', tier: 'balanced', tierLabel: 'Balanced', repo: 'unsloth/Qwen4-35B-A3B-GGUF', quant: 'UD-Q8_K_XL', modelId: 'Qwen4-35B-A3B', ctx: 524288, weightsGB: 40.5, vramNeededGB: 55.0, vramBudget: '61gb', totalGB: 63.2, diskOk: true, installed: false, active: false, files: [] },
    { id: 'standard-max', family: 'standard', familyLabel: 'Standard', tier: 'max', tierLabel: 'Max', repo: 'unsloth/Qwen4-35B-A3B-GGUF', quant: 'UD-Q8_K_XL', modelId: 'Qwen4-35B-A3B', ctx: 1048576, weightsGB: 40.5, vramNeededGB: 67.0, vramBudget: '73gb', totalGB: 63.2, diskOk: true, installed: false, active: false, files: [] },
  ],
};

export async function getRecommendations(): Promise<RecSet> {
  if (hasTauri()) return invoke<RecSet>('get_recommendations');
  return MOCK_RECS;
}

export async function downloadRecommendation(cardId: string): Promise<number> {
  if (hasTauri()) return invoke<number>('download_recommendation', { cardId });
  return 0;
}

export async function applyModel(cardId: string): Promise<string> {
  if (hasTauri()) return invoke<string>('apply_model', { cardId });
  return cardId;
}
