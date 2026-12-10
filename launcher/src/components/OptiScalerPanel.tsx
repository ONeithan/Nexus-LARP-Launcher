import { useEffect, useState } from 'react';
import { useI18n } from '../i18n';
import { api, formatError } from '../lib/tauri';

export function OptiScalerPanel({ running }: { running: boolean }) {
  const { tr } = useI18n();
  const [values, setValues] = useState<Record<string, string> | null>();
  const [error, setError] = useState('');
  const [saving, setSaving] = useState(false);
  useEffect(() => {
    let current = true;
    api.optiScaler().then(v => { if (current) setValues(v); })
      .catch(e => { if (current) setError(formatError(e)); });
    return () => { current = false; };
  }, [running]);
  const fields = [
    ['Dx12Upscaler', 'Upscaler DX12', ['auto', 'dlss', 'xess', 'ffx', 'fsr21', 'fsr22']],
    ['OverlayMenu', tr('Menu Insert', 'Insert menu'), ['auto', 'true', 'false']],
    ['Enabled', tr('Geração de quadros', 'Frame generation'), ['auto', 'true', 'false']],
    ['FGInput', tr('Entrada', 'Input'), ['auto', 'nofg', 'upscaler', 'dlssg', 'nvngxfg', 'fsrfg', 'fsrfg30', 'xefg']],
    ['FGOutput', tr('Saída', 'Output'), ['auto', 'nofg', 'xefg', 'dlssg', 'fsrfg', 'flipmeter']],
    ['HUDFix', 'HUD Fix', ['auto', 'true', 'false']],
  ] as const;
  return <section className="nexus-panel rounded-2xl p-4 space-y-3">
    <h3 className="font-bold">OptiScaler</h3>
    {error && <p role="alert">{error}</p>}
    {values === null && <button type="button" disabled={running || saving}
      className="rounded-lg bg-violet-800 px-4 py-2 disabled:opacity-50"
      onClick={async () => {
        setSaving(true);
        setError('');
        try { await api.installOptiScaler(); setValues(await api.optiScaler()); }
        catch (err) { setError(formatError(err)); }
        finally { setSaving(false); }
      }}>
      {saving ? tr('Instalando…', 'Installing…') : tr('Instalar OptiScaler + Streamline (349 MB)', 'Install OptiScaler + Streamline (349 MB)')}
    </button>}
    {values && <>
      <p className="text-sm">{tr('Configuração salva para a próxima sessão. Para usar OptiFG com XeFG, escolha upscaler na entrada e xefg na saída.', 'Settings apply to the next session. For OptiFG with XeFG, select upscaler as input and xefg as output.')}</p>
      <div className="flex flex-wrap gap-4">{fields.map(([key, label, options]) =>
        <label key={key}>{label} <select className="bg-zinc-900 p-1 rounded" value={values[key]} disabled={running || saving}
          onChange={async e => {
            const value = e.target.value;
            setSaving(true);
            setError('');
            try { setValues(await api.optiScaler([key, value])); }
            catch (err) { setError(formatError(err)); }
            finally { setSaving(false); }
          }}>
          {Array.from(new Set([values[key], ...options])).map(v => <option key={v} value={v}>{v}</option>)}
        </select></label>)}</div>
    </>}
  </section>;
}
