import { useEffect, useState } from 'react';
import { Btn, Field, Panel, PanelHead, Seg, Select, Steps } from '../components/ui';
import { setState, useStore } from '../lib/store';
import { tr, LANGUAGES } from '../lib/i18n';
import { getMonitor, getSettings, saveSettings } from '../lib/api';
import { PathInput } from '../components/PathInput';

export function Setup() {
  const language = useStore((s) => s.language);
  const [lang, setLang] = useState(language);
  const [view, setView] = useState('dashboard');
  const [root, setRoot] = useState('');
  const [scan, setScan] = useState('');
  const [step, setStep] = useState(0);

  useEffect(() => {
    void getMonitor().then((m) => {
      setScan(
        `${tr('GPU')}: ${m.gpuName} · ${tr('VRAM')} ${m.vramTotalGB}GB\n` +
          `${tr('Recommend')}: UD-Q8_K_XL (${tr('full precision')})\n` +
          `${tr('Mirror')}: hf-mirror.com`,
      );
      if (!root) setRoot('G:\\Nwe-ai-reasoning');
    });
  }, []);

  const finish = async () => {
    setState({ language: lang as never, route: view });
    try {
      const cur = await getSettings();
      await saveSettings({ ...cur, language: lang, view, installRoot: root || cur.installRoot });
    } catch {
      /* browser dev fallback */
    }
  };

  return (
    <div className="screen" style={{ maxWidth: 680 }}>
      <div className="screen__head">
        <h1 className="screen__title">{tr('Setup')}</h1>
        <p className="screen__sub">{tr('First-run configuration')}</p>
      </div>

      <div className="stack">
        <Steps
          steps={[
            { n: 0, label: tr('Language') },
            { n: 1, label: tr('Install path') },
            { n: 2, label: tr('Default view') },
            { n: 3, label: tr('Ready') },
          ]}
          current={step}
        />

        <Panel>
          <PanelHead title={tr('Language')} icon="settings" />
          <div style={{ padding: '10px 2px', width: 240 }}>
            <Select
              value={lang}
              options={LANGUAGES.map((l) => ({ value: l.value, label: l.label }))}
              onChange={(v) => {
                setLang(v);
                setStep(1);
              }}
              ariaLabel={tr('Language')}
            />
          </div>
        </Panel>

        <Panel>
          <PanelHead title={tr('Install path')} icon="folder" />
          <div style={{ padding: '10px 2px' }}>
            <Field label={tr('Install path')} hint={tr('engine/ and models/ are created here')}>
              <PathInput
                value={root}
                onChange={(v) => {
                  setRoot(v);
                  setStep(2);
                }}
                pick={{ directory: true, title: tr('Install path') }}
              />
            </Field>
          </div>
        </Panel>

        <Panel>
          <PanelHead title={tr('Default view')} icon="gauge" />
          <div style={{ padding: '10px 2px' }}>
            <Seg
              value={view}
              options={[
                { value: 'dashboard', label: tr('Dashboard') },
                { value: 'engine', label: tr('Engine') },
              ]}
              onChange={(v) => {
                setView(v);
                setStep(3);
              }}
              ariaLabel={tr('Default view')}
            />
          </div>
        </Panel>

        <Panel>
          <PanelHead title={tr('Scan')} icon="cpu" sub={tr('hardware + network')} />
          <pre
            className="small"
            style={{ padding: '10px 2px', whiteSpace: 'pre-wrap', color: 'var(--st-ink-soft)' }}
          >
            {scan || tr('Loading…')}
          </pre>
        </Panel>

        <div className="row">
          <span className="spacer" />
          <Btn variant="primary" icon="check" onClick={finish}>
            {tr('Finish')}
          </Btn>
        </div>
      </div>
    </div>
  );
}