import { useEffect, useState } from 'react';
import { ActionError, Btn, Field, Panel, PanelHead, Pill, Seg } from '../components/ui';
import { PathInput } from '../components/PathInput';
import { pushToast, setActionError, setState, useStore, type Params } from '../lib/store';
import { tr, trStatus } from '../lib/i18n';
import { PRESETS, getParams, restartEngine, saveParams, startEngine, stopEngine } from '../lib/api';

async function engineAction(act: 'start' | 'stop' | 'restart'): Promise<void> {
  try {
    if (act === 'start') await startEngine();
    else if (act === 'stop') await stopEngine();
    else await restartEngine();
    setActionError(null);
  } catch (e) {
    const msg = String(e instanceof Error ? e.message : e);
    const title = act === 'start' ? tr('Start failed') : act === 'stop' ? tr('Stop failed') : tr('Restart failed');
    pushToast('error', title, msg);
    setActionError({ label: tr('Engine action failed'), message: msg, retry: () => void engineAction(act) });
  }
}

function Toggle({ on, onChange, label }: { on: boolean; onChange: (v: boolean) => void; label: string }) {
  return (
    <button
      type="button"
      className="st-toggle"
      role="switch"
      aria-checked={on}
      aria-label={label}
      onClick={() => onChange(!on)}
    />
  );
}

export function EngineScreen() {
  const engine = useStore((s) => s.engine);
  const params = useStore((s) => s.params);
  const [form, setForm] = useState<Params | null>(params);
  const [showAdv, setShowAdv] = useState(false);
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    if (!form) void getParams().then((p) => { setForm(p); setState({ params: p }); });
  }, [form]);

  if (!form) {
    return (
      <div className="screen">
        <p className="screen__sub">{tr('Loading…')}</p>
      </div>
    );
  }

  const status = engine?.status ?? 'stopped';
  const running = status === 'running';
  const set = <K extends keyof Params>(k: K, v: Params[K]) => {
    setForm((f) => (f ? { ...f, [k]: v } : f));
    setSaved(false);
  };
  const applyPreset = (name: string) => {
    setForm((f) => (f ? { ...f, preset: name, ...PRESETS[name] } : f));
    setSaved(false);
  };
  const save = () => {
    void saveParams(form);
    setState({ params: form });
    setSaved(true);
  };

  return (
    <div className="screen">
      <div className="screen__head">
        <h1 className="screen__title">{tr('Engine')}</h1>
        <p className="screen__sub">
          Seppia {engine?.version ?? ''} · {form.modelId}
        </p>
      </div>

      <div className="stack">
        {/* service control */}
        <ActionError />
        <Panel>
          <div className="row" style={{ padding: '4px 2px' }}>
            <Pill tone={running ? 'accent' : status === 'error' ? 'danger' : 'plain'} dot>
              {trStatus(status)}
            </Pill>
            <span style={{ fontSize: 'var(--st-fs-sm)', color: 'var(--st-ink-muted)' }}>
              {engine?.url ?? '—'}
            </span>
            <span className="spacer" />
            <Btn variant="primary" icon={running ? 'stop' : 'play'} onClick={() => void engineAction(running ? 'stop' : 'start')}>
              {running ? tr('Stop') : tr('Start')}
            </Btn>
            <Btn variant="secondary" icon="refresh" onClick={() => void engineAction('restart')}>
              {tr('Restart')}
            </Btn>
          </div>
        </Panel>

        {/* presets + model */}
        <Panel>
          <PanelHead title={tr('Model')} icon="models" sub={tr('preset · model · identity')} />
          <div style={{ padding: '8px 2px' }} className="stack">
            <div className="row">
              <span style={{ fontSize: 'var(--st-fs-sm)', color: 'var(--st-ink-muted)', minWidth: 90 }}>
                {tr('Presets')}
              </span>
              <Seg
                value={form.preset}
                options={[
                  { value: 'full', label: tr('Full 1M') },
                  { value: 'daily', label: tr('Daily 512K') },
                  { value: 'lite', label: tr('Lite') },
                ]}
                onChange={applyPreset}
                ariaLabel="preset"
              />
            </div>
            <div className="row">
              <span style={{ fontSize: 'var(--st-fs-sm)', color: 'var(--st-ink-muted)', minWidth: 90 }}>
                {tr('Model')}
              </span>
              <div style={{ flex: 1 }}>
                <PathInput
                  value={form.modelPath}
                  onChange={(v) => set('modelPath', v)}
                  pick={{ filters: [{ name: 'GGUF model', extensions: ['gguf'] }], defaultPath: form.modelPath || undefined, title: tr('Model') }}
                />
              </div>
            </div>
            <div className="row">
              <span style={{ fontSize: 'var(--st-fs-sm)', color: 'var(--st-ink-muted)', minWidth: 90 }}>
                {tr('Model ID')}
              </span>
              <div style={{ width: 320 }}>
                <input className="st-input" value={form.modelId} onChange={(e) => set('modelId', e.target.value)} />
              </div>
            </div>
          </div>
        </Panel>

        {/* runtime parameters */}
        <Panel>
          <PanelHead title={tr('Runtime')} icon="sliders" sub={tr('serve flags')} />
          <div className="grid grid--3" style={{ padding: '8px 2px' }}>
            <Field label="--ctx" hint={tr('context window')}>
              <input className="st-input" type="number" value={form.ctx} onChange={(e) => set('ctx', Number(e.target.value))} />
            </Field>
            <Field label="--vram-budget" hint={tr('GPU memory cap')}>
              <input className="st-input" value={form.vramBudget} onChange={(e) => set('vramBudget', e.target.value)} />
            </Field>
            <Field label="--max-queue" hint={tr('queued jobs')}>
              <input className="st-input" type="number" value={form.maxQueue} onChange={(e) => set('maxQueue', Number(e.target.value))} />
            </Field>
            <Field label="--moe-host-mb" hint={tr('0 = all experts in VRAM')}>
              <input className="st-input" type="number" value={form.moeHostMb} onChange={(e) => set('moeHostMb', Number(e.target.value))} />
            </Field>
            <Field label="--port">
              <input className="st-input" type="number" value={form.port} onChange={(e) => set('port', Number(e.target.value))} />
            </Field>
            <Field label="--host">
              <input className="st-input" value={form.host} onChange={(e) => set('host', e.target.value)} />
            </Field>
          </div>

          <div style={{ padding: '0 2px 8px' }} className="stack">
            <div className="row">
              <span style={{ fontSize: 'var(--st-fs-sm)', color: 'var(--st-ink-muted)', minWidth: 150 }}>
                --embed-host
              </span>
              <Toggle on={form.embedHost} onChange={(v) => set('embedHost', v)} label="embed-host" />
            </div>
            <div className="row">
              <span style={{ fontSize: 'var(--st-fs-sm)', color: 'var(--st-ink-muted)', minWidth: 150 }}>
                --drafter dflash2
              </span>
              <Toggle on={form.drafter} onChange={(v) => set('drafter', v)} label="drafter" />
              {form.drafter && (
                <div style={{ flex: 1 }}>
                  <PathInput
                    value={form.drafterPath}
                    onChange={(v) => set('drafterPath', v)}
                    pick={{ directory: true, defaultPath: form.drafterPath || undefined, title: tr('Drafter') }}
                  />
                </div>
              )}
            </div>
            <div className="row">
              <span style={{ fontSize: 'var(--st-fs-sm)', color: 'var(--st-ink-muted)', minWidth: 150 }}>
                --vision
              </span>
              <Toggle on={form.vision} onChange={(v) => set('vision', v)} label="vision" />
              {form.vision && (
                <div style={{ flex: 1 }}>
                  <PathInput
                    value={form.visionPath}
                    onChange={(v) => set('visionPath', v)}
                    pick={{ filters: [{ name: 'GGUF model', extensions: ['gguf'] }], defaultPath: form.visionPath || undefined, title: tr('Vision') }}
                  />
                </div>
              )}
            </div>
          </div>

          <details className="st-collapse" open={showAdv} onToggle={(e) => setShowAdv((e.target as HTMLDetailsElement).open)}>
            <summary>
              {tr('Advanced')}
              <span className="st-chev">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <path d="m6 9 6 6 6-6" />
                </svg>
              </span>
            </summary>
            <div className="st-collapse__body stack">
              <Field label="--quant" hint={tr('kv cache quantization, e.g. kv=fp8')}>
                <input className="st-input" value={form.quant} onChange={(e) => set('quant', e.target.value)} />
              </Field>
              <Field label={tr('Extra args')} hint={tr('appended verbatim to the serve command')}>
                <textarea className="st-input" style={{ height: 72, padding: 10, resize: 'vertical' }} value={form.extraArgs} onChange={(e) => set('extraArgs', e.target.value)} />
              </Field>
            </div>
          </details>

          <div className="row" style={{ padding: '12px 2px 2px' }}>
            {saved && (
              <span style={{ fontSize: 'var(--st-fs-sm)', color: 'var(--st-accent)' }}>✓ {tr('Saved')}</span>
            )}
            <span className="spacer" />
            <Btn variant="primary" icon="check" onClick={save}>
              {tr('Save')}
            </Btn>
          </div>
        </Panel>
      </div>
    </div>
  );
}