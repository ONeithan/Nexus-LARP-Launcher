import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { api, formatError } from '../lib/tauri';
import { useI18n } from '../i18n';

type Session = {
  id: string;
  started_at: string | null;
  recorded_at: string;
  version: string | null;
  execution_mode: string | null;
  profile: string | null;
  duration_seconds: number | null;
  exit_code: number | null;
  render: string | null;
  swap_chain: string | null;
  xefg_last_enabled: boolean | null;
  fg: string | null;
  aggregates: Record<string, number | null>;
  streaming: Record<string, number | null>;
};

export function SessionHistory({running}: {running: boolean}) {
  const { tr, lang } = useI18n();
  const [sessions, setSessions] = useState<Session[]>([]);
  const [selected, setSelected] = useState(['', '']);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  useEffect(() => {
    let current = true;
    invoke<Session[]>('list_game_sessions').then(list => {
      if (!current) return;
      setSessions(list);
      setSelected(old => old.map((id, i) => list.some(s => s.id === id) ? id : list[i]?.id ?? ''));
    }).catch(e => { if (current) setError(formatError(e)); });
    return () => { current = false; };
  }, [running]);
  function stamp(s: Session) {
    return new Date(s.started_at ?? s.recorded_at).toLocaleString(lang);
  }
  async function download(s: Session) {
    try {
      const destination = await api.saveFile(tr('Exportar sessão', 'Export session'), s.id + '.zip', [{name:'ZIP', extensions:['zip']}]);
      if (!destination) return;
      await invoke('export_game_session', {id:s.id, destination});
      setNotice(destination); setError('');
    } catch (e) { setError(formatError(e)); }
  }
  const metric = (v: number | null | undefined, unit='') =>
    v == null ? '—' : v.toLocaleString(lang, {maximumFractionDigits:2}) + unit;
  return <section className="nexus-panel rounded-2xl p-5 space-y-3">
    <h3 className="text-lg font-bold">{tr('Histórico de sessões','Session history')}</h3>
    {error && <p role="alert">{error}</p>}
    {notice && <p role="status">{notice}</p>}
    {!sessions.length && <p>{tr('Nenhuma sessão arquivada.', 'No archived sessions.')}</p>}
    <div className="grid gap-4 md:grid-cols-2">{selected.map((id, i) => {
      const s = sessions.find(item => item.id === id);
      if (!sessions.length) return null;
      return <div key={i} className="space-y-3">
        <label>{i ? tr('Comparar com','Compare with') : tr('Sessão','Session')}
          <select className="block w-full bg-zinc-900 p-2" value={id}
            onChange={e => setSelected(selected.map((v,j) => j === i ? e.target.value : v))}>
            <option value="">—</option>
            {sessions.map(item => <option key={item.id} value={item.id}>{stamp(item)} · {item.version ?? '—'}</option>)}
          </select>
        </label>
        {s && <>
          <dl className="text-sm space-y-1">
            {[
              [tr('Perfil e modo', 'Profile and mode'), [s.profile,s.execution_mode].filter(Boolean).join(' · ') || '—'],
              [tr('Duração','Duration'), metric(s.duration_seconds ?? s.aggregates.session_duration_sec,' s')],
              [tr('FPS base médio (amostras)','Mean base FPS (samples)'), metric(s.aggregates.avg_fps)],
              [tr('FPS P1 das amostras','Sample FPS P1'),metric(s.aggregates.fps_p1_samples)],
              ['P50 / P95 / P99¹', ['p50','p95','p99'].map(p => metric(s.aggregates[p+'_frametime_ms'],' ms')).join(' / ')],
              ['GPU', metric(s.aggregates.avg_gpu_busy_pct,' %')],
              [tr('Pico VRAM / compartilhada','Peak VRAM / shared'), [s.aggregates.peak_vram_mb,s.aggregates.peak_shared_ram_mb].map(v => metric(v,' MB')).join(' / ')],
              [tr('Orçamento de streaming','Streaming budget'), metric(s.streaming.active_budget_mb,' MB')],
              [tr('Recusas no último intervalo','Last interval refusals'), metric(s.streaming.refusals_count)],
              [tr('Interna / saída','Render / output'), (s.render ?? '—')+' / '+(s.swap_chain ?? '—')],
              [tr('XeFG no último evento','XeFG at last event'), s.xefg_last_enabled == null ? '—' : s.xefg_last_enabled ? tr('Ativo','On') : tr('Desligado','Off')],
              [tr('Código de saída','Exit code'),metric(s.exit_code)],
            ].map(([name,value]) => <div className="flex justify-between gap-2" key={name}><dt>{name}</dt><dd>{value}</dd></div>)}
          </dl>
          <button type="button" className="rounded bg-zinc-800 px-3 py-2" onClick={() => download(s)}>{tr('Exportar sessão (.zip)','Export session (.zip)')}</button>
        </>}
      </div>;
    })}</div>
    {!!sessions.length && <p className="text-xs text-zinc-400">{tr('¹ Estimativas a partir dos intervalos de telemetria do motor.', '¹ Estimates based on engine telemetry intervals.')}</p>}
  </section>;
}
