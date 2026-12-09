import { useSyncExternalStore } from 'react';

/* Minimal store for the Seppia launcher — a tiny useSyncExternalStore-based
 * container (no external state lib). Selectors must return primitives or stable
 * references (the same object from `state`), which is how ui.tsx uses it
 * (s.toasts, s.actionError). Phase 1 is filled with mock data; Phase 2 swaps the
 * data source to Tauri `invoke` calls without touching the UI. */

export interface Toast {
  id: string;
  tone: 'info' | 'success' | 'warn' | 'error';
  title?: string;
  body?: string;
  action?: { label: string; run: () => void };
  leaving?: boolean;
}

export interface ActionErrorInfo {
  label: string;
  message: string;
  retry: () => void;
}

export interface EngineInfo {
  status: 'stopped' | 'starting' | 'running' | 'error';
  phase: string;
  model: string;
  port: number;
  version: string;
  url: string;
}

export interface MonitorInfo {
  gpuName: string;
  gpuUtil: number;
  vramUsedGB: number;
  vramTotalGB: number;
  gpuTempC: number;
  gpuPowerW: number;
  gpuPowerCapW: number;
  cpuPct: number;
  ramTotalGB: number;
  tokPerSec: number;
  liveTokPerSec: number;
  ctxUsed: number;
  ctxTotal: number;
  queueWaiting: number;
  queueRunning: number;
  queueMax: number;
}

export interface DlItem {
  gid: string;
  url: string;
  name: string;
  totalBytes: number;
  completedBytes: number;
  status: string;
}

export interface LogLine {
  id: number;
  ts: string;
  level: 'info' | 'ok' | 'warn' | 'error';
  text: string;
}

export interface Params {
  preset: string;
  port: number;
  modelPath: string;
  modelId: string;
  ctx: number;
  vramBudget: string;
  quant: string;
  maxQueue: number;
  moeHostMb: number;
  host: string;
  embedHost: boolean;
  drafter: boolean;
  drafterPath: string;
  vision: boolean;
  visionPath: string;
  extraArgs: string;
}

export interface AppState {
  route: string;
  language: string;
  theme: 'dark' | 'light';
  engine: EngineInfo | null;
  monitor: MonitorInfo | null;
  downloads: DlItem[];
  logs: LogLine[];
  params: Params | null;
  toasts: Toast[];
  actionError: ActionErrorInfo | null;
  settings: Record<string, unknown>;
  /** Strata-kit PreviewBadge reads `library?.mode`; unused here, kept for type compat. */
  library?: { mode?: string } | null;
}

let state: AppState = {
  route: 'dashboard',
  language: 'zh-cn',
  theme: 'dark',
  engine: null,
  monitor: null,
  downloads: [],
  logs: [],
  params: null,
  toasts: [],
  actionError: null,
  settings: {},
};

const subs = new Set<() => void>();
function emit() {
  for (const fn of subs) fn();
}

export function getState(): AppState {
  return state;
}

export function setState(
  patch: Partial<AppState> | ((s: AppState) => Partial<AppState>),
): void {
  const p = typeof patch === 'function' ? patch(state) : patch;
  state = { ...state, ...p };
  emit();
}

function subscribe(fn: () => void): () => void {
  subs.add(fn);
  return () => {
    subs.delete(fn);
  };
}

export function useStore<T>(selector: (s: AppState) => T): T {
  return useSyncExternalStore(
    subscribe,
    () => selector(state),
    () => selector(state),
  );
}

/* ---- toasts ---- */
let toastSeq = 0;
export function pushToast(
  tone: Toast['tone'],
  title?: string,
  body?: string,
): string {
  const id = 't' + ++toastSeq;
  setState((s) => ({ toasts: [...s.toasts, { id, tone, title, body }] }));
  window.setTimeout(() => dismissToast(id), 6000);
  return id;
}
export function dismissToast(id: string): void {
  setState((s) => ({
    toasts: s.toasts.map((t) => (t.id === id ? { ...t, leaving: true } : t)),
  }));
  window.setTimeout(
    () => setState((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),
    220,
  );
}
export function holdToast(_id: string): void {}
export function releaseToast(id: string): void {
  dismissToast(id);
}

/* ---- action error banner ---- */
export function setActionError(e: ActionErrorInfo | null): void {
  setState({ actionError: e });
}
export function dismissActionError(): void {
  setState({ actionError: null });
}

/* ---- log stream (bounded ring buffer, max 500) ---- */
let logSeq = 0;
export function pushLog(level: LogLine['level'], text: string): void {
  const ts = new Date().toLocaleTimeString('en-GB');
  setState((s) => ({
    logs: [...s.logs.slice(-499), { id: ++logSeq, ts, level, text }],
  }));
}
export function clearLogs(): void {
  setState({ logs: [] });
}