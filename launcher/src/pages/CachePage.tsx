import { useEffect, useState } from 'react';
import {
  FolderCog,
  FolderOpen,
  HardDrive,
  History,
  Layers,
  RefreshCw,
  ShieldCheck,
  Trash2,
} from 'lucide-react';
import { StatusBadge } from '../components/ui/StatusBadge';
import { useI18n } from '../i18n';
import { api, formatBytes, formatError } from '../lib/tauri';
import type { AppSnapshot, CacheOverview, OperationHistoryEntry } from '../types/api';

interface CachePageProps {
  snapshot: AppSnapshot;
  onRefresh: () => Promise<void>;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
  onAskModal: (opts: { title: string; body: string; onConfirm?: () => Promise<void> }) => void;
  onOpenMigration: () => void;
}

const CAT_COLORS: Record<string, string> = {
  shaders: 'bg-[#8B5CF6]',
  pipelines: 'bg-[#6366F1]',
  dstorage: 'bg-[#34D399]',
  images: 'bg-[#FBBF24]',
};

export function CachePage({
  snapshot,
  onRefresh,
  onToast,
  onAskModal,
  onOpenMigration,
}: CachePageProps) {
  const { lang, tr } = useI18n();
  const [overview, setOverview] = useState<CacheOverview | null>(null);
  const [history, setHistory] = useState<OperationHistoryEntry[]>([]);
  const [busy, setBusy] = useState(false);
  const is8GbOrLess = snapshot.hardware.gpu.vram_mb > 0 && snapshot.hardware.gpu.vram_mb <= 8500;

  async function reload() {
    try {
      const [ov, hist] = await Promise.all([api.scanCaches(), api.listOperationHistory()]);
      setOverview(ov);
      setHistory(hist.filter((h) => h.kind === 'cache' || h.kind === 'migration').slice(0, 8));
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  useEffect(() => {
    reload();
  }, [snapshot.config.larp_dir, snapshot.config.persistent_cache_dir]);

  function handleNvHeap(mb: number | null) {
    const label = mb
      ? `${mb} MiB`
      : tr('remover perfil (voltar ao padrão 512 MiB)', 'remove profile (revert to 512 MiB default)');
    onAskModal({
      title: tr(
        'Autorizar alteração do NVIDIA Shader Heap (UAC)',
        'Authorize NVIDIA Shader Heap change (UAC)',
      ),
      body: tr(
        `Executa pontualmente "larp.exe nv-profile ${mb ? `--mb ${mb}` : '--remove'}" como Administrador para configurar ${label}. O Nexus continua rodando sem privilégios administrativos.`,
        `Runs "larp.exe nv-profile ${mb ? `--mb ${mb}` : '--remove'}" once as Administrator to set ${label}. Nexus itself stays non-elevated.`,
      ),
      onConfirm: async () => {
        try {
          setBusy(true);
          const res = await api.setNvShaderHeap(mb);
          await reload();
          await onRefresh();
          onToast('success', tr(`NVIDIA Shader Heap confirmado: ${res.raw_output}`, `NVIDIA Shader Heap confirmed: ${res.raw_output}`));
        } catch (e) {
          onToast('error', formatError(e));
        } finally {
          setBusy(false);
        }
      },
    });
  }

  function handleClearCategory(id: string, label: string, sizeBytes: number) {
    onAskModal({
      title: tr(`Limpar ${label}?`, `Clear ${label}?`),
      body: tr(
        `Deseja remover "${label}" (${formatBytes(sizeBytes)})? Seus saves não serão tocados, mas shaders/pipelines limpos precisarão ser recompilados ao abrir o jogo.`,
        `Remove "${label}" (${formatBytes(sizeBytes)})? Your saves remain untouched, though cleared shaders/pipelines will recompile on next game launch.`,
      ),
      onConfirm: async () => {
        try {
          setBusy(true);
          const freed = await api.clearCacheCategory(id);
          await reload();
          onToast('success', tr(`${label} limpo (${formatBytes(freed)} liberados).`, `${label} cleared (${formatBytes(freed)} freed).`));
        } catch (e) {
          onToast('error', formatError(e));
        } finally {
          setBusy(false);
        }
      },
    });
  }

  async function handleDualitySync(pickExtra = false) {
    let extraDir: string | undefined;
    if (pickExtra) {
      const picked = await api.pickDirectory(
        tr('Selecionar pasta de cache antiga (ex.: Nexus-LARP-Cache)', 'Select older shader cache folder to merge'),
      );
      if (!picked) return;
      extraDir = picked;
    }
    try {
      setBusy(true);
      const rep = await api.syncShaderCacheDuality(extraDir);
      await reload();
      await onRefresh();
      const added = rep.linked_files + rep.copied_files;
      onToast(
        'success',
        tr(
          `Dualidade concluída: ${added} shaders/blobs reaproveitados (${rep.linked_files} hardlinks, ${rep.skipped_existing} já existiam).`,
          `Duality sync complete: ${added} shaders/blobs linked/reused (${rep.skipped_existing} already present).`,
        ),
      );
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  const heap = overview?.nv_heap;
  const totalBytes = Math.max(1, overview?.total_size_bytes ?? 0);
  const running = snapshot.running_status.running;

  return (
    <div className="space-y-6 w-full">
      <div className="nexus-panel rounded-2xl p-5 flex flex-wrap items-center justify-between gap-4">
        <div>
          <h2 className="text-xl font-bold text-[#F4F4F5]">{tr('Caches, Pipelines & Shaders NVIDIA', 'Caches, Pipelines & NVIDIA Shaders')}</h2>
          <p className="text-xs text-[#A1A1AA]">
            {tr('Pasta ativa', 'Active folder')} (<code>LARP_CACHE_DIR</code>):{' '}
            <code className="text-[#A78BFA]">{overview?.effective_cache_dir ?? '—'}</code> ·{' '}
            {tr('Total em disco', 'Disk total')}: <strong className="text-white">{formatBytes(overview?.total_size_bytes ?? 0)}</strong>
          </p>
        </div>

        <div className="flex flex-wrap gap-2">
          <button
            type="button"
            disabled={busy || running}
            onClick={() => handleDualitySync(false)}
            className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-emerald-500/15 border border-emerald-500/40 text-emerald-300 hover:bg-emerald-500/25 flex items-center gap-1.5 disabled:opacity-40"
          >
            <RefreshCw className="w-4 h-4" /> {tr('Unificar Shaders (Dualidade)', 'Unify Shaders (Duality)')}
          </button>
          <button
            type="button"
            disabled={busy || running}
            onClick={() => handleDualitySync(true)}
            className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1.5 disabled:opacity-40"
          >
            <Layers className="w-4 h-4 text-[#A78BFA]" /> {tr('Mesclar cache antigo', 'Merge older cache')}
          </button>
          <button
            type="button"
            onClick={onOpenMigration}
            className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#8B5CF6]/15 border border-[#8B5CF6]/40 text-[#A78BFA] hover:bg-[#8B5CF6]/25 flex items-center gap-1.5"
          >
            <FolderCog className="w-4 h-4" /> {tr('Separar / Migrar Cache', 'Separate / Migrate Cache')}
          </button>
          {overview && (
            <button
              type="button"
              onClick={() => api.openFolder(overview.effective_cache_dir)}
              className="px-3.5 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 hover:border-white/25 text-[#F4F4F5] flex items-center gap-1.5"
            >
              <FolderOpen className="w-4 h-4" /> {tr('Abrir pasta', 'Open folder')}
            </button>
          )}
        </div>
      </div>

      {/* Barra visual de distribuição de espaço + espaço livre do disco */}
      {overview && (
        <div className="nexus-surface rounded-2xl p-5 space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
            <span className="font-bold text-[#F4F4F5] uppercase tracking-wider">
              {tr('Distribuição de Armazenamento de Cache', 'Cache Storage Distribution')}
            </span>
            <span className="text-[#A1A1AA]">
              {tr('Espaço livre no volume', 'Volume free space')} ({snapshot.hardware.larp_storage?.drive ?? '—'}):{' '}
              <strong className="text-[#34D399]">
                {snapshot.hardware.larp_storage ? `${snapshot.hardware.larp_storage.free_gb.toFixed(1)} GB` : '—'}
              </strong>{' '}
              · {tr('Substituição de shaders', 'Shader replacements')} (<code>shader-replace</code>):{' '}
              <strong className="text-white">{overview.shader_replace_count} {tr('arquivos', 'files')}</strong>
            </span>
          </div>

          <div className="h-4 rounded-full bg-[#09090F] border border-white/10 overflow-hidden flex">
            {overview.categories.map((cat) => {
              const pct = (cat.size_bytes / totalBytes) * 100;
              if (pct <= 0.3) return null;
              return (
                <div
                  key={cat.id}
                  title={`${cat.label}: ${formatBytes(cat.size_bytes)} (${pct.toFixed(1)}%)`}
                  className={`h-full ${CAT_COLORS[cat.id] ?? 'bg-slate-500'} transition-all`}
                  style={{ width: `${pct}%` }}
                />
              );
            })}
          </div>

          <div className="flex flex-wrap gap-4 text-xs pt-1">
            {overview.categories.map((cat) => (
              <div key={cat.id} className="flex items-center gap-2 text-[#D4D4D8]">
                <span className={`w-2.5 h-2.5 rounded-full ${CAT_COLORS[cat.id] ?? 'bg-slate-500'}`} />
                <span>{cat.label}:</span>
                <strong>{formatBytes(cat.size_bytes)}</strong>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* NVIDIA Shader Heap + Blobs de Pipeline */}
      <div className="grid grid-cols-1 xl:grid-cols-12 gap-5">
        <div className="xl:col-span-6 nexus-panel rounded-2xl p-5 space-y-4">
          <div className="flex items-start justify-between gap-3">
            <div className="min-w-0">
              <div className="text-sm font-bold text-white flex flex-wrap items-center gap-2">
                <ShieldCheck className="w-5 h-5 text-[#34D399] shrink-0" />
                <span>NVIDIA Shader Heap</span>
                <code className="text-xs text-[#A78BFA] bg-[#09090F] px-2 py-0.5 rounded-md border border-white/10">
                  larp.exe nv-profile
                </code>
              </div>
              <p className="text-xs text-[#A1A1AA] mt-1 leading-relaxed">
                {lang === 'en-US' ? (
                  <>
                    NVIDIA driver default 512 MiB can exhaust during heavy shader compilation (<code>0x887A0005</code>). Official recommendation (<code>v1.2.6-rc.2</code> / <code>faq.md</code>): <strong className="text-white">1024 MiB on 8 GB GPUs</strong> (saves 1 GB VRAM against PCIe spill) and <strong className="text-white">2048 MiB on &gt;= 10 GB GPUs</strong>.
                  </>
                ) : (
                  <>
                    O padrão de 512 MiB do driver NVIDIA pode esgotar durante compilação pesada (<code>0x887A0005</code>). Recomendado oficial (<code>v1.2.6-rc.2</code> / <code>faq.md</code>): <strong className="text-white">1024 MiB em GPUs de 8 GB</strong> (economiza 1 GB de VRAM contra queda de FPS/spill) e <strong className="text-white">2048 MiB em GPUs &gt;= 10 GB</strong>.
                  </>
                )}
              </p>
            </div>
            <StatusBadge tone={heap?.heap_mb === 1024 || heap?.heap_mb === 2048 ? 'success' : 'warning'}>
              {heap?.heap_mb ? `${heap.heap_mb} MiB ${tr('ativo', 'active')}` : tr('Padrão 512 MiB', 'Default 512 MiB')}
            </StatusBadge>
          </div>

          <div className="bg-[#09090F] border border-white/10 rounded-xl p-3 font-mono text-xs text-[#D4D4D8]">
            {heap?.raw_output || tr('Saída nv-profile indisponível', 'nv-profile output unavailable')}
          </div>

          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              disabled={busy || running}
              onClick={() => handleNvHeap(1024)}
              className={
                is8GbOrLess
                  ? 'nexus-play-glow px-4 py-2 rounded-xl text-xs font-semibold text-white disabled:opacity-40'
                  : 'px-3.5 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 hover:border-white/25 text-white disabled:opacity-40'
              }
            >
              {is8GbOrLess
                ? tr('Aplicar 1024 MiB — Ideal 8 GB (UAC)', 'Apply 1024 MiB — Ideal 8 GB (UAC)')
                : tr('Aplicar 1024 MiB (UAC)', 'Apply 1024 MiB (UAC)')}
            </button>
            <button
              type="button"
              disabled={busy || running}
              onClick={() => handleNvHeap(2048)}
              className={
                !is8GbOrLess
                  ? 'nexus-play-glow px-4 py-2 rounded-xl text-xs font-semibold text-white disabled:opacity-40'
                  : 'px-3.5 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 hover:border-white/25 text-white disabled:opacity-40'
              }
            >
              {!is8GbOrLess
                ? tr('Aplicar 2048 MiB — >=10 GB (UAC)', 'Apply 2048 MiB — >=10 GB (UAC)')
                : tr('Aplicar 2048 MiB (UAC)', 'Apply 2048 MiB (UAC)')}
            </button>
            <button
              type="button"
              disabled={busy || running}
              onClick={() => handleNvHeap(null)}
              className="px-3.5 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 hover:text-rose-300 text-[#A1A1AA] disabled:opacity-40"
            >
              {tr('Remover perfil (UAC)', 'Remove profile (UAC)')}
            </button>
          </div>
        </div>

        {/* Blobs por driver/adaptador */}
        <div className="xl:col-span-6 nexus-panel rounded-2xl p-5 space-y-3">
          <div className="text-sm font-bold text-white flex items-center gap-2">
            <HardDrive className="w-4 h-4 text-[#A78BFA]" />
            {tr('Blobs de Pipeline por Driver / Adaptador', 'Pipeline Blobs by Driver / Adapter')}
          </div>
          <div className="text-xs text-[#A1A1AA] font-mono truncate">
            {overview?.effective_pipeline_dir}
          </div>

          {!overview || overview.pipeline_blob_groups.length === 0 ? (
            <div className="text-xs text-[#A1A1AA] py-6">
              {tr('Nenhum subdiretório blobs* detectado ainda.', 'No blobs* subdirectories detected yet.')}
            </div>
          ) : (
            <div className="space-y-2 max-h-[190px] overflow-y-auto pr-1">
              {overview.pipeline_blob_groups.map((bg) => (
                <div
                  key={bg.folder_name}
                  className="bg-[#09090F] border border-white/10 rounded-xl px-3.5 py-2.5 flex items-center justify-between gap-3 text-xs"
                >
                  <div className="min-w-0 flex-1">
                    <div className="font-mono font-semibold text-white break-all">{bg.folder_name}</div>
                    <div className="text-[#A1A1AA]">
                      {bg.file_count} {tr('arquivo(s)', 'file(s)')} ·{' '}
                      {bg.is_legacy ? tr('Legado v1.1.0', 'Legacy v1.1.0') : tr('Escopo adaptador+driver', 'Adapter+driver scoped')}
                    </div>
                  </div>
                  <strong className="text-[#A78BFA] whitespace-nowrap shrink-0">{formatBytes(bg.size_bytes)}</strong>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>

      {/* Categorias individuais */}
      {overview && (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          {overview.categories.map((cat) => (
            <div key={cat.id} className="nexus-surface rounded-2xl p-5 flex flex-col justify-between gap-4">
              <div className="space-y-1.5">
                <div className="flex items-center justify-between">
                  <div className="flex items-center gap-2">
                    <span className={`w-3 h-3 rounded-full ${CAT_COLORS[cat.id] ?? 'bg-slate-400'}`} />
                    <span className="text-sm font-bold text-white">{cat.label}</span>
                  </div>
                  <span className="text-sm font-bold text-[#A78BFA]">{formatBytes(cat.size_bytes)}</span>
                </div>
                <div className="text-xs text-[#A1A1AA] font-mono truncate">{cat.path}</div>
                <p className="text-xs text-[#D4D4D8]">{cat.description}</p>
              </div>

              <div className="flex items-center justify-between text-xs border-t border-white/10 pt-3">
                <span className="text-[#A1A1AA]">{cat.file_count} {tr('arquivo(s)', 'file(s)')}</span>
                <button
                  type="button"
                  disabled={busy || running || !cat.exists || cat.size_bytes === 0}
                  onClick={() => handleClearCategory(cat.id, cat.label, cat.size_bytes)}
                  className="px-3 py-1.5 rounded-lg bg-rose-500/15 border border-rose-500/30 text-rose-300 hover:bg-rose-500/25 disabled:opacity-40 flex items-center gap-1.5"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                  {tr('Limpar categoria', 'Clear category')}
                </button>
              </div>
            </div>
          ))}
        </div>
      )}

      {/* Histórico recente de operações */}
      {history.length > 0 && (
        <div className="nexus-surface rounded-2xl p-4 space-y-2">
          <div className="text-xs font-bold uppercase tracking-wider text-[#A1A1AA] flex items-center gap-1.5">
            <History className="w-3.5 h-3.5 text-[#A78BFA]" /> {tr('Operações Recentes', 'Recent Operations')}
          </div>
          <div className="space-y-1 text-xs">
            {history.map((h) => (
              <div key={h.id} className="flex justify-between gap-4 text-[#D4D4D8]">
                <span>• {h.title}: {h.details}</span>
                <span className="text-[#A1A1AA] shrink-0">{new Date(h.timestamp).toLocaleString('pt-BR')}</span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
