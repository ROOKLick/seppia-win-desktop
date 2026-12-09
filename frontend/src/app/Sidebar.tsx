import { Icon, type IconName } from '../components/ui';
import { setState, useStore } from '../lib/store';
import { tr, trStatus } from '../lib/i18n';

const NAV: { route: string; icon: IconName; label: string }[] = [
  { route: 'dashboard', icon: 'gauge', label: 'Dashboard' },
  { route: 'engine', icon: 'engine', label: 'Engine' },
  { route: 'downloads', icon: 'download', label: 'Downloads' },
  { route: 'console', icon: 'panel', label: 'Console' },
];

/* cuttlefish mark — "seppia" is Italian for cuttlefish; the app's own brand */
function CuttlefishMark() {
  return (
    <svg width="17" height="17" viewBox="0 0 24 24" fill="none" aria-hidden="true">
      <path
        d="M12 2.5c-4.1 0-7 3-7 6.8 0 2.3 1.1 4 2.6 5.2-.9.4-1.6 1.2-1.6 2.3 0 1.7 1.5 2.7 3 2.2.5-.2.9-.5 1.2-.9.2 1 .8 1.9 1.8 2.4 1-.5 1.6-1.4 1.8-2.4.3.4.7.7 1.2.9 1.5.5 3-.5 3-2.2 0-1.1-.7-1.9-1.6-2.3 1.5-1.2 2.6-2.9 2.6-5.2 0-3.8-2.9-6.8-7-6.8Z"
        fill="currentColor"
        opacity=".92"
      />
      <circle cx="9.4" cy="9.4" r="1.15" fill="#1a1005" />
      <circle cx="14.6" cy="9.4" r="1.15" fill="#1a1005" />
    </svg>
  );
}

export function Sidebar() {
  const route = useStore((s) => s.route);
  const engine = useStore((s) => s.engine);
  const status = engine?.status ?? 'stopped';

  return (
    <aside className="rail">
      <div className="rail__brand">
        <span className="logo">
          <CuttlefishMark />
        </span>
        <span>Seppia</span>
      </div>

      <button
        type="button"
        className="engine-chip"
        data-status={status}
        onClick={() => setState({ route: 'engine' })}
        title={tr('Engine')}
      >
        <span className="engine-chip__dot" />
        <span className="engine-chip__meta">
          <span className="engine-chip__name">{engine?.model ?? tr('Engine')}</span>
          <span className="engine-chip__sub">
            {trStatus(status)}
            {engine ? ` · :${engine.port}` : ''}
          </span>
        </span>
      </button>

      <nav className="rail__nav">
        {NAV.map((n) => (
          <button
            key={n.route}
            type="button"
            className="nav-item"
            data-active={route === n.route}
            onClick={() => setState({ route: n.route })}
          >
            <Icon name={n.icon} size={18} />
            <span>{tr(n.label)}</span>
          </button>
        ))}
      </nav>

      <div className="rail__foot">
        <button
          type="button"
          className="nav-item"
          data-active={route === 'settings'}
          onClick={() => setState({ route: 'settings' })}
        >
          <Icon name="settings" size={18} />
          <span>{tr('Settings')}</span>
        </button>
      </div>
    </aside>
  );
}