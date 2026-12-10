import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useI18n } from '../i18n';
import { formatError } from '../lib/tauri';

interface AssetInventory {
  archives: number;
  archive_bytes: number;
  signatures: Record<string, number>;
  dds_formats: Record<string, number>;
  dds_mip_levels: Record<string, number>;
  unreadable: number;
  archive_mentions: Record<string, number>;
}

export function AssetDiagnostics({ running }: { running: boolean }) {
  const { tr } = useI18n();
  const [report, setReport] = useState<AssetInventory>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  return <section className="nexus-panel p-4 rounded-xl space-y-2 text-sm">
    <button className="rounded-lg bg-zinc-800 px-3 py-2" disabled={busy || running} onClick={async () => {
      setBusy(true);
      setError('');
      try { setReport(await invoke<AssetInventory>('inspect_game_assets')); }
      catch (e) { setError(formatError(e)); }
      finally { setBusy(false); }
    }}>{busy ? tr('Lendo cabeçalhos…', 'Reading headers…') : tr('Analisar arquivos gráficos locais', 'Inspect local graphics assets')}</button>
    {error && <p role="alert">{error}</p>}
    {report && <>
      <p>{report.archives} RPF · {(report.archive_bytes / 2 ** 30).toFixed(2)} GiB · {tr('falhas de leitura', 'read errors')} {report.unreadable}</p>
      <p>{tr('DDS avulsos', 'Loose DDS files')} · {Object.entries(report.dds_formats).map(([k,v]) => k + ' × ' + v).join(', ') || '0'}</p>
      <p>{tr('Arquivos RPF citados no início do log', 'RPF files referenced in the log prefix')} · {Object.keys(report.archive_mentions).join(', ') || '0'}</p>
      <p>{tr('A análise lê cabeçalhos. Identificar uma textura dentro de um RPF exige um índice compatível.', 'This scan reads headers. Identifying a texture within an RPF requires a compatible index.')}</p>
    </>}
  </section>;
}
