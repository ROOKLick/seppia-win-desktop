import { ActionError, Bar, Btn, Metric, MetricGrid, Panel, PanelHead } from '../components/ui';
import { pushToast, setActionError, setState, useStore } from '../lib/store';
import { tr } from '../lib/i18n';
import { restartEngine, startEngine, stopEngine } from '../lib/api';

const clamp = (n: number): number => Math.max(0, Math.min(100, n));

/* Engine service actions — failures must be visible, not swallowed:
   a toast reports, the retryable error banner offers the same action again. */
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

/* Derive what the model is doing RIGHT NOW from live engine + queue data. */
type Activity = { label: string; detail: string; tone: 'accent' | 'info' | 'warn' | 'danger' | 'plain' };
function currentActivity(
  status: string,
  m: { queueRunning: number; queueWaiting: number; tokPerSec: number },
): Activity {
  if (status === 'starting')
    return { label: tr('Loading'), detail: tr('loading weights into VRAM…'), tone: 'warn' };
  if (status === 'error')
    return { label: tr('Error'), detail: tr('engine error, see console log'), tone: 'danger' };
  if (status !== 'running')
    return { label: tr('Stopped'), detail: tr('engine not running, click start'), tone: 'plain' };
  // queueRunning is the engine's live flag; tokPerSec is the last completed
  // request's speed (seppia exposes no live decode speed) and must not keep
  // the banner stuck in "Generating" after a request finishes.
  if (m.queueRunning > 0) {
    const parts: string[] = [];
    parts.push(tr('{0} request generating', [m.queueRunning]));
    if (m.queueWaiting > 0) parts.push(tr('{0} queued', [m.queueWaiting]));
    // tokPerSec is the live engine figure (live.tokens/live.s) while
    // generating, the real measured speed once the request completes.
    if (m.tokPerSec > 0) parts.push(`${m.tokPerSec} tok/s`);
    return { label: tr('Generating'), detail: parts.join(' · '), tone: 'accent' };
  }
  return { label: tr('Ready · idle'), detail: tr('model loaded, waiting for requests'), tone: 'info' };
}

export function Dashboard() {
  const m = useStore((s) => s.monitor);
  const engine = useStore((s) => s.engine);
  const logs = useStore((s) => s.logs);

  if (!m) {
    return (
      <div className="screen">
        <p className="screen__sub">{tr('Loading…')}</p>
      </div>
    );
  }

  const vramPct = clamp((m.vramUsedGB / m.vramTotalGB) * 100);
  const powerPct = clamp((m.gpuPowerW / m.gpuPowerCapW) * 100);
  const ctxPct = clamp((m.ctxUsed / m.ctxTotal) * 100);
  const status = engine?.status ?? 'stopped';
  const running = status === 'running';
  const activity = currentActivity(status, m);

  return (
    <div className="screen">
      <div className="screen__head">
        <h1 className="screen__title">{tr('Dashboard')}</h1>
        <p className="screen__sub">{m.gpuName}</p>
      </div>

      <div className="stack">
        <ActionError />
        <div className="now-panel" data-tone={activity.tone}>
        <Panel>
          <div className="row" style={{ padding: '8px 4px', gap: 16 }}>
            <span className="now-dot" data-tone={activity.tone} />
            <div style={{ minWidth: 0, flex: 1 }}>
              <div className="now-label">{activity.label}</div>
              <div className="now-detail">
                {engine?.model ? `${engine.model} · ${activity.detail}` : activity.detail}
              </div>
            </div>
            <Btn
              size="sm"
              variant="secondary"
              icon={running ? 'stop' : 'play'}
              onClick={() => void engineAction(running ? 'stop' : 'start')}
            >
              {running ? tr('Stop') : tr('Start')}
            </Btn>
            <Btn size="sm" variant="secondary" icon="refresh" onClick={() => void engineAction('restart')}>
              {tr('Restart')}
            </Btn>
          </div>
        </Panel>
        </div>

        <MetricGrid min={190}>
          <Metric
            label={tr('GPU')}
            value={String(m.gpuUtil)}
            unit="%"
            icon="gpu"
            spark={<Bar value={m.gpuUtil} tone={m.gpuUtil > 85 ? 'warn' : 'accent'} size="sm" />}
          />
          <Metric
            label={tr('VRAM')}
            value={m.vramUsedGB.toFixed(1)}
            unit={`/ ${m.vramTotalGB} GB`}
            icon="disk"
            spark={<Bar value={vramPct} tone={vramPct > 85 ? 'warn' : 'accent'} size="sm" />}
          />
          <Metric
            label={tr('Temperature')}
            value={String(m.gpuTempC)}
            unit="°C"
            icon="thermometer"
            spark={<Bar value={clamp(m.gpuTempC)} tone={m.gpuTempC > 80 ? 'danger' : 'info'} size="sm" />}
          />
          <Metric
            label={tr('Power')}
            value={String(m.gpuPowerW)}
            unit={`/ ${m.gpuPowerCapW} W`}
            icon="bolt"
            spark={<Bar value={powerPct} tone="info" size="sm" />}
          />
          <Metric
            label="CPU"
            value={String(m.cpuPct)}
            unit="%"
            icon="cpu"
            spark={<Bar value={m.cpuPct} tone="info" size="sm" />}
          />
          <Metric label={tr('RAM')} value={String(m.ramTotalGB)} unit="GB" icon="computer" />
          <Metric
            label={tr('Speed')}
            value={String(m.tokPerSec)}
            unit="tok/s"
            icon="activity"
          />
          <Metric
            label={tr('Context')}
            value={(m.ctxUsed / 1024).toFixed(0)}
            unit={`/ ${(m.ctxTotal / 1024).toFixed(0)} K`}
            icon="layers"
            spark={<Bar value={ctxPct} tone="accent" size="sm" />}
          />
        </MetricGrid>

        <div className="grid grid--2">
          <Panel>
            <PanelHead title={tr('Engine')} icon="engine" sub={engine?.version ?? ''} />
            <div className="stack" style={{ padding: '4px 2px', gap: 10 }}>
              <InfoRow label={tr('Model')} value={engine?.model ?? '—'} />
              <InfoRow label={tr('Endpoint')} value={engine?.url ?? '—'} />
              <InfoRow
                label={tr('Queue')}
                value={`${m.queueWaiting} / ${m.queueRunning} / ${m.queueMax}`}
              />
            </div>
          </Panel>
          <Panel>
            <PanelHead title={tr('System')} icon="computer" sub={m.gpuName} />
            <div className="stack" style={{ padding: '4px 2px', gap: 10 }}>
              <InfoRow label={tr('VRAM')} value={`${m.vramUsedGB.toFixed(1)} / ${m.vramTotalGB} GB`} />
              <InfoRow label={tr('GPU')} value={`${m.gpuUtil}% · ${m.gpuTempC}°C · ${m.gpuPowerW}W`} />
              <InfoRow label={tr('RAM')} value={`${m.ramTotalGB} GB`} />
            </div>
          </Panel>
        </div>

        <Panel>
          <PanelHead
            title={tr('Recent activity')}
            icon="activity"
            right={
              <Btn size="sm" variant="ghost" onClick={() => setState({ route: 'console' })}>
                {tr('Open console')} →
              </Btn>
            }
          />
          <div className="console-term" style={{ maxHeight: 170, flex: 'none' }}>
            {logs.slice(-6).map((l) => (
              <div className="console-line" key={l.id}>
                <span className="console-ts">{l.ts}</span>
                <span
                  className="console-txt"
                  style={{ color: l.level === 'info' ? 'var(--st-ink-soft)' : undefined }}
                >
                  {l.text}
                </span>
              </div>
            ))}
          </div>
        </Panel>
      </div>
    </div>
  );
}

function InfoRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="row" style={{ gap: 12 }}>
      <span style={{ fontSize: 'var(--st-fs-sm)', color: 'var(--st-ink-muted)', minWidth: 90 }}>
        {label}
      </span>
      <span style={{ fontSize: 'var(--st-fs-sm)', color: 'var(--st-ink)', wordBreak: 'break-all' }}>
        {value}
      </span>
    </div>
  );
}