import { useEffect, useRef, useState } from 'react';
import { Btn, Icon, Seg } from '../components/ui';
import { clearLogs, useStore, type LogLine } from '../lib/store';
import { tr } from '../lib/i18n';

const LEVEL_COLOR: Record<LogLine['level'], string> = {
  info: 'var(--st-ink-soft)',
  ok: 'var(--st-accent)',
  warn: 'var(--st-warn)',
  error: 'var(--st-danger)',
};

export function Console() {
  const logs = useStore((s) => s.logs);
  const [filter, setFilter] = useState<'all' | 'info' | 'warn'>('all');
  const [paused, setPaused] = useState(false);
  const bottomRef = useRef<HTMLDivElement>(null);
  const stickRef = useRef(true);

  const shown = logs.filter((l) =>
    filter === 'all'
      ? true
      : filter === 'warn'
        ? l.level === 'warn' || l.level === 'error'
        : l.level === 'info' || l.level === 'ok',
  );

  useEffect(() => {
    if (!paused && stickRef.current) bottomRef.current?.scrollIntoView({ block: 'end' });
  }, [shown.length, paused]);

  return (
    <div className="screen console-screen">
      <div className="screen__head row">
        <div>
          <h1 className="screen__title">{tr('Console')}</h1>
          <p className="screen__sub">{tr('engine · launcher · downloader — one stream')}</p>
        </div>
        <span className="spacer" />
        <Seg
          value={filter}
          options={[
            { value: 'all', label: tr('All') },
            { value: 'info', label: tr('Info') },
            { value: 'warn', label: tr('Warn+') },
          ]}
          onChange={(v) => setFilter(v as typeof filter)}
          ariaLabel="filter"
        />
        <Btn size="sm" variant="secondary" icon={paused ? 'play' : 'pause'} onClick={() => setPaused((p) => !p)}>
          {paused ? tr('Resume') : tr('Pause')}
        </Btn>
        <Btn size="sm" variant="secondary" icon="trash" onClick={clearLogs}>
          {tr('Clear')}
        </Btn>
      </div>

      <div
        className="console-term"
        onScroll={(e) => {
          const el = e.currentTarget;
          stickRef.current = el.scrollHeight - el.scrollTop - el.clientHeight < 40;
        }}
      >
        {shown.map((l) => (
          <div className="console-line" key={l.id}>
            <span className="console-ts">{l.ts}</span>
            <span className="console-lvl" style={{ color: LEVEL_COLOR[l.level] }}>
              {l.level.toUpperCase().padEnd(5)}
            </span>
            <span
              className="console-txt"
              style={{ color: l.level === 'info' ? 'var(--st-ink-soft)' : LEVEL_COLOR[l.level] }}
            >
              {l.text}
            </span>
          </div>
        ))}
        {shown.length === 0 && (
          <div className="console-line" style={{ color: 'var(--st-ink-muted)' }}>
            <Icon name="info" size={14} /> {tr('waiting for output…')}
          </div>
        )}
        <div ref={bottomRef} />
      </div>
    </div>
  );
}