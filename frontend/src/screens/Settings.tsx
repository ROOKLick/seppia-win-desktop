import { useState } from 'react';
import { Btn, Field, Panel, PanelHead, Seg, Select } from '../components/ui';
import { PathInput } from '../components/PathInput';
import { setState, useStore } from '../lib/store';
import { tr, LANGUAGES } from '../lib/i18n';
import { getSettings, saveSettings, type Settings } from '../lib/api';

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

export function SettingsScreen() {
  const language = useStore((s) => s.language);
  const theme = useStore((s) => s.theme);
  const [form, setForm] = useState<Settings>({
    language,
    view: 'dashboard',
    autostart: false,
    mirror: true,
    installRoot: '',
    port: 8003,
  });
  const [loaded, setLoaded] = useState(false);

  if (!loaded) {
    void getSettings().then((s) => {
      setForm({ ...s, language });
      setLoaded(true);
    });
  }

  const set = <K extends keyof Settings>(k: K, v: Settings[K]) => setForm((f) => ({ ...f, [k]: v }));

  const save = () => {
    void saveSettings(form);
    if (form.language !== language) setState({ language: form.language as never });
  };

  return (
    <div className="screen">
      <div className="screen__head">
        <h1 className="screen__title">{tr('Settings')}</h1>
      </div>

      <div className="stack">
        <Panel>
          <PanelHead title={tr('Settings')} icon="settings" />
          <div style={{ padding: '6px 2px' }}>
            <div className="set-row">
              <div>
                <div className="set-row__label">{tr('Language')}</div>
                <div className="set-row__hint">{tr('Interface language')}</div>
              </div>
              <span className="spacer" />
              <div style={{ width: 200 }}>
                <Select
                  value={form.language}
                  options={LANGUAGES.map((l) => ({ value: l.value, label: l.label }))}
                  onChange={(v) => set('language', v)}
                  ariaLabel={tr('Language')}
                />
              </div>
            </div>

            <div className="set-row">
              <div>
                <div className="set-row__label">{tr('Default view')}</div>
                <div className="set-row__hint">{tr('Screen shown on launch')}</div>
              </div>
              <span className="spacer" />
              <Seg
                value={form.view}
                options={[
                  { value: 'dashboard', label: tr('Dashboard') },
                  { value: 'engine', label: tr('Engine') },
                ]}
                onChange={(v) => set('view', v)}
                ariaLabel={tr('Default view')}
              />
            </div>

            <div className="set-row">
              <div>
                <div className="set-row__label">{tr('Theme')}</div>
                <div className="set-row__hint">{tr('Dark or light appearance')}</div>
              </div>
              <span className="spacer" />
              <Seg
                value={theme}
                options={[
                  { value: 'dark', label: tr('Dark') },
                  { value: 'light', label: tr('Light') },
                ]}
                onChange={(v) => setState({ theme: v as 'dark' | 'light' })}
                ariaLabel={tr('Theme')}
              />
            </div>

            <div className="set-row">
              <div>
                <div className="set-row__label">{tr('Launch at startup')}</div>
                <div className="set-row__hint">{tr('Register in Windows startup')}</div>
              </div>
              <span className="spacer" />
              <Toggle on={form.autostart} onChange={(v) => set('autostart', v)} label={tr('Launch at startup')} />
            </div>

            <div className="set-row">
              <div>
                <div className="set-row__label">{tr('Use mirror when direct fails')}</div>
                <div className="set-row__hint">hf-mirror.com</div>
              </div>
              <span className="spacer" />
              <Toggle on={form.mirror} onChange={(v) => set('mirror', v)} label="mirror" />
            </div>

            <div className="set-row" style={{ alignItems: 'flex-start' }}>
              <div style={{ flex: 1 }}>
                <Field label={tr('Install path')}>
                  <PathInput
                    value={form.installRoot}
                    onChange={(v) => set('installRoot', v)}
                    pick={{ directory: true, title: tr('Install path') }}
                  />
                </Field>
              </div>
            </div>
          </div>
          <div className="row" style={{ padding: '10px 2px 2px' }}>
            <span className="spacer" />
            <Btn variant="primary" icon="check" onClick={save}>
              {tr('Save')}
            </Btn>
          </div>
        </Panel>

        <Panel>
          <PanelHead title={tr('About')} icon="info" />
          <div style={{ padding: '6px 2px' }} className="stack">
            <div className="row" style={{ gap: 12 }}>
              <span style={{ fontSize: 'var(--st-fs-sm)', color: 'var(--st-ink-muted)', minWidth: 110 }}>
                {tr('Launcher')}
              </span>
              <span style={{ fontSize: 'var(--st-fs-sm)' }}>Seppia Desktop v0.1b (Beta) · Tauri + React</span>
            </div>
            <div className="row" style={{ gap: 12 }}>
              <span style={{ fontSize: 'var(--st-fs-sm)', color: 'var(--st-ink-muted)', minWidth: 110 }}>
                {tr('Engine')}
              </span>
              <span style={{ fontSize: 'var(--st-fs-sm)' }}>seppia v0.5.0</span>
              <span className="spacer" />
              <Btn size="sm" variant="secondary" icon="refresh" onClick={() => undefined}>
                {tr('Check updates')}
              </Btn>
            </div>
          </div>
        </Panel>
      </div>
    </div>
  );
}