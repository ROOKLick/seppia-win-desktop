import { useCallback, useEffect, useState } from 'react';
import { Bar, Btn, Empty, Field, Panel, PanelHead } from '../components/ui';
import { pushLog, setState, useStore } from '../lib/store';
import { tr } from '../lib/i18n';
import {
  addDownload,
  applyModel,
  downloadRecommendation,
  getDownloads,
  getRecommendations,
  type RecCard,
  type RecSet,
} from '../lib/api';

function fmtCtx(n: number): string {
  return n >= 1_048_576 ? `${n / 1_048_576}M` : `${Math.round(n / 1024)}K`;
}

export function Downloads() {
  const downloads = useStore((s) => s.downloads);
  const [url, setUrl] = useState('');
  const [name, setName] = useState('');
  const [recs, setRecs] = useState<RecSet | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const loadRecs = useCallback(async () => {
    try {
      const r = await getRecommendations();
      setRecs(r);
    } catch {
      /* backend not ready */
    }
  }, []);

  // poll the real download list + recommendations while mounted
  useEffect(() => {
    let alive = true;
    const load = async () => {
      try {
        const list = await getDownloads();
        if (alive) setState({ downloads: list });
      } catch {
        /* engine/aria not ready yet */
      }
    };
    void load();
    void loadRecs();
    const iv = window.setInterval(load, 2500);
    const iv2 = window.setInterval(() => void loadRecs(), 6000);
    return () => {
      alive = false;
      window.clearInterval(iv);
      window.clearInterval(iv2);
    };
  }, [loadRecs]);

  const submit = () => {
    if (!url.trim()) return;
    void addDownload(url.trim(), name.trim());
    setUrl('');
    setName('');
  };

  const doDownload = async (card: RecCard) => {
    setBusy(card.id);
    setError(null);
    try {
      const n = await downloadRecommendation(card.id);
      pushLog('ok', `[download] queued ${n} file(s) · ${card.modelId} ${card.quant}`);
      window.setTimeout(() => void loadRecs(), 400);
    } catch (e) {
      setError(`${tr('Download failed')}: ${String(e)}`);
    } finally {
      setBusy(null);
    }
  };

  const doApply = async (card: RecCard) => {
    setBusy(card.id);
    setError(null);
    try {
      await applyModel(card.id);
      pushLog('ok', `[model] applied ${card.modelId} · ${card.quant} · ctx ${fmtCtx(card.ctx)} · budget ${card.vramBudget}`);
      await loadRecs();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(null);
    }
  };

  const hw = recs?.hardware;

  return (
    <div className="screen">
      <div className="screen__head">
        <h1 className="screen__title">{tr('Downloads')}</h1>
        <p className="screen__sub">{tr('From Hugging Face, automated')}</p>
      </div>

      <div className="stack">
        {/* ---- hardware scan + smart recommendations ---- */}
        <Panel>
          <PanelHead
            title={tr('Smart recommendations')}
            icon="cpu"
            sub={tr('Recommended for your machine')}
            right={
              <Btn icon="refresh" onClick={() => void loadRecs()} disabled={busy !== null}>
                {tr('Rescan')}
              </Btn>
            }
          />
          {error && (
            <div style={{ color: 'var(--st-danger-text)', fontSize: 'var(--st-fs-sm)', padding: '6px 2px' }}>
              {error}
            </div>
          )}
          {hw && (
            <div
              className="row"
              style={{
                flexWrap: 'wrap',
                gap: 8,
                padding: '8px 2px',
                fontFamily: 'var(--st-font-mono)',
                fontSize: 'var(--st-fs-sm)',
                color: 'var(--st-ink-soft)',
              }}
            >
              <span className="st-pill" style={{ height: 26 }}>
                {tr('GPU')}: {hw.gpuName}
              </span>
              <span className="st-pill" style={{ height: 26 }}>
                {tr('VRAM')} {hw.vramTotalGB} GB
              </span>
              <span className="st-pill" style={{ height: 26 }}>
                RAM {hw.ramTotalGB} GB
              </span>
              <span className="st-pill" style={{ height: 26 }}>
                {tr('Disk free')} {hw.diskFreeGB} GB
              </span>
              <span className="st-pill" style={{ height: 26 }}>
                CPU {hw.cpuCores}C
              </span>
            </div>
          )}
          {!recs ? (
            <Empty icon="cpu" title={tr('Hardware scan')} body={tr('Loading…')} />
          ) : recs.cards.length === 0 ? (
            <Empty icon="cpu" title={tr('Nothing fits this machine')} body={tr('Hardware scan')} />
          ) : (
            <div className="grid grid--2" style={{ padding: '6px 2px 10px' }}>
              {recs.cards.map((card) => {
                const isBusy = busy === card.id;
                const state = card.active ? tr('Active') : card.installed ? tr('Installed') : tr('Not downloaded');
                const stateTone = card.active ? 'accent' : card.installed ? 'ok' : 'plain';
                return (
                  <div
                    key={card.id}
                    style={{
                      border: `1px solid ${card.active ? 'color-mix(in srgb, var(--st-accent) 55%, var(--st-line))' : 'var(--st-line)'}`,
                      borderRadius: 4,
                      background: 'var(--st-surface)',
                      padding: '12px 14px',
                      display: 'flex',
                      flexDirection: 'column',
                      gap: 8,
                    }}
                  >
                    <div className="row" style={{ gap: 8 }}>
                      <span
                        className="st-pill"
                        style={{
                          height: 24,
                          borderColor: card.tier === 'max' ? 'var(--st-accent)' : 'var(--st-line)',
                          color: card.tier === 'max' ? 'var(--st-accent-text)' : 'var(--st-ink-soft)',
                          fontWeight: 700,
                        }}
                      >
                        {card.tier === 'max' ? '▲ ' : '◇ '}
                        {card.tier === 'max' ? tr('Max that runs') : tr('Balanced')}
                      </span>
                      <span className="st-pill" style={{ height: 24 }}>
                        {card.family === 'uncensored' ? tr('Uncensored') : tr('Standard')}
                      </span>
                      <span className="spacer" />
                      <span
                        className="st-pill"
                        data-state={stateTone === 'accent' ? 'generating' : stateTone === 'ok' ? 'reading' : 'queued'}
                        style={{ height: 24 }}
                      >
                        {state}
                      </span>
                    </div>

                    <div style={{ fontFamily: 'var(--st-font-mono)', fontSize: 'var(--st-fs-md)', fontWeight: 700 }}>
                      {card.quant}
                      <span style={{ color: 'var(--st-ink-muted)', fontWeight: 400 }}> · {card.modelId}</span>
                    </div>

                    <div
                      style={{
                        display: 'grid',
                        gridTemplateColumns: '1fr 1fr',
                        gap: '4px 12px',
                        fontSize: 'var(--st-fs-xs)',
                        fontFamily: 'var(--st-font-mono)',
                        color: 'var(--st-ink-muted)',
                      }}
                    >
                      <span>
                        {tr('Context')}: <b style={{ color: 'var(--st-ink-soft)' }}>{fmtCtx(card.ctx)}</b>
                      </span>
                      <span>
                        {tr('Estimated VRAM')}:{' '}
                        <b style={{ color: 'var(--st-ink-soft)' }}>
                          {card.vramNeededGB}/{hw?.vramTotalGB ?? '?'} GB
                        </b>
                      </span>
                      <span>
                        {tr('Total size')}: <b style={{ color: 'var(--st-ink-soft)' }}>{card.totalGB} GB</b>
                      </span>
                      <span>
                        {tr('Weights')}: <b style={{ color: 'var(--st-ink-soft)' }}>{card.weightsGB} GB</b>
                      </span>
                    </div>

                    {!card.diskOk && (
                      <div style={{ color: 'var(--st-warn-text)', fontSize: 'var(--st-fs-xs)' }}>
                        ⚠ {tr('Disk free')} &lt; {Math.round(card.totalGB + 10)} GB
                      </div>
                    )}

                    <div className="row" style={{ gap: 8 }}>
                      {!card.installed && (
                        <Btn variant="primary" icon="download" disabled={isBusy} onClick={() => void doDownload(card)}>
                          {isBusy ? '…' : tr('One-click download')}
                        </Btn>
                      )}
                      {card.installed && !card.active && (
                        <Btn variant="primary" icon="check" disabled={isBusy} onClick={() => void doApply(card)}>
                          {isBusy ? '…' : tr('Apply & restart engine')}
                        </Btn>
                      )}
                      <span style={{ fontSize: 'var(--st-fs-xs)', color: 'var(--st-ink-muted)' }}>
                        {tr('Include drafter + vision')}
                      </span>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </Panel>

        {/* ---- manual add ---- */}
        <Panel>
          <PanelHead title={tr('Add download')} icon="download" />
          <div className="row" style={{ padding: '6px 2px', gap: 10, alignItems: 'flex-end' }}>
            <div style={{ flex: 2 }}>
              <Field label="URL">
                <input
                  className="st-input"
                  value={url}
                  placeholder="https://hf-mirror.com/…"
                  onChange={(e) => setUrl(e.target.value)}
                  onKeyDown={(e) => e.key === 'Enter' && submit()}
                />
              </Field>
            </div>
            <div style={{ flex: 1 }}>
              <Field label={tr('File name')}>
                <input
                  className="st-input"
                  value={name}
                  placeholder="model.gguf"
                  onChange={(e) => setName(e.target.value)}
                  onKeyDown={(e) => e.key === 'Enter' && submit()}
                />
              </Field>
            </div>
            <Btn variant="primary" icon="plus" onClick={submit}>
              {tr('Add')}
            </Btn>
          </div>
        </Panel>

        {/* ---- live transfer list ---- */}
        <Panel>
          <PanelHead
            title={tr('Downloads')}
            icon="download"
            right={<span className="small muted">{downloads.length}</span>}
          />
          {downloads.length === 0 ? (
            <Empty
              icon="download"
              title={tr('No downloads')}
              body={tr('Add a model or engine URL above.')}
            />
          ) : (
            <div style={{ padding: '4px 2px' }}>
              {downloads.map((d) => {
                const pct = d.totalBytes > 0 ? (d.completedBytes / d.totalBytes) * 100 : 0;
                return (
                  <div className="dl-row" key={d.gid}>
                    <div className="dl-row__top">
                      <span className="dl-row__name">{d.name || d.url}</span>
                      <span className="dl-row__pct">{pct.toFixed(1)}%</span>
                    </div>
                    <Bar value={pct} tone={d.status === 'complete' ? 'accent' : 'info'} />
                  </div>
                );
              })}
            </div>
          )}
        </Panel>
      </div>
    </div>
  );
}