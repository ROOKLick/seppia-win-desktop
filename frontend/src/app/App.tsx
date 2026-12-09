import { useEffect } from 'react';
import { Sidebar } from './Sidebar';
import { Toasts } from '../components/ui';
import { setState, useStore } from '../lib/store';
import { getEngine, getMonitor, getParams, getSettings, startLogFeed } from '../lib/api';
import { setTranslationLanguage } from '../lib/i18n';
import { Dashboard } from '../screens/Dashboard';
import { EngineScreen } from '../screens/Engine';
import { Downloads } from '../screens/Downloads';
import { Console } from '../screens/Console';
import { SettingsScreen } from '../screens/Settings';
import { Setup } from '../screens/Setup';

export function App() {
  const route = useStore((s) => s.route);
  const theme = useStore((s) => s.theme);
  const language = useStore((s) => s.language);

  useEffect(() => {
    document.documentElement.setAttribute('data-theme', theme);
  }, [theme]);

  useEffect(() => {
    void setTranslationLanguage(language as never);
  }, [language]);

  // hash ↔ route sync (deep-links like #engine)
  useEffect(() => {
    const apply = () => {
      const h = window.location.hash.replace('#', '');
      if (h) setState({ route: h });
    };
    apply();
    window.addEventListener('hashchange', apply);
    return () => window.removeEventListener('hashchange', apply);
  }, []);
  useEffect(() => {
    if ('#' + route !== window.location.hash) window.history.replaceState(null, '', '#' + route);
  }, [route]);

  // Load settings + params once, start the log stream, poll engine + monitor.
  useEffect(() => {
    let alive = true;
    void getSettings().then((s) => {
      if (!alive) return;
      setState({ settings: s as unknown as Record<string, unknown> });
      // honor the saved default view on cold start (hash deep-link may not exist yet)
      const sv = (s as { view?: string }).view;
      if (sv) setState({ route: sv as never });
    });
    void getParams().then((p) => {
      if (alive) setState({ params: p });
    });
    startLogFeed();
    const load = async () => {
      try {
        const [engine, monitor] = await Promise.all([getEngine(), getMonitor()]);
        let speed = monitor.tokPerSec; // last completed request's decode speed
        if (monitor.queueRunning > 0) {
          if (monitor.liveTokPerSec > 0) {
            // patched seppia: live.tokens/live.s, updated per emitted token —
            // the same figure the engine's own web UI shows while generating.
            speed = Math.round(monitor.liveTokPerSec);
          } else {
            // older engines expose no live counter: fall back to the
            // load-calibrated estimate (re-anchors at every completion).
            const loadFrac = Math.min(1, Math.max(0, (monitor.gpuUtil - 15) / 80));
            speed = Math.round(monitor.tokPerSec * loadFrac);
          }
        }
        if (alive) setState({ engine, monitor: { ...monitor, tokPerSec: speed } });
      } catch {
        /* backend not ready — keep last good values */
      }
    };
    void load();
    const iv = window.setInterval(load, 2000);
    return () => {
      alive = false;
      window.clearInterval(iv);
    };
  }, []);

  let screen = <Dashboard />;
  if (route === 'engine') screen = <EngineScreen />;
  else if (route === 'downloads') screen = <Downloads />;
  else if (route === 'console') screen = <Console />;
  else if (route === 'settings') screen = <SettingsScreen />;
  else if (route === 'setup') screen = <Setup />;

  return (
    <div className="app" data-collapsed="false">
      <Sidebar />
      <main className="main">{screen}</main>
      <Toasts />
    </div>
  );
}