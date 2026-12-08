import { useEffect, useState } from 'react';
import {
  Activity,
  Archive,
  ChevronDown,
  ChevronUp,
  Clock,
  Cpu,
  FileText,
  RefreshCw,
  ShieldCheck,
  Volume2,
} from 'lucide-react';
import { StatusBadge } from '../components/ui/StatusBadge';
import { TelemetryChart, type ChartSeriesPoint } from '../components/ui/TelemetryChart';
import { ToggleSwitch } from '../components/ui/ToggleSwitch';
import { useI18n } from '../i18n';
import { DIAGNOSTIC_STATUS_STYLE } from '../lib/labels';
import { api, formatError } from '../lib/tauri';
import type { AppSnapshot, DiagnosticsReport } from '../types/api';

interface DiagnosticsPageProps {
  snapshot: AppSnapshot;
  onRefresh: () => Promise<void>;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
}

function fmtOpt(val: number | null | undefined, unavailableLabel = 'Indisponível no log', suffix = ''): string {
  if (val === null || val === undefined) return unavailableLabel;
  return `${val.toLocaleString()}${suffix}`;
}

export function DiagnosticsPage({ snapshot, onRefresh, onToast }: DiagnosticsPageProps) {
  const { lang, tr } = useI18n();
  const unavail = tr('Indisponível', 'Unavailable');
  const unavailLog = tr('Indisponível no log', 'Unavailable in log');
  const [report, setReport] = useState<DiagnosticsReport | null>(null);
  const [loading, setLoading] = useState(false);
  const [rawKind, setRawKind] = useState<'play_err' | 'play' | 'crashes' | 'launcher' | null>(null);
  const [rawLines, setRawLines] = useState<string[]>([]);

  async function reload() {
    try {
      setLoading(true);
      const rep = await api.analyzeLogs();
      setReport(rep);
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    reload();
  }, [snapshot.config.larp_dir, snapshot.config.persistent_data_dir, snapshot.config.persistent_cache_dir]);

  async function loadRaw(kind: 'play_err' | 'play' | 'crashes' | 'launcher') {
    if (rawKind === kind) {
      setRawKind(null);
      return;
    }
    try {
      const lines = await api.readRawLogTail(kind, 180);
      setRawLines(lines);
      setRawKind(kind);
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  async function handleExport(format: 'md' | 'json') {
    const dest = await api.saveFile(
      'Exportar relatório técnico',
      `nexus-diagnostico.${format}`,
      [{ name: format.toUpperCase(), extensions: [format] }],
    );
    if (!dest) return;
    try {
      await api.exportTechnicalReport(dest, format);
      onToast('success', 'Relatório técnico exportado (nome de usuário ocultado).');
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  async function handleZipLogs() {
    try {
      const out = await api.runOfficialZipLogs();
      onToast('success', out || 'Pacote oficial zip-logs criado em logs\\.');
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  async function toggleDiagFlag(
    key: 'diag_dred' | 'diag_byte_views_off' | 'diag_shader_replace_off',
    value: boolean,
  ) {
    try {
      await api.saveLauncherConfig({ ...snapshot.config, [key]: value });
      await onRefresh();
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  const tel = report?.telemetry;
  const samples = tel?.samples ?? [];
  const agg = tel?.aggregates;
  const pm = tel?.pipeline_metrics;
  const sm = tel?.streamed_metrics;

  const fpsPoints: ChartSeriesPoint[] = samples.map((s) => ({
    label: `${s.elapsed_sec}s`,
    value: s.fps,
  }));
  const ftPoints: ChartSeriesPoint[] = samples.map((s) => ({
    label: `${s.elapsed_sec}s`,
    value: s.frametime_ms,
  }));
  const vramPoints: ChartSeriesPoint[] = samples
    .filter((s) => s.vram_used_mb !== null)
    .map((s) => ({
      label: `${s.elapsed_sec}s`,
      value: s.vram_used_mb ?? 0,
    }));
  const gpuPoints: ChartSeriesPoint[] = samples
    .filter((s) => s.gpu_busy_pct !== null)
    .map((s) => ({
      label: `${s.elapsed_sec}s`,
      value: s.gpu_busy_pct ?? 0,
    }));

  return (
    <div className="space-y-6 w-full">
      {/* Header */}
      <div className="nexus-panel rounded-2xl p-5 flex flex-wrap items-center justify-between gap-4">
        <div className="space-y-1">
          <div className="flex flex-wrap items-center gap-2.5">
            <h2 className="text-xl font-bold text-[#F4F4F5]">{tr('Central de Diagnóstico e Telemetria', 'Diagnostics & Telemetry Center')}</h2>
            <StatusBadge tone={(report?.active_issue_count ?? 0) === 0 ? 'success' : 'error'}>
              {(report?.active_issue_count ?? 0) === 0
                ? tr('Sem falhas ativas na última sessão', 'No active issues in last session')
                : `${report?.active_issue_count} ${tr('problema(s) ativos', 'active issue(s)')}`}
            </StatusBadge>
            {(report?.historical_crash_count ?? 0) > 0 && (
              <StatusBadge tone="info">
                {report?.historical_crash_count} {tr('evento(s) históricos em crashes.log', 'historical event(s) in crashes.log')}
              </StatusBadge>
            )}
          </div>
          <p className="text-xs text-[#A1A1AA]">
            {tr(
              'Dados extraídos diretamente dos logs reais do LARP, `nv-profile` e dispositivos ativos do Windows.',
              'Data parsed directly from real LARP logs, `nv-profile`, and active Windows devices.',
            )}
          </p>
        </div>

        <div className="flex flex-wrap gap-2">
          <button
            type="button"
            disabled={loading}
            onClick={reload}
            className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1.5"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${loading ? 'animate-spin' : ''}`} />
            {tr('Reanalisar', 'Re-analyze')}
          </button>
          <button
            type="button"
            onClick={() => handleExport('md')}
            className="px-3.5 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 hover:border-white/25 text-[#F4F4F5] flex items-center gap-1.5"
          >
            <FileText className="w-3.5 h-3.5" /> {tr('Exportar .MD', 'Export .MD')}
          </button>
          <button
            type="button"
            onClick={() => handleExport('json')}
            className="px-3.5 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 hover:border-white/25 text-[#F4F4F5] flex items-center gap-1.5"
          >
            <FileText className="w-3.5 h-3.5" /> {tr('Exportar .JSON', 'Export .JSON')}
          </button>
          <button
            type="button"
            onClick={handleZipLogs}
            className="nexus-play-glow px-4 py-2 rounded-xl text-xs font-semibold text-white flex items-center gap-1.5"
          >
            <Archive className="w-3.5 h-3.5" /> `larp.exe zip-logs`
          </button>
        </div>
      </div>

      {/* KPI Cards Reais */}
      <div className="grid grid-cols-2 lg:grid-cols-5 gap-3.5">
        <div className="nexus-surface rounded-2xl p-4">
          <div className="text-xs text-[#A1A1AA]">{tr('FPS Médio / Min–Máx', 'Avg / Min–Max FPS')}</div>
          <div className="text-xl font-bold text-white mt-1">
            {agg?.avg_fps !== null && agg?.avg_fps !== undefined ? `${agg.avg_fps.toFixed(1)} fps` : unavail}
          </div>
          <div className="text-xs text-[#A1A1AA] mt-0.5">
            {agg?.min_fps !== null && agg?.max_fps !== null && agg?.min_fps !== undefined && agg?.max_fps !== undefined
              ? `${tr('Mín', 'Min')} ${agg.min_fps.toFixed(1)} · ${tr('Máx', 'Max')} ${agg.max_fps.toFixed(1)}`
              : tr('Sem amostras', 'No samples')}
          </div>
        </div>

        <div className="nexus-surface rounded-2xl p-4">
          <div className="text-xs text-[#A1A1AA]">{tr('VRAM Pico / Orçamento', 'Peak VRAM / Budget')}</div>
          <div className="text-xl font-bold text-white mt-1">
            {agg?.peak_vram_mb ? `${agg.peak_vram_mb} MB` : unavail}
          </div>
          <div className="text-xs text-[#A1A1AA] mt-0.5">
            {tr('Orçamento:', 'Budget:')} {tel?.vram_budget_mb ? `${tel.vram_budget_mb} MB` : '—'}
          </div>
        </div>

        <div className="nexus-surface rounded-2xl p-4">
          <div className="text-xs text-[#A1A1AA]">{tr('RAM Compartilhada Pico', 'Peak Shared RAM')}</div>
          <div className="text-xl font-bold text-white mt-1">
            {agg?.peak_shared_ram_mb ? `${agg.peak_shared_ram_mb} MB` : unavail}
          </div>
          <div className="text-xs text-[#A1A1AA] mt-0.5">
            Frametime P95: {agg?.p95_frametime_ms ? `${agg.p95_frametime_ms.toFixed(1)} ms` : '—'}
          </div>
        </div>

        <div className="nexus-surface rounded-2xl p-4">
          <div className="text-xs text-[#A1A1AA]">NVIDIA Shader Heap</div>
          <div className="text-xl font-bold text-[#34D399] mt-1">
            {report?.nv_heap_mb ? `${report.nv_heap_mb} MiB` : tr('Padrão', 'Default')}
          </div>
          <div className="text-xs text-[#A1A1AA] mt-0.5">{tr('Consultado ao vivo via nv-profile', 'Queried live via nv-profile')}</div>
        </div>

        <div className="nexus-surface rounded-2xl p-4">
          <div className="text-xs text-[#A1A1AA]">{tr('Áudio Ativo (Windows)', 'Active Audio (Windows)')}</div>
          <div className="text-xl font-bold text-white mt-1">
            {report?.audio_devices.length ?? 0} {tr('disp.', 'dev.')}
          </div>
          <div className="text-xs text-[#A1A1AA] mt-0.5 truncate">
            {report?.audio_devices[0]?.name ?? tr('Nenhum detectado', 'None detected')}
          </div>
        </div>
      </div>

      {/* Gráficos Históricos Reais */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <TelemetryChart
          title={tr('Histórico de FPS (play.log)', 'FPS History (play.log)')}
          unit="fps"
          points={fpsPoints}
          accentColor="#8B5CF6"
        />
        <TelemetryChart
          title={tr('Frametime por amostra (ms)', 'Sample Frametime (ms)')}
          unit="ms"
          points={ftPoints}
          accentColor="#6366F1"
          referenceLine={{ value: 16.7, label: tr('Alvo 60 FPS (16,7 ms)', '60 FPS Target (16.7 ms)'), color: '#34D399' }}
        />
        <TelemetryChart
          title={tr('Consumo de VRAM vs Orçamento', 'VRAM Usage vs Budget')}
          unit="MB"
          points={vramPoints}
          accentColor="#34D399"
          referenceLine={
            tel?.vram_budget_mb
              ? { value: tel.vram_budget_mb, label: `${tr('Orçamento', 'Budget')} ${tel.vram_budget_mb} MB`, color: '#FBBF24' }
              : undefined
          }
        />
        <TelemetryChart
          title={tr('Carga da GPU (%)', 'GPU Load (%)')}
          unit="%"
          points={gpuPoints}
          accentColor="#A78BFA"
          minOverride={0}
          maxOverride={100}
        />
      </div>

      {/* Pipeline Cache Real + Streamed Memory + Áudio Windows + Flags de Diagnóstico */}
      <div className="grid grid-cols-1 xl:grid-cols-12 gap-5">
        <div className="xl:col-span-6 nexus-panel rounded-2xl p-5 space-y-3">
          <div className="text-sm font-bold text-white flex items-center gap-2">
            <Cpu className="w-4 h-4 text-[#A78BFA]" />
            {tr('Métricas Reais de Pipeline Cache', 'Real Pipeline Cache Metrics')}
          </div>
          <div className="grid grid-cols-2 sm:grid-cols-3 gap-2.5 text-xs">
            {[
              [tr('Blobs em disco', 'On-disk blobs'), fmtOpt(pm?.on_disk_blob_files, unavailLog)],
              [tr('Listados (boot)', 'Listed (boot)'), fmtOpt(pm?.listed, unavailLog)],
              [tr('Enfileirados (boot)', 'Queued (boot)'), fmtOpt(pm?.queued, unavailLog)],
              [tr('Carregados de blob', 'Loaded from blob'), fmtOpt(pm?.loaded_with_blob, unavailLog)],
              [tr('Pulados (blob válido)', 'Skipped (valid blob)'), fmtOpt(pm?.skipped_with_blob, unavailLog)],
              [tr('Residentes ativos', 'Active resident'), fmtOpt(pm?.resident_graphics, unavailLog)],
              [tr('Criados sem blob', 'Created w/o blob'), fmtOpt(pm?.created_without_blob, unavailLog)],
              [tr('Variantes quad-mask', 'Quad-mask variants'), fmtOpt(pm?.quad_mask_variants, unavailLog)],
              [tr('Em fila (últ. amostra)', 'Queued (last sample)'), fmtOpt(pm?.being_made_last_frame, unavailLog)],
            ].map(([label, val]) => (
              <div key={label} className="bg-[#09090F] border border-white/10 rounded-xl p-3">
                <div className="text-[#A1A1AA]">{label}</div>
                <div className="text-sm font-bold text-white mt-0.5">{val}</div>
              </div>
            ))}
          </div>
        </div>

        <div className="xl:col-span-6 space-y-4">
          <div className="nexus-panel rounded-2xl p-5 space-y-3">
            <div className="text-sm font-bold text-white flex items-center gap-2">
              <Activity className="w-4 h-4 text-[#34D399]" />
              {tr('Streamed Memory Pool & Áudio do Sistema', 'Streamed Memory Pool & System Audio')}
            </div>
            <div className="grid grid-cols-2 gap-2.5 text-xs">
              <div className="bg-[#09090F] border border-white/10 rounded-xl p-3">
                <div className="text-[#A1A1AA]">{tr('Recusas de orçamento', 'Budget refusals')}</div>
                <div className="text-sm font-bold text-white mt-0.5">
                  {fmtOpt(sm?.refusals_count, unavailLog)}{' '}
                  {sm?.refusals_per_minute ? `(~${sm.refusals_per_minute.toFixed(0)}/min)` : ''}
                </div>
              </div>
              <div className="bg-[#09090F] border border-white/10 rounded-xl p-3">
                <div className="text-[#A1A1AA]">{tr('Orçamento streaming ativo', 'Active stream budget')}</div>
                <div className="text-sm font-bold text-white mt-0.5">
                  {sm?.active_budget_mb ? `${sm.active_budget_mb.toFixed(0)} MB` : unavail}
                  {sm?.original_budget_mb ? ` (${tr('de', 'from')} ${sm.original_budget_mb} MB)` : ''}
                </div>
              </div>
            </div>

            <div className="bg-[#09090F] border border-white/10 rounded-xl p-3 space-y-1.5 text-xs">
              <div className="font-semibold text-[#D4D4D8] flex items-center gap-1.5">
                <Volume2 className="w-3.5 h-3.5 text-[#A78BFA]" /> {tr('Dispositivos de Som Ativos Agora no Windows', 'Active Windows Audio Devices')}
              </div>
              {report?.audio_devices.length ? (
                report.audio_devices.map((d) => (
                  <div key={d.name} className="text-[#A1A1AA]">
                    • <strong className="text-white">{d.name}</strong> ({d.manufacturer || 'Windows'} · {d.status})
                  </div>
                ))
              ) : (
                <div className="text-amber-300">{tr('Nenhum dispositivo ativo retornado.', 'No active device returned.')}</div>
              )}
            </div>
          </div>

          {/* Flags opcionais de diagnóstico na próxima sessão */}
          <div className="nexus-surface rounded-2xl p-4 space-y-1">
            <div className="text-xs font-bold uppercase tracking-wider text-[#A1A1AA] px-2 pb-1">
              {tr('Instrumentação Opcional na Próxima Sessão', 'Optional Next-Session Instrumentation')}
            </div>
            <ToggleSwitch
              checked={snapshot.config.diag_dred}
              onChange={(v) => toggleDiagFlag('diag_dred', v)}
              label={tr('Ativar breadcrumbs DRED (`LARP_D3D12_DRED=1`)', 'Enable DRED breadcrumbs (`LARP_D3D12_DRED=1`)')}
              description={tr('Registra o endereço e lista de comandos caso ocorra 0x887A0005/0006.', 'Logs GPU fault VA and command breadcrumbs on 0x887A0005/0006.')}
            />
            <ToggleSwitch
              checked={snapshot.config.diag_byte_views_off}
              onChange={(v) => toggleDiagFlag('diag_byte_views_off', v)}
              label={tr('Desativar Byte Views (`LARP_BYTE_VIEWS=0`)', 'Disable Byte Views (`LARP_BYTE_VIEWS=0`)')}
            />
            <ToggleSwitch
              checked={snapshot.config.diag_shader_replace_off}
              onChange={(v) => toggleDiagFlag('diag_shader_replace_off', v)}
              label={tr('Desativar shader-replace (`LARP_SHADER_REPLACE=0`)', 'Disable shader-replace (`LARP_SHADER_REPLACE=0`)')}
            />
          </div>
        </div>
      </div>

      {/* Linha do tempo cronológica + Achados classificados */}
      <div className="grid grid-cols-1 xl:grid-cols-12 gap-5">
        <div className="xl:col-span-4 nexus-surface rounded-2xl p-5 space-y-3">
          <div className="text-sm font-bold text-white flex items-center gap-2">
            <Clock className="w-4 h-4 text-[#A78BFA]" />
            {tr('Linha do Tempo Cronológica', 'Chronological Timeline')}
          </div>
          <div className="space-y-3">
            {report?.timeline.map((ev, i) => (
              <div key={`${ev.title}-${i}`} className="border-l-2 border-[#8B5CF6]/45 pl-3 space-y-0.5 text-xs">
                <div className="font-semibold text-white">{ev.title}</div>
                <div className="text-[#A1A1AA]">{ev.details}</div>
                <div className="text-[11px] text-[#71717A] font-mono">{ev.timestamp}</div>
              </div>
            ))}
          </div>
        </div>

        <div className="xl:col-span-8 space-y-3">
          {report?.findings.map((f) => {
            const st = DIAGNOSTIC_STATUS_STYLE[f.status] ?? DIAGNOSTIC_STATUS_STYLE.info;
            return (
              <div key={f.id} className="nexus-panel rounded-2xl p-5 space-y-3">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="text-base font-bold text-white flex items-center gap-2">
                    <ShieldCheck className="w-4 h-4 text-[#A78BFA]" />
                    {f.title}
                  </div>
                  <span className={`text-xs font-semibold px-2.5 py-0.5 rounded-full border ${st.badgeClass}`}>
                    {lang === 'en-US' ? st.labelEn : f.status_label || st.label}
                  </span>
                </div>
                <div className="grid grid-cols-1 md:grid-cols-3 gap-3 text-xs">
                  <div className="bg-[#09090F] rounded-xl p-3 border border-white/10 space-y-1">
                    <div className="font-semibold text-[#F4F4F5]">{tr('Fatos observados', 'Observed facts')}</div>
                    {f.observed_facts.map((x) => (
                      <div key={x} className="text-[#A1A1AA]">• {x}</div>
                    ))}
                  </div>
                  <div className="bg-[#09090F] rounded-xl p-3 border border-white/10 space-y-1">
                    <div className="font-semibold text-[#F4F4F5]">{tr('Interpretação técnica', 'Technical analysis')}</div>
                    {f.hypotheses.map((x) => (
                      <div key={x} className="text-[#A1A1AA]">• {x}</div>
                    ))}
                  </div>
                  <div className="bg-[#09090F] rounded-xl p-3 border border-white/10 space-y-1">
                    <div className="font-semibold text-[#F4F4F5]">{tr('Recomendações', 'Recommendations')}</div>
                    {f.recommendations.map((x) => (
                      <div key={x} className="text-[#D4D4D8]">• {x}</div>
                    ))}
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      </div>

      {/* Logs Brutos Expansíveis */}
      <div className="nexus-surface rounded-2xl p-4 space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <span className="text-xs font-bold uppercase tracking-wider text-[#A1A1AA]">
            {tr('Inspeção Direta de Logs Brutos (ANSI removido + usuário ocultado)', 'Raw Log Inspection (ANSI stripped + username redacted)')}
          </span>
          <div className="flex flex-wrap gap-2">
            {(
              [
                ['play_err', 'play.log.err'],
                ['play', 'play.log'],
                ['crashes', 'crashes.log'],
                ['launcher', 'launcher.log'],
              ] as const
            ).map(([k, lbl]) => (
              <button
                key={k}
                type="button"
                onClick={() => loadRaw(k)}
                className={`px-3 py-1.5 rounded-lg text-xs border flex items-center gap-1 ${
                  rawKind === k
                    ? 'bg-[#8B5CF6]/20 border-[#8B5CF6] text-white'
                    : 'bg-[#09090F] border-white/10 text-[#A1A1AA] hover:text-white'
                }`}
              >
                <span>{lbl}</span>
                {rawKind === k ? <ChevronUp className="w-3.5 h-3.5" /> : <ChevronDown className="w-3.5 h-3.5" />}
              </button>
            ))}
          </div>
        </div>

        {rawKind && (
          <pre className="bg-[#09090F] border border-white/10 rounded-xl p-3 text-[11px] font-mono text-[#D4D4D8] max-h-72 overflow-y-auto whitespace-pre-wrap">
            {rawLines.length ? rawLines.join('\n') : '(arquivo vazio ou inexistente)'}
          </pre>
        )}
      </div>
    </div>
  );
}
