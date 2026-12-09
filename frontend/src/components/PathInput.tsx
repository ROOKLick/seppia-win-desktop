import { useState } from 'react';
import { pickPath, type PickOpts } from '../lib/api';
import { tr } from '../lib/i18n';

/* A path input with a native "browse" button (Tauri dialog plugin).
 * In the browser dev fallback the button is hidden (no native dialogs). */
export function PathInput(props: {
  value: string;
  onChange: (v: string) => void;
  pick?: PickOpts;
  placeholder?: string;
}) {
  const { value, onChange, pick = {}, placeholder } = props;
  const [busy, setBusy] = useState(false);
  const browse = async () => {
    setBusy(true);
    try {
      const p = await pickPath(pick);
      if (p) onChange(p);
    } finally {
      setBusy(false);
    }
  };
  const tauri =
    typeof window !== 'undefined' &&
    '__TAURI__' in (window as unknown as Record<string, unknown>);
  return (
    <div style={{ display: 'flex', gap: 6, alignItems: 'center', height: 44 }}>
      <input
        className="st-input"
        style={{ flex: 1, minWidth: 0, height: 44 }}
        value={value}
        placeholder={placeholder}
        onChange={(e) => onChange(e.target.value)}
      />
      {tauri && (
        <button
          type="button"
          className="st-btn st-btn--secondary"
          style={{ flexShrink: 0, height: 44, boxSizing: 'border-box', padding: '0 18px', lineHeight: '44px', whiteSpace: 'nowrap', letterSpacing: '.04em' }}
          onClick={browse}
          disabled={busy}
          title={pick.directory ? tr('Select folder') : tr('Select model file')}
        >
          {busy ? '…' : tr('Browse')}
        </button>
      )}
    </div>
  );
}