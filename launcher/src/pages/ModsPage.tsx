import { useEffect, useState } from 'react';
import {
  AlertTriangle,
  Archive,
  CheckCircle2,
  Cpu,
  Download,
  HardDrive,
  Info,
  MemoryStick,
  RefreshCw,
  Sparkles,
  Upload,
  Zap,
} from 'lucide-react';
import { SegmentedControl } from '../components/ui/SegmentedControl';
import { StatusBadge } from '../components/ui/StatusBadge';
import { ToggleSwitch } from '../components/ui/ToggleSwitch';
import { useI18n } from '../i18n';
import { api, formatError } from '../lib/tauri';
import type {
  AdaptiveStreamingPlan,
  AppSnapshot,
  BackgroundVramReport,
  DiagnosticsReport,
} from '../types/api';

interface ModsPageProps {
  snapshot: AppSnapshot;
  diagnostics: DiagnosticsReport | null;
  onRefresh: () => Promise<void>;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
}

export function ModsPage({ snapshot, diagnostics, onRefresh, onToast }: ModsPageProps) {
  const { lang, tr } = useI18n();
  const { config, hardware, running_status } = snapshot;
  const [busy, setBusy] = useState(false);
  const [bgVram, setBgVram] = useState<BackgroundVramReport | null>(null);
  const [streamingPlan, setStreamingPlan] = useState<AdaptiveStreamingPlan | null>(null);
  const [selectedBgApps, setSelectedBgApps] = useState<Record<string, boolean>>({});
  const [confirmKillBg, setConfirmKillBg] = useState(false);

  async function refreshAdaptivePlan() {
    try {
      const p = await api.getAdaptiveStreamingPlan();
      setStreamingPlan(p);
    } catch {
      // ignora caso falhe
    }
  }

  async function refreshBgVram() {
    try {
      const rep = await api.inspectBackgroundVram();
      setBgVram(rep);
      setSelectedBgApps((prev) => {
        const next: Record<string, boolean> = {};
        for (const app of rep.heavy_apps) {
          if (app.process_name in prev) {
            next[app.process_name] = prev[app.process_name];
          } else {
            const l = app.process_name.toLowerCase();
            next[app.process_name] =
              l.includes('broadcast') ||
              l.includes('wallpaper') ||
              l.includes('orca') ||
              l.includes('bambu') ||
              l.includes('obs');
          }
        }
        return next;
      });
    } catch {
      // ignora em sistemas sem nvidia-smi
    }
  }

  useEffect(() => {
    refreshBgVram();
    refreshAdaptivePlan();
  }, [snapshot.config.memory_profile, snapshot.config.nvme_cache_limit_gb, snapshot.config.execution_mode]);

  const tel = diagnostics?.telemetry;
  const totalRamGb = (hardware.total_ram_mb / 1024).toFixed(0);
  const is8GbOrLessVram = hardware.gpu.vram_mb <= 8500;
  const activeEdition: 'nvidia' | 'amd' =
    config.larp_edition === 'amd' || config.larp_edition === 'amd-fork'
      ? 'amd'
      : config.larp_edition === 'nvidia'
      ? 'nvidia'
      : hardware.gpu.vendor === 'AMD'
      ? 'amd'
      : 'nvidia';

  async function toggleShaderTurbo(
    enabled: boolean,
    threads?: string,
    mipsMb?: number,
    preloadAllPso?: boolean,
    isolateCacheByVersion?: boolean,
  ) {
    try {
      setBusy(true);
      await api.setShaderTurboMod(enabled, threads, mipsMb, preloadAllPso, isolateCacheByVersion);
      await onRefresh();
      onToast(
        'success',
        enabled
          ? tr('Mod Turbo Cache de Shaders & Pipelines ATIVADO.', 'Turbo Shader & Pipeline Cache Mod ENABLED.')
          : tr('Mod Turbo Cache de Shaders desativado.', 'Turbo Shader Cache Mod disabled.'),
      );
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function toggleFpsBoost(
    enabled: boolean,
    fg2x?: boolean,
    lock30?: boolean,
  ) {
    try {
      setBusy(true);
      await api.setFpsBoostMod(enabled, fg2x, lock30);
      await onRefresh();
      onToast(
        'success',
        enabled
          ? tr('Mod FPS Boost 30+ aplicado (snapshot salvo).', 'FPS Boost 30+ Mod applied (snapshot saved).')
          : tr('Mod FPS Boost desativado e INIs originais restaurados.', 'FPS Boost Mod disabled and original INIs restored.'),
      );
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function toggleQualityFpsBoost(
    enabled: boolean,
    tier?: string,
    fgMode?: string,
    mfgUnlocker?: boolean,
  ) {
    try {
      setBusy(true);
      await api.setQualityFpsBoostMod(enabled, tier, fgMode, mfgUnlocker);
      await onRefresh();
      onToast(
        'success',
        enabled
          ? tr(
              'Mod Qualidade + Alto FPS aplicado mantendo sua resolução atual.',
              'Quality + High FPS Mod applied while preserving your resolution.',
            )
          : tr(
              'Mod Qualidade + Alto FPS desativado e INIs originais restaurados.',
              'Quality + High FPS Mod disabled and original INIs restored.',
            ),
      );
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleExportShaderPack() {
    const dest = await api.saveFile(
      tr('Exportar pacote local de Shaders e Pipelines (.zip)', 'Export local Shader & Pipeline pack (.zip)'),
      'nexus-larp-shader-cache-pack.zip',
      [{ name: 'ZIP', extensions: ['zip'] }],
    );
    if (!dest) return;
    try {
      setBusy(true);
      const count = await api.exportShaderCachePack(dest);
      onToast(
        'success',
        tr(
          `Pacote de shaders/pipelines salvo localmente (${count} arquivos).`,
          `Shader/pipeline pack saved locally (${count} files).`,
        ),
      );
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleImportShaderPack() {
    const src = await api.pickFile(
      tr('Importar pacote local de Shaders e Pipelines (.zip)', 'Import local Shader & Pipeline pack (.zip)'),
      [{ name: 'ZIP', extensions: ['zip'] }],
    );
    if (!src) return;
    try {
      setBusy(true);
      const count = await api.importShaderCachePack(src);
      onToast(
        'success',
        tr(
          `${count} arquivos de shader/pipeline restaurados para o cache ativo!`,
          `${count} shader/pipeline files restored into the active cache!`,
        ),
      );
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="space-y-6 w-full">
      <div className="nexus-panel rounded-2xl p-5 flex flex-wrap items-center justify-between gap-4">
        <div className="space-y-1">
          <div className="flex flex-wrap items-center gap-2.5">
            <h2 className="text-xl font-bold text-[#F4F4F5] flex items-center gap-2">
              <Sparkles className="w-5 h-5 text-[#A78BFA]" />
              {tr('Mods & Otimizações Reais Nexus', 'Nexus Real Mods & Optimizations')}
            </h2>
            <StatusBadge tone="purple">
              {totalRamGb} GB RAM · {hardware.gpu.name}
            </StatusBadge>
          </div>
          <p className="text-xs text-[#A1A1AA]">
            {tr(
              'Módulos ativáveis integrados diretamente aos flags reais do LARP (`make.rs`, `blobs.rs`, `mips.rs`, `mfg.rs`, `settings.ini`), sem hacks falsos.',
              'Toggleable modules wired directly to real LARP flags (`make.rs`, `blobs.rs`, `mips.rs`, `mfg.rs`, `settings.ini`), with zero fake tweaks.',
            )}
          </p>
        </div>

        {running_status.running && (
          <StatusBadge tone="info">
            {tr(
              'Jogo aberto: alterações gravadas agora entram em vigor ao reiniciar o jogo (não fecha sua sessão atual)',
              'Game running: saved changes take effect on next game restart (keeps your current session open)',
            )}
          </StatusBadge>
        )}
      </div>

      {/* Painel v1.0.10: Modo de Execução & Nexus Adaptive Streaming (RAM + VRAM + NVMe) */}
      <div className="nexus-panel rounded-2xl p-5 space-y-4 border border-cyan-400/35 bg-gradient-to-br from-cyan-500/10 via-[#11111B] to-[#8B5CF6]/10">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="space-y-1">
            <div className="flex flex-wrap items-center gap-2">
              <Cpu className="w-5 h-5 text-cyan-300" />
              <h3 className="text-base font-extrabold text-white">
                {tr(
                  'Nexus Execution Mode & Adaptive Streaming (RAM + VRAM + NVMe)',
                  'Nexus Execution Mode & Adaptive Streaming (RAM + VRAM + NVMe)',
                )}
              </h3>
              <StatusBadge tone="info">v1.0.12</StatusBadge>
            </div>
            <p className="text-xs text-[#D4D4D8]">
              {tr(
                'Resolve recusas do streaming pager (~2376 MB no padrão 8 GB), evita renderizar resolução acima do monitor e adapta DirectStorage Store à sua RAM e espaço livre do NVMe (preservando >= 100 GB livres).',
                'Prevents streaming pager refusals (~2376 MB auto cap on 8 GB), avoids rendering above monitor size, and scales DirectStorage cache safely.',
              )}
            </p>
          </div>
          <div className="space-y-1">
            <div className="text-[11px] font-semibold text-[#A1A1AA]">
              {tr('Modo de Execução', 'Execution Mode')}
            </div>
            <SegmentedControl
              size="sm"
              value={config.execution_mode || 'nexus_optimized'}
              disabled={busy || running_status.running}
              onChange={async (m) => {
                try {
                  setBusy(true);
                  await api.saveLauncherConfig({ ...config, execution_mode: m });
                  await onRefresh();
                } catch (e) {
                  onToast('error', formatError(e));
                } finally {
                  setBusy(false);
                }
              }}
              options={[
                { value: 'original', label: 'Original' },
                { value: 'nexus_optimized', label: 'Nexus Optimized' },
                { value: 'nexus_research', label: 'Nexus Research' },
              ]}
            />
          </div>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-12 gap-3 text-xs">
          <div className="lg:col-span-7 space-y-2">
            <div className="font-semibold text-[#F4F4F5]">
              {tr('Perfil de Memória (RAM + VRAM + X3D)', 'Memory Optimization Profile')}
            </div>
            <div className="grid grid-cols-2 sm:grid-cols-3 gap-2">
              {(
                [
                  ['original', tr('Original', 'Original')],
                  ['balanced', tr('Equilibrado', 'Balanced')],
                  ['high_capacity', tr('Alta Capacidade (48GB+)', 'High Capacity (48GB+)')],
                  ['texture_integrity', tr('Integridade Texturas', 'Texture Integrity')],
                  ['max_native_perf', tr('Max Native Perf', 'Max Native Perf')],
                  ['adaptive_x3d', tr('Adaptive X3D', 'Adaptive X3D')],
                ] as const
              ).map(([id, label]) => {
                const active = (config.memory_profile || 'balanced') === id;
                return (
                  <button
                    key={id}
                    type="button"
                    disabled={busy || running_status.running}
                    onClick={async () => {
                      try {
                        setBusy(true);
                        await api.saveLauncherConfig({ ...config, memory_profile: id });
                        await onRefresh();
                      } catch (e) {
                        onToast('error', formatError(e));
                      } finally {
                        setBusy(false);
                      }
                    }}
                    className={`px-3 py-2 rounded-xl border text-left font-semibold transition-colors ${
                      active
                        ? 'bg-[#8B5CF6]/25 border-[#8B5CF6] text-white'
                        : 'bg-[#09090F] border-white/10 text-[#A1A1AA] hover:text-white'
                    }`}
                  >
                    {label}
                  </button>
                );
              })}
            </div>
          </div>

          <div className="lg:col-span-5 space-y-2">
            <div className="font-semibold text-[#F4F4F5]">
              {tr('Teto Seguro de Cache NVMe (mantém >= 100 GB livres)', 'Safe NVMe Cache Cap (keeps >= 100 GB free)')}
            </div>
            <SegmentedControl
              size="sm"
              value={String(config.nvme_cache_limit_gb || 25)}
              disabled={busy || running_status.running}
              onChange={async (v) => {
                try {
                  setBusy(true);
                  await api.saveLauncherConfig({ ...config, nvme_cache_limit_gb: Number(v) });
                  await onRefresh();
                } catch (e) {
                  onToast('error', formatError(e));
                } finally {
                  setBusy(false);
                }
              }}
              options={[
                { value: '10', label: '10 GB' },
                { value: '25', label: '25 GB' },
                { value: '50', label: '50 GB' },
                { value: '75', label: '75 GB' },
                { value: '100', label: '100 GB' },
              ]}
            />
            <div className="rounded-xl bg-[#09090F] border border-white/10 p-3 flex flex-col sm:flex-row sm:items-center justify-between gap-2 text-xs">
              <div>
                <div className="font-semibold text-[#F4F4F5]">
                  {tr('Spin Wait Experimental (`LARP_WAIT_SPIN_US`)', 'Experimental Spin Wait (`LARP_WAIT_SPIN_US`)')}
                </div>
                <div className="text-[11px] text-[#A1A1AA]">
                  {tr(
                    'Opt-in experimental (0 = padrão off, máx 200 µs em waits.rs). Requer benchmark A/B no seu processador antes de declarar benefício.',
                    'Experimental opt-in (0 = default off, max 200 µs in waits.rs). Requires host A/B benchmarking before claiming gains.',
                  )}
                </div>
              </div>
              <SegmentedControl
                size="sm"
                value={String(config.experimental_wait_spin_us || 0)}
                disabled={busy || running_status.running || config.execution_mode === 'original'}
                onChange={async (v) => {
                  try {
                    setBusy(true);
                    await api.saveLauncherConfig({ ...config, experimental_wait_spin_us: Number(v) });
                    await onRefresh();
                  } catch (e) {
                    onToast('error', formatError(e));
                  } finally {
                    setBusy(false);
                  }
                }}
                options={[
                  { value: '0', label: 'Off (0)' },
                  { value: '25', label: '25 µs' },
                  { value: '50', label: '50 µs' },
                  { value: '100', label: '100 µs' },
                ]}
              />
            </div>

            {streamingPlan && (
              <div className="rounded-xl bg-[#09090F] border border-white/10 p-2.5 text-[11px] space-y-1 text-[#D4D4D8]">
                <div className="flex flex-wrap gap-2">
                  <span>
                    <strong className="text-cyan-300">--stream-budget:</strong>{' '}
                    {streamingPlan.recommended_stream_budget_mb > 0
                      ? `${streamingPlan.recommended_stream_budget_mb} MB`
                      : 'auto (10+ GB)'}
                  </span>
                  <span>
                    <strong className="text-cyan-300">KEPT_MIPS:</strong>{' '}
                    {streamingPlan.recommended_kept_mips_mb} MB
                  </span>
                  <span>
                    <strong className="text-cyan-300">DSTORAGE_RAM:</strong>{' '}
                    {streamingPlan.recommended_dstorage_cache_gb} GB
                  </span>
                </div>
                <div className="text-[#A1A1AA]">
                  {tr('Orçamento WDDM:', 'WDDM Budget:')} {streamingPlan.wddm_budget_mb} MB ·{' '}
                  {tr('NVMe livre:', 'Free NVMe:')} {streamingPlan.nvme_free_gb.toFixed(1)} GB (
                  {tr('teto seguro:', 'safe cap:')} {streamingPlan.nvme_safe_cap_gb} GB)
                  {streamingPlan.recommended_wait_spin_us ? ` · WAIT_SPIN=${streamingPlan.recommended_wait_spin_us}µs` : ''}
                </div>
                {hardware.dxgi_memory?.scope_note && (
                  <div className="text-[10px] text-[#71717A]">{hardware.dxgi_memory.scope_note}</div>
                )}
              </div>
            )}
          </div>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
          <ToggleSwitch
            checked={config.adaptive_streaming_enabled}
            disabled={busy || running_status.running || config.execution_mode === 'original'}
            onChange={async (v) => {
              try {
                setBusy(true);
                await api.saveLauncherConfig({ ...config, adaptive_streaming_enabled: v });
                await onRefresh();
              } catch (e) {
                onToast('error', formatError(e));
              } finally {
                setBusy(false);
              }
            }}
            label={tr('Adaptive Streaming (--stream-budget inteligente)', 'Adaptive Streaming (smart --stream-budget)')}
            description={tr('Eleva o teto de ~2376 MB para 2700–3200 MB em 8 GB evitando texturas ausentes.', 'Raises ~2376 MB auto cap to 2700–3200 MB on 8 GB GPUs.')}
          />
          <ToggleSwitch
            checked={config.auto_clamp_oversized_resolution}
            disabled={busy || running_status.running || config.execution_mode === 'original'}
            onChange={async (v) => {
              try {
                setBusy(true);
                await api.saveLauncherConfig({ ...config, auto_clamp_oversized_resolution: v });
                await onRefresh();
              } catch (e) {
                onToast('error', formatError(e));
              } finally {
                setBusy(false);
              }
            }}
            label={tr('Alinhar swap chain ao monitor do jogo (opt-in)', 'Align swap chain to target game monitor (opt-in)')}
            description={tr(
              'Desligado por padrão para preservar espelhamento, display secundário maior ou supersampling/DSR intencional.',
              'Off by default so multi-display setups, mirroring, or intentional DSR supersampling stay untouched.',
            )}
          />
          <ToggleSwitch
            checked={config.diag_card_times || config.execution_mode === 'nexus_research'}
            disabled={busy || running_status.running || config.execution_mode === 'nexus_research'}
            onChange={async (v) => {
              try {
                setBusy(true);
                await api.saveLauncherConfig({ ...config, diag_card_times: v });
                await onRefresh();
              } catch (e) {
                onToast('error', formatError(e));
              } finally {
                setBusy(false);
              }
            }}
            label={tr('Diagnóstico de filas GPU (LARP_CARD_TIMES=1)', 'GPU Queue Profiler (LARP_CARD_TIMES=1)')}
            description={tr('Mede esperas entre command lists e Copy Queue. Mantenha OFF em benchmarks normais de FPS.', 'Measures between-lists & copy-queue stalls. Keep OFF for normal FPS tests.')}
          />
          <ToggleSwitch
            checked={config.diag_d3d12_debug}
            disabled={busy || running_status.running}
            onChange={async (v) => {
              try {
                setBusy(true);
                await api.saveLauncherConfig({ ...config, diag_d3d12_debug: v });
                await onRefresh();
              } catch (e) {
                onToast('error', formatError(e));
              } finally {
                setBusy(false);
              }
            }}
            label={tr('D3D12 Debug Layer (LARP_D3D12_DEBUG=1)', 'D3D12 Debug Layer (LARP_D3D12_DEBUG=1)')}
            description={tr('Apenas pesquisa/Research de barreiras e descritores — reduz FPS enquanto ativo.', 'Research only for barriers/descriptors — lowers FPS while active.')}
          />
        </div>
      </div>

      {/* Super Card Unificado: Nexus Turbo Booster (NVIDIA & AMD — LARP v1.3.0+ Ready) */}
      <div className="nexus-panel rounded-2xl p-5 space-y-4 border border-[#8B5CF6]/45 bg-gradient-to-br from-[#8B5CF6]/15 via-[#11111B] to-cyan-500/10">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div className="space-y-1 max-w-3xl">
            <div className="flex flex-wrap items-center gap-2">
              <Zap className="w-5 h-5 text-[#FBBF24]" />
              <h3 className="text-base font-extrabold text-white">
                {tr(
                  'Nexus Turbo Booster (NVIDIA & AMD · LARP v1.3.0+ Ready)',
                  'Nexus Turbo Booster (NVIDIA & AMD · LARP v1.3.0+ Ready)',
                )}
              </h3>
              <StatusBadge tone={config.nexus_booster_enabled ? 'success' : 'neutral'}>
                {config.nexus_booster_enabled ? tr('ATIVO', 'ACTIVE') : tr('DESATIVADO', 'OFF')}
              </StatusBadge>
            </div>
            <p className="text-xs text-[#D4D4D8] leading-relaxed">
              {tr(
                'Combina as otimizações de engenharia mais fortes disponíveis no LARP (`v1.2.4` / `v1.3.0+` NVIDIA e AMD): núcleos rápidos (`LARP_CORES=fast`), áudio travado sem reverb/cortes (`LARP_AUDIO_LOCK=1` + `LARP_DSP_REVERB=0`), salto de command-lists vazias (`LARP_OPT_SKIP_UNTOUCHED_LISTS=1`), cache persistente do DirectStorage em disco (`LARP_DSTORAGE_CACHE_GB` em 16+ GB RAM) e liberação assíncrona (`LARP_OPT_RELEASE_HELD=1`).',
                'Combines verified high-throughput LARP flags (`v1.2.4` / `v1.3.0+` NVIDIA & AMD): fast core affinity (`LARP_CORES=fast`), stutter-free audio (`LARP_AUDIO_LOCK=1` + `LARP_DSP_REVERB=0`), untouched list skipping (`LARP_OPT_SKIP_UNTOUCHED_LISTS=1`), persistent on-disk DirectStorage cache (`LARP_DSTORAGE_CACHE_GB` on 16+ GB RAM), and background release (`LARP_OPT_RELEASE_HELD=1`).',
              )}
            </p>
          </div>
          <ToggleSwitch
            checked={config.nexus_booster_enabled}
            disabled={busy || running_status.running}
            onChange={async (v) => {
              try {
                setBusy(true);
                await api.setNexusBooster(v, config.doomsday_audio_fix, config.doomsday_safe_queues);
                await onRefresh();
                onToast(
                  'success',
                  v
                    ? tr('Nexus Turbo Booster ATIVADO para NVIDIA e AMD!', 'Nexus Turbo Booster ENABLED for NVIDIA & AMD!')
                    : tr('Nexus Turbo Booster desativado.', 'Nexus Turbo Booster disabled.'),
                );
              } catch (e) {
                onToast('error', formatError(e));
              } finally {
                setBusy(false);
              }
            }}
            label={config.nexus_booster_enabled ? tr('Booster Ligado', 'Booster On') : tr('Ligar Booster', 'Enable Booster')}
          />
        </div>
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-3 text-xs">
          <div className="rounded-xl bg-[#09090F] border border-white/10 p-3">
            <ToggleSwitch
              checked={config.doomsday_safe_queues}
              disabled={busy || running_status.running}
              onChange={async (v) => {
                try {
                  setBusy(true);
                  await api.setNexusBooster(config.nexus_booster_enabled, config.doomsday_audio_fix, v);
                  await onRefresh();
                } catch (e) {
                  onToast('error', formatError(e));
                } finally {
                  setBusy(false);
                }
              }}
              label={tr(
                'Escudo Fila Única (`LARP_ONE_QUEUE=1`) · Anti-Crash 0x887A0005 / 0x887A0006',
                'Single-Queue Shield (`LARP_ONE_QUEUE=1`) · Anti-Crash 0x887A0005 / 0x887A0006',
              )}
              description={tr(
                'Opt-in (v1.3.0+): mantém Compute na fila Graphics. Em NVIDIA deixe Off para máximo paralelismo; ative somente se tiver Device Hung.',
                'Opt-in (v1.3.0+): serializes Compute onto the Graphics host queue. Keep Off on NVIDIA for max throughput unless seeing Device Hung.',
              )}
            />
          </div>
          <div className="rounded-xl bg-[#09090F] border border-white/10 p-3 text-[#A1A1AA] space-y-1">
            <div className="font-semibold text-white">
              {tr('Flags reais sem flicker injetados no LARP:', 'Zero-flicker Booster flags injected:')}
            </div>
            <div>• <code>LARP_CORES=fast</code> · <code>LARP_DSP_REVERB=0</code> · <code>LARP_AUDIO_LOCK=1</code> · <code>LARP_OPT_RELEASE_HELD=1</code></div>
            <div>• <code>LARP_OPT_SKIP_UNTOUCHED_LISTS=1</code> · <code>LARP_DSTORAGE_CACHE_GB=4/8</code> · <code>LARP_XMA_PRIORITY=1</code> · <code>LARP_DSTORAGE_STAGING_MB=64</code>{config.doomsday_safe_queues ? ' · LARP_ONE_QUEUE=1' : ''}</div>
          </div>
        </div>
      </div>

      {/* MOD 3 EM DESTAQUE: QUALIDADE + ALTO FPS (TODAS AS RESOLUÇÕES) */}
      <div
        className={`rounded-2xl border p-5 flex flex-col justify-between gap-4 ${
          config.mod_quality_fps_boost
            ? 'bg-gradient-to-br from-[#38BDF8]/18 to-[#11111B] border-[#38BDF8]/55 shadow-[0_0_28px_rgba(56,189,248,0.16)]'
            : 'nexus-panel'
        }`}
      >
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="space-y-1 max-w-3xl">
            <div className="flex flex-wrap items-center gap-2">
              <Sparkles className="w-5 h-5 text-[#38BDF8]" />
              <h3 className="text-lg font-bold text-white">
                {tr(
                  'Mod Qualidade + Alto FPS (Todas as Resoluções)',
                  'Quality + High FPS Mod (All Resolutions)',
                )}
              </h3>
              <StatusBadge tone="info">{tr('Preserva sua resolução', 'Keeps your resolution')}</StatusBadge>
            </div>
            <p className="text-xs text-[#D4D4D8] leading-relaxed">
              {lang === 'en-US' ? (
                <>
                  Exclusive preset with reversible snapshot keeping your chosen resolution: pick <strong className="text-white">Quality + Smooth</strong>, <strong className="text-white">Max Real FPS</strong>, or <strong className="text-white">Ultra 40+ FPS</strong> (zero-flicker: leaves core lighting/GI/shadows untouched and trims extra RT, heavy shadows, water, and volumetrics + activates Nexus Turbo Booster and Frame Gen).
                </>
              ) : (
                <>
                  Preset exclusivo com snapshot reversível preservando sua resolução: escolha entre <strong className="text-white">Qualidade + Fluidez</strong>, <strong className="text-white">Alto FPS Real</strong> ou <strong className="text-white">Ultra 40+ FPS</strong> (zero-flicker: mantém iluminação/GI/sombras base intactos e alivia apenas RT extra, sombras pesadas, água e volumetria + ativa o Nexus Turbo Booster e Frame Generation 2×–4×).
                </>
              )}
            </p>
            {is8GbOrLessVram && (
              <div className="space-y-1.5">
                <div className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-500/15 border border-emerald-500/35 px-2.5 py-1 text-[11px] font-medium text-emerald-300">
                  {tr(
                    `Escudo Anti-2FPS ativo (${(hardware.gpu.vram_mb / 1024).toFixed(1)} GB VRAM): LARP_KEPT_MIPS_MB=128 · bvh_quality=low · texturas ${['3x', '4x', '5x', '6x'].includes((config.mod_quality_fps_fg || '').toLowerCase()) ? '2 levels down' : '1 level down'} · stream_budget=default`,
                    `Anti-2FPS Shield Active (${(hardware.gpu.vram_mb / 1024).toFixed(1)} GB VRAM): LARP_KEPT_MIPS_MB=128 · bvh_quality=low · textures ${['3x', '4x', '5x', '6x'].includes((config.mod_quality_fps_fg || '').toLowerCase()) ? '2 levels down' : '1 level down'} · stream_budget=default`,
                  )}
                </div>
                {['4x', '5x', '6x'].includes((config.mod_quality_fps_fg || '').toLowerCase()) && (
                  <div className="rounded-lg bg-amber-500/15 border border-amber-400/40 px-2.5 py-1.5 text-[11px] text-amber-200 flex items-start gap-2">
                    <AlertTriangle className="w-3.5 h-3.5 text-amber-300 shrink-0 mt-0.5" />
                    <span>
                      {tr(
                        'Aviso 8 GB VRAM: Frame Gen 4×/5×/6× não aumenta o FPS base nativo (~16–22) e consome +200–350 MB extras de VRAM (podendo derrubar para 2 FPS ao abrir o celular, dirigir ou entrar em 1ª pessoa). Recomendado em 8 GB: Alto FPS Real + FG 2× ou 3× (com Ultra 40+ FPS + 2× para máxima folga).',
                        '8 GB VRAM Warning: 4×/5×/6× Frame Gen never increases base FPS (~16–22) and uses +200–350 MB extra VRAM (risking 2 FPS stalls when opening phone, driving, or entering 1st person). Recommended on 8 GB: Max Real FPS + 2×/3× FG (or Ultra 40+ FPS + 2×).',
                      )}
                    </span>
                  </div>
                )}
              </div>
            )}
          </div>
          <StatusBadge tone={config.mod_quality_fps_boost ? 'success' : 'neutral'}>
            {config.mod_quality_fps_boost ? tr('Ativo', 'Enabled') : tr('Desativado', 'Disabled')}
          </StatusBadge>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-12 gap-4 items-start">
          <div className="lg:col-span-6 space-y-3">
            <div className="bg-[#09090F] border border-white/10 rounded-xl p-2">
              <ToggleSwitch
                checked={config.mod_quality_fps_boost}
                disabled={busy}
                onChange={(v) => toggleQualityFpsBoost(v)}
                label={tr(
                  'Ativar Mod Qualidade + Alto FPS (com snapshot reversível)',
                  'Enable Quality + High FPS Mod (with reversible snapshot)',
                )}
                description={tr(
                  'Salva suas configurações antes de aplicar e nunca sobrescreve sua resolução.',
                  'Saves your INI snapshot before applying and never overrides your resolution.',
                )}
              />
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs">
              <div className="space-y-1.5">
                <span className="font-semibold text-[#A1A1AA]">
                  {tr('Perfil do Mod', 'Mod Tier')}
                </span>
                <SegmentedControl
                  size="sm"
                  value={config.mod_quality_fps_tier || 'quality'}
                  disabled={busy}
                  onChange={(t) => toggleQualityFpsBoost(config.mod_quality_fps_boost, t)}
                  options={[
                    { value: 'quality', label: tr('Qualidade + Fluidez', 'Quality + Smooth') },
                    { value: 'high_fps', label: tr('Alto FPS Real', 'Max Real FPS') },
                    { value: 'ultra_40fps', label: 'Ultra 40+ FPS' },
                  ]}
                />
              </div>

              <div className="space-y-1.5">
                <span className="font-semibold text-[#A1A1AA]">
                  {tr('Frame Generation (Fluidez)', 'Frame Generation (Fluidity)')}
                </span>
                <SegmentedControl
                  size="sm"
                  value={config.mod_quality_fps_fg || '2x'}
                  disabled={busy}
                  onChange={(fg) => toggleQualityFpsBoost(config.mod_quality_fps_boost, undefined, fg)}
                  options={[
                    { value: 'off', label: 'Off' },
                    { value: '2x', label: '2×' },
                    { value: '3x', label: '3×' },
                    { value: '4x', label: '4×' },
                    { value: '5x', label: '5×' },
                    { value: '6x', label: '6×' },
                  ]}
                />
              </div>
            </div>

            <div className="bg-[#09090F] border border-white/10 rounded-xl p-2.5">
              <ToggleSwitch
                checked={config.mod_quality_fps_mfg_unlocker}
                disabled={busy}
                onChange={(v) => toggleQualityFpsBoost(config.mod_quality_fps_boost, undefined, undefined, v)}
                label={tr(
                  'Ativar MFG Unlocker integrado (LARP_MFG_UNLOCKER=1)',
                  'Enable built-in MFG Unlocker (LARP_MFG_UNLOCKER=1)',
                )}
                description={tr(
                  'Libera 3×/4× em placas RTX 40 (GPUs RTX 50 já suportam Multi-Frame Gen nativamente).',
                  'Unlocks 3×/4× on RTX 40 GPUs (RTX 50 GPUs already support Multi-Frame Gen natively).',
                )}
              />
            </div>

            {activeEdition !== 'amd' && (
              <div className="space-y-1.5 text-xs">
                <span className="font-semibold text-[#A1A1AA]">
                  {tr('Preset DLSS (LARP_DLSS_PRESET)', 'DLSS Preset (LARP_DLSS_PRESET)')}
                </span>
                <SegmentedControl
                  size="sm"
                  value={config.dlss_preset || ''}
                  disabled={busy || running_status.running}
                  onChange={async (preset) => {
                    try {
                      setBusy(true);
                      await api.saveLauncherConfig({ ...config, dlss_preset: preset });
                      await onRefresh();
                      onToast(
                        'success',
                        tr(
                          `Preset DLSS ajustado para: ${preset ? preset : 'Auto (E em 8 GB)'}`,
                          `DLSS Preset set to: ${preset ? preset : 'Auto (E on 8 GB)'}`,
                        ),
                      );
                    } catch (e) {
                      onToast('error', formatError(e));
                    } finally {
                      setBusy(false);
                    }
                  }}
                  options={[
                    { value: '', label: tr('Auto (E em 8 GB)', 'Auto (E 8GB)') },
                    { value: 'E', label: 'E (CNN +FPS)' },
                    { value: 'K', label: 'K (Equil.)' },
                    { value: 'M', label: 'M (Qual.)' },
                  ]}
                />
              </div>
            )}
          </div>

          <div className="lg:col-span-6 rounded-xl bg-[#09090F] border border-white/10 p-4 text-xs space-y-2">
            <div className="font-semibold text-[#38BDF8] flex items-center gap-1.5">
              <Info className="w-4 h-4 shrink-0" />
              {tr('Lendo o overlay FPS / FG e diferença 720p vs 1080p', 'Understanding FPS / FG overlay & 720p vs 1080p clarity')}
            </div>
            <p className="text-[#D4D4D8] leading-relaxed">
              {lang === 'en-US' ? (
                <>
                  In the overlay (<code>18 FPS  FG 37</code>), the first number (<code>18</code>) is real base FPS and <strong className="text-white">FG 37</strong> is final displayed FPS. To reach higher real FPS, use <strong className="text-white">Ultra 40+ FPS</strong> with DLSS Preset <strong className="text-white">E</strong> + Nexus Turbo Booster.
                </>
              ) : (
                <>
                  No overlay (<code>18 FPS  FG 37</code>), o primeiro número (<code>18</code>) é o FPS base real do motor e <strong className="text-white">FG 37</strong> é o FPS final exibido com Frame Generation. Para buscar <strong className="text-white">35–45+ FPS reais</strong>, selecione <strong className="text-white">Ultra 40+ FPS</strong> com Preset DLSS <strong className="text-white">E</strong> — ele libera GPU/VRAM e corrige <code>object_detail_distance</code> + Nexus Turbo Booster no LARP.
                </>
              )}
            </p>
            <p className="text-[#A1A1AA] leading-relaxed">
              {lang === 'en-US' ? (
                <>
                  At <code>720p</code>, LARP stretches borderless: <code>DLSS Quality</code> drops internal res to <code>480p</code> (so the mod uses <strong className="text-white">Ultra Quality + 0.4</strong>), while <code>1080p</code>/<code>936p</code> keeps crisper edges.
                </>
              ) : (
                <>
                  Em <code>720p</code> no LARP a janela estica para o monitor: com <code>DLSS Quality</code> o render interno cai para <code>480p</code> (por isso em <code>720p</code> o mod aplica <strong className="text-white">Ultra Quality + nitidez 0.4</strong>), enquanto em <code>1080p</code> ou <code>936p + Equilibrado/Desempenho</code> a imagem reconstrói muito melhor.
                </>
              )}
            </p>
          </div>
        </div>
      </div>

      {/* Monitor & Liberador de VRAM em 2º Plano */}
      {bgVram && (bgVram.gpu_used_mb !== null || bgVram.heavy_apps.length > 0) && (
        <div
          className={`rounded-2xl border p-5 space-y-3 ${
            is8GbOrLessVram && (bgVram.non_game_vram_mb ?? 0) > 4096
              ? 'bg-gradient-to-br from-amber-500/15 to-[#11111B] border-amber-400/45'
              : 'nexus-panel'
          }`}
        >
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="space-y-0.5">
              <div className="flex flex-wrap items-center gap-2">
                <MemoryStick className="w-5 h-5 text-amber-300" />
                <h3 className="text-base font-bold text-white">
                  {tr('Monitor & Liberador de VRAM em 2º Plano', 'Background VRAM Monitor & Liberator')}
                </h3>
                {(bgVram.non_game_vram_mb ?? bgVram.gpu_used_mb) !== null && bgVram.gpu_total_mb !== null && (
                  <StatusBadge
                    tone={
                      is8GbOrLessVram && (bgVram.non_game_vram_mb ?? 0) > 4096
                        ? 'warning'
                        : 'success'
                    }
                  >
                    {tr(
                      `${(((bgVram.non_game_vram_mb ?? bgVram.gpu_used_mb) ?? 0) / 1024).toFixed(1)} / ${(bgVram.gpu_total_mb / 1024).toFixed(1)} GB fora do jogo`,
                      `${(((bgVram.non_game_vram_mb ?? bgVram.gpu_used_mb) ?? 0) / 1024).toFixed(1)} / ${(bgVram.gpu_total_mb / 1024).toFixed(1)} GB non-game`,
                    )}
                  </StatusBadge>
                )}
              </div>
              <p className="text-xs text-[#A1A1AA]">
                {tr(
                  'Alerta na Tela Inicial só aparece acima de 4 GB ocupados fora do jogo. Apps gráficos em 2º plano podem ser fechados aqui.',
                  'Home banner alerts only above 4 GB non-game VRAM. Close heavy background GPU apps below.',
                )}
              </p>
            </div>
            <button
              type="button"
              disabled={busy}
              onClick={refreshBgVram}
              className="px-3 py-1.5 rounded-xl text-xs font-medium bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1.5"
            >
              <RefreshCw className="w-3.5 h-3.5" /> {tr('Reescanear', 'Rescan')}
            </button>
          </div>

          {bgVram.heavy_apps.length > 0 ? (
            <>
              <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-2.5 text-xs">
                {bgVram.heavy_apps.map((app) => {
                  const checked = Boolean(selectedBgApps[app.process_name]);
                  return (
                    <label
                      key={app.process_name}
                      className={`flex items-start gap-2.5 rounded-xl p-3 border cursor-pointer transition-colors ${
                        checked
                          ? 'bg-amber-500/10 border-amber-400/40'
                          : 'bg-[#09090F] border-white/10 hover:border-white/25'
                      }`}
                    >
                      <input
                        type="checkbox"
                        checked={checked}
                        onChange={(e) => {
                          setConfirmKillBg(false);
                          setSelectedBgApps((prev) => ({
                            ...prev,
                            [app.process_name]: e.target.checked,
                          }));
                        }}
                        className="mt-0.5 accent-[#8B5CF6]"
                      />
                      <div className="min-w-0 flex-1">
                        <div className="font-semibold text-white truncate">
                          {app.display_name}{' '}
                          <span className="text-[#A1A1AA] font-normal">({app.instance_count}×)</span>
                        </div>
                        <div className="text-[11px] text-amber-200">{app.estimated_vram_note}</div>
                        <div className="text-[11px] text-[#A1A1AA]">RAM: {app.ram_mb} MB</div>
                        {app.auto_respawns_note && (
                          <div className="text-[10px] text-rose-300 mt-0.5 leading-snug">
                            {app.auto_respawns_note}
                          </div>
                        )}
                      </div>
                    </label>
                  );
                })}
              </div>

              <div className="flex flex-wrap items-center justify-between gap-2 pt-1 text-xs">
                <span className="text-[#A1A1AA]">
                  {tr(
                    'Somente apps gráficos selecionados acima podem ser fechados (nunca fecha sistema, launcher ou jogo).',
                    'Only selected background GPU apps above can be closed (never touches system, launcher, or game).',
                  )}
                </span>
                {!confirmKillBg ? (
                  <button
                    type="button"
                    disabled={
                      busy ||
                      !bgVram.heavy_apps.some((a) => selectedBgApps[a.process_name])
                    }
                    onClick={() => setConfirmKillBg(true)}
                    className="px-4 py-2 rounded-xl font-semibold bg-amber-500/20 border border-amber-400/45 text-amber-100 hover:bg-amber-500/30 disabled:opacity-40"
                  >
                    {tr('Fechar selecionados e liberar VRAM', 'Close selected & free VRAM')}
                  </button>
                ) : (
                  <div className="flex items-center gap-2">
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => setConfirmKillBg(false)}
                      className="px-3 py-1.5 rounded-lg bg-[#191927] border border-white/10 text-[#D4D4D8]"
                    >
                      {tr('Cancelar', 'Cancel')}
                    </button>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={async () => {
                        const targets = bgVram.heavy_apps
                          .filter((a) => selectedBgApps[a.process_name])
                          .map((a) => a.process_name);
                        if (targets.length === 0) return;
                        try {
                          setBusy(true);
                          const killed = await api.closeBackgroundVramApps(targets);
                          setConfirmKillBg(false);
                          await refreshBgVram();
                          onToast(
                            'success',
                            tr(
                              `${killed} processo(s) encerrado(s) — VRAM liberada!`,
                              `${killed} process(es) closed — VRAM freed!`,
                            ),
                          );
                        } catch (e) {
                          onToast('error', formatError(e));
                        } finally {
                          setBusy(false);
                        }
                      }}
                      className="px-4 py-1.5 rounded-lg font-bold bg-rose-600 hover:bg-rose-500 text-white"
                    >
                      {tr('Confirmar fechamento', 'Confirm close')}
                    </button>
                  </div>
                )}
              </div>
            </>
          ) : (
            <div className="text-xs text-emerald-300">
              {tr(
                'Nenhum consumidor pesado de VRAM em 2º plano detectado neste momento.',
                'No heavy background VRAM consumers detected right now.',
              )}
            </div>
          )}
        </div>
      )}

      <div className="grid grid-cols-1 xl:grid-cols-2 gap-5">
        {/* MOD 1: TURBO SHADER & PIPELINE CACHE */}
        <div
          className={`rounded-2xl border p-5 flex flex-col justify-between gap-5 ${
            config.mod_shader_turbo_cache
              ? 'bg-gradient-to-br from-[#8B5CF6]/20 to-[#11111B] border-[#8B5CF6]/55 shadow-[0_0_28px_rgba(139,92,246,0.18)]'
              : 'nexus-panel'
          }`}
        >
          <div className="space-y-4">
            <div className="flex items-start justify-between gap-3">
              <div className="space-y-1">
                <div className="flex items-center gap-2">
                  <HardDrive className="w-5 h-5 text-[#A78BFA]" />
                  <h3 className="text-lg font-bold text-white">
                    {tr('Mod Turbo Cache de Shaders & Pipelines', 'Turbo Shader & Pipeline Cache Mod')}
                  </h3>
                </div>
                <p className="text-xs text-[#D4D4D8]">
                  {tr(
                    `Salva e reaproveita localmente todo novo pipeline/shader compilado em disco e utiliza sua RAM disponível (${totalRamGb} GB) para mantê-los residentes, reduzindo recompilações em áreas novas.`,
                    `Saves and reuses every compiled pipeline/shader locally on disk and keeps drawn pipelines resident in your available RAM (${totalRamGb} GB) to avoid repeat stutters in new areas.`,
                  )}
                </p>
              </div>
              <StatusBadge tone={config.mod_shader_turbo_cache ? 'success' : 'neutral'}>
                {config.mod_shader_turbo_cache ? tr('Ativo', 'Enabled') : tr('Desativado', 'Disabled')}
              </StatusBadge>
            </div>

            <div className="bg-[#09090F] border border-white/10 rounded-xl p-2 space-y-1.5">
              <ToggleSwitch
                checked={config.mod_shader_turbo_cache}
                disabled={busy}
                onChange={(v) => toggleShaderTurbo(v)}
                label={tr(
                  'Ativar Modo Rápido de Shaders & Pipelines (RAM + Disco)',
                  'Enable Fast Shader & Pipeline Cache (RAM + Disk)',
                )}
                description={tr(
                  'Ativa LARP_KEEP_DRAWN_PIPELINES=1, LARP_KEEP_WORLD_LOAD=1, priority=normal e threads máx., pulando ~83k blobs já em cache no boot.',
                  'Enables LARP_KEEP_DRAWN_PIPELINES=1, LARP_KEEP_WORLD_LOAD=1, priority=normal & max threads while skipping ~83k cached blobs at boot.',
                )}
              />
              <ToggleSwitch
                checked={config.mod_shader_isolate_cache_by_version}
                disabled={busy}
                onChange={(v) => toggleShaderTurbo(config.mod_shader_turbo_cache, undefined, undefined, undefined, v)}
                label={tr(
                  'Isolar cache por versão (desligado = Dualidade Compartilhada)',
                  'Isolate cache per version (OFF = Shared Duality Pool)',
                )}
                description={tr(
                  'Padrão recomendado DESLIGADO (Dualidade): o LARP usa chaves BLAKE3 por tradutor e driver, reaproveitando shaders entre versões sem sobrescrever. Se ligar, cria cofre separado e pré-semeia via hardlink.',
                  'Recommended OFF (Duality): LARP keys blobs by BLAKE3 per translator & driver so versions reuse compatible shaders without overwriting. Turning ON creates a hardlink-seeded vault.',
                )}
              />
              <ToggleSwitch
                checked={config.mod_shader_preload_all_pso}
                disabled={busy}
                onChange={(v) => toggleShaderTurbo(config.mod_shader_turbo_cache, undefined, undefined, v)}
                label={tr(
                  'Avançado: Pré-carregar TODOS os ~89k PSOs no boot (lento)',
                  'Advanced: Preload ALL ~89k PSOs at startup (slow)',
                )}
                description={tr(
                  'Ativa keep_graphics_pipelines=on. Deixa a abertura bem mais demorada (lê ~89k em vez de ~6k blobs); desligado por padrão.',
                  'Forces keep_graphics_pipelines=on. Makes startup much slower (~89k vs ~6k blobs loaded); kept OFF by default.',
                )}
              />
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs">
              <div className="space-y-1.5">
                <span className="font-semibold text-[#A1A1AA]">
                  {tr('Threads de pré-carregamento no boot', 'Startup preload threads')}
                </span>
                <SegmentedControl
                  size="sm"
                  value={config.mod_shader_preload_threads || 'max'}
                  disabled={busy}
                  onChange={(t) => toggleShaderTurbo(config.mod_shader_turbo_cache, t, undefined)}
                  options={[
                    { value: 'medium', label: tr('Médio', 'Medium') },
                    { value: 'high', label: tr('Alto', 'High') },
                    { value: 'max', label: tr('Máx.', 'Max') },
                  ]}
                />
              </div>

              <div className="space-y-1.5">
                <span className="font-semibold text-[#A1A1AA]">
                  {tr('Cache de Mipmaps na VRAM (`LARP_KEPT_MIPS_MB`)', 'VRAM Mipmap Cache (`LARP_KEPT_MIPS_MB`)')}
                </span>
                <SegmentedControl
                  size="sm"
                  value={
                    is8GbOrLessVram
                      ? '0'
                      : String(config.mod_shader_kept_mips_mb > 2048 ? 1024 : config.mod_shader_kept_mips_mb)
                  }
                  disabled={busy || is8GbOrLessVram}
                  onChange={(m) => toggleShaderTurbo(config.mod_shader_turbo_cache, undefined, Number(m))}
                  options={[
                    { value: '0', label: tr('Auto (LARP nativo)', 'Auto (native LARP)') },
                    { value: '256', label: '256 MB' },
                    { value: '512', label: '512 MB' },
                    { value: '1024', label: '1 GB' },
                  ]}
                />
                {is8GbOrLessVram && (
                  <p className="text-[10px] text-emerald-300/90">
                    {tr(
                      'Modo Automático ativo na sua GPU (<= 8 GB VRAM): o LARP mantém ~297 MB adaptativos de mipmaps (sem injetar =0) evitando texturas piscando entre borrado e nítido.',
                      'Automatic mode active on your <= 8 GB VRAM GPU: LARP keeps an adaptive ~297 MB mipmap budget (never forcing =0) to prevent blurry/sharp texture popping.',
                    )}
                  </p>
                )}
              </div>
            </div>

            <div className="rounded-xl bg-[#09090F] border border-white/10 p-3.5 text-xs space-y-1.5">
              <div className="font-semibold text-[#A78BFA] flex items-center gap-1.5">
                <CheckCircle2 className="w-3.5 h-3.5" />
                {tr('Flags reais aplicadas no LARP:', 'Real flags injected into LARP:')}
              </div>
              <div className="font-mono text-[11px] text-[#D4D4D8] space-y-0.5">
                <div>
                  • settings.ini [layer]: keep_graphics_pipelines ={' '}
                  {config.mod_shader_turbo_cache && config.mod_shader_preload_all_pso ? 'on' : 'default'}
                </div>
                <div>
                  • LARP_KEEP_GRAPHICS_PIPELINES={config.mod_shader_preload_all_pso ? '1' : '0'} · LARP_KEEP_WORLD_LOAD=1 · LARP_KEEP_DRAWN_PIPELINES=1
                </div>
                <div>• LARP_PIPELINE_HOLD_PRIORITY=normal · LARP_PIPELINE_BLOBS=1</div>
                <div>
                  • LARP_PRELOAD_THREADS={config.mod_shader_preload_threads || 'max'} · LARP_KEPT_MIPS_MB=
                  {is8GbOrLessVram || config.mod_shader_kept_mips_mb === 0
                    ? 'auto (nativo LARP ~297 MB)'
                    : config.mod_shader_kept_mips_mb} · Dualidade:{' '}
                  {config.mod_shader_isolate_cache_by_version ? tr('Isolado (c/ pré-seed)', 'Isolated (w/ pre-seed)') : tr('Pool Compartilhado (ON)', 'Shared Pool (ON)')}
                </div>
                <div>
                  • LARP_TRAINER={config.larp_trainer_enabled ? '1' : '0'} · LARP_HDR={config.larp_hdr_enabled ? '1' : '0'}
                </div>
              </div>
              <p className="text-[11px] text-[#A1A1AA] pt-1 border-t border-white/5">
                {tr(
                  'Transparência técnica: manter keep_graphics_pipelines=on força o LARP a carregar todos os ~89.320 PSOs na abertura. Deixando essa opção desligada (padrão agora), o LARP pula ~83k blobs no boot e mantém em RAM os shaders desenhados + mundo. Além disso, o isolamento por versão evita que atualizações/rollbacks destruam seu cache já compilado.',
                  'Technical honesty: forcing keep_graphics_pipelines=on makes LARP load all ~89,320 PSOs on startup. With that option OFF (new default), LARP skips ~83k blobs at boot while keeping drawn + world pipelines in RAM. Version isolation also prevents upgrades/rollbacks from overwriting an older compiled cache.',
                )}
              </p>
            </div>
          </div>

          <div className="pt-3 border-t border-white/10 space-y-2.5">
            <div className="text-xs font-semibold text-[#D4D4D8] flex items-center gap-1.5">
              <Archive className="w-3.5 h-3.5 text-[#A78BFA]" />
              {tr('Banco Local Portátil de Shaders & Pipelines (`.zip`)', 'Portable Local Shader & Pipeline Pack (`.zip`)')}
            </div>
            <div className="flex flex-wrap gap-2">
              <button
                type="button"
                disabled={busy || running_status.running}
                onClick={async () => {
                  try {
                    setBusy(true);
                    const rep = await api.syncShaderCacheDuality();
                    await onRefresh();
                    const total = rep.linked_files + rep.copied_files;
                    onToast(
                      'success',
                      tr(
                        `Dualidade sincronizada: ${total} shaders/blobs reaproveitados (${rep.skipped_existing} já existiam).`,
                        `Duality synced: ${total} shaders/blobs reused (${rep.skipped_existing} already present).`,
                      ),
                    );
                  } catch (e) {
                    onToast('error', formatError(e));
                  } finally {
                    setBusy(false);
                  }
                }}
                className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-emerald-500/15 border border-emerald-500/40 text-emerald-300 hover:bg-emerald-500/25 flex items-center gap-1.5 disabled:opacity-40"
              >
                <RefreshCw className="w-3.5 h-3.5" /> {tr('Unificar Shaders (Dualidade)', 'Unify Shaders (Duality)')}
              </button>
              <button
                type="button"
                disabled={busy}
                onClick={handleExportShaderPack}
                className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1.5"
              >
                <Download className="w-3.5 h-3.5" /> {tr('Exportar Shaders/Pipelines (.zip)', 'Export Shaders/Pipelines (.zip)')}
              </button>
              <button
                type="button"
                disabled={busy || running_status.running}
                onClick={handleImportShaderPack}
                className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#191927] border border-white/15 hover:border-[#34D399] text-white flex items-center gap-1.5 disabled:opacity-40"
              >
                <Upload className="w-3.5 h-3.5" /> {tr('Importar Pacote Local (.zip)', 'Import Local Pack (.zip)')}
              </button>
            </div>
            <div className="pt-2 border-t border-white/10 space-y-1.5">
              <ToggleSwitch
                checked={config.larp_trainer_enabled}
                disabled={busy}
                onChange={async (v) => {
                  try {
                    setBusy(true);
                    await api.saveLauncherConfig({ ...config, larp_trainer_enabled: v });
                    await onRefresh();
                  } catch (e) {
                    onToast('error', formatError(e));
                  } finally {
                    setBusy(false);
                  }
                }}
                label={tr('Menu Trainer Integrado do LARP (`LARP_TRAINER=1`)', 'Built-in LARP Trainer Menu (`LARP_TRAINER=1`)')}
              />
              <ToggleSwitch
                checked={config.larp_hdr_enabled}
                disabled={busy}
                onChange={async (v) => {
                  try {
                    setBusy(true);
                    await api.saveLauncherConfig({ ...config, larp_hdr_enabled: v });
                    await onRefresh();
                  } catch (e) {
                    onToast('error', formatError(e));
                  } finally {
                    setBusy(false);
                  }
                }}
                label={tr('Saída HDR10 Experimental (`LARP_HDR=1`)', 'Experimental HDR10 Output (`LARP_HDR=1`)')}
              />
            </div>
          </div>
        </div>

        {/* MOD 2: FPS BOOST 30+ / ESTÁVEL (PRESERVADO INTACTO) */}
        <div
          className={`rounded-2xl border p-5 flex flex-col justify-between gap-5 ${
            config.mod_fps_boost
              ? 'bg-gradient-to-br from-[#34D399]/15 to-[#11111B] border-[#34D399]/50 shadow-[0_0_28px_rgba(52,211,153,0.14)]'
              : 'nexus-panel'
          }`}
        >
          <div className="space-y-4">
            <div className="flex items-start justify-between gap-3">
              <div className="space-y-1">
                <div className="flex items-center gap-2">
                  <Zap className="w-5 h-5 text-[#34D399]" />
                  <h3 className="text-lg font-bold text-white">
                    {tr('Mod FPS Boost 30+ / Anti-Gargalo (720p)', 'FPS Boost 30+ / Anti-Bottleneck Mod (720p)')}
                  </h3>
                </div>
                <p className="text-xs text-[#D4D4D8]">
                  {tr(
                    'Preset focado em máxima folga de GPU/CPU: 720p, DLSS Performance, stream_budget automático por VRAM e redução de sombras RT/tesselação, mirando estabilidade acima de 30 FPS reais (ou 60 fluidos com FG 2×).',
                    'Maximum headroom preset: 720p, DLSS Performance, VRAM-safe stream_budget, and trimmed RT shadows/tessellation, targeting stable 30+ base FPS (or smooth 60 with FG 2×).',
                  )}
                </p>
              </div>
              <StatusBadge tone={config.mod_fps_boost ? 'success' : 'neutral'}>
                {config.mod_fps_boost ? tr('Ativo', 'Enabled') : tr('Desativado', 'Disabled')}
              </StatusBadge>
            </div>

            <div className="bg-[#09090F] border border-white/10 rounded-xl p-2">
              <ToggleSwitch
                checked={config.mod_fps_boost}
                disabled={busy}
                onChange={(v) => toggleFpsBoost(v)}
                label={tr(
                  'Ativar Mod FPS Boost 30+ (com restauração automática)',
                  'Enable FPS Boost 30+ Mod (with auto-restore)',
                )}
                description={tr(
                  'Salva um snapshot completo dos seus INIs antes de aplicar e restaura ao desativar.',
                  'Saves a complete INI snapshot before applying and restores it when turned off.',
                )}
              />
            </div>

            <div className="space-y-2 bg-[#09090F] border border-white/10 rounded-xl p-3">
              <ToggleSwitch
                checked={config.mod_fps_boost_fg}
                disabled={busy || config.mod_fps_boost_lock_30}
                onChange={(v) => toggleFpsBoost(config.mod_fps_boost, v, undefined)}
                label={tr('Combinar com DLSS Frame Generation 2×', 'Combine with DLSS Frame Generation 2×')}
                description={tr(
                  'Dobra os quadros exibidos quando o limite alvo não está travado em 30 FPS.',
                  'Doubles displayed smoothness when the FPS cap is not locked to 30 FPS.',
                )}
              />
              <ToggleSwitch
                checked={config.mod_fps_boost_lock_30}
                disabled={busy}
                onChange={(v) => toggleFpsBoost(config.mod_fps_boost, undefined, v)}
                label={tr('Travar em 30 FPS consistentes (prioriza frametime constante)', 'Lock to consistent 30 FPS (prioritizes even frame pacing)')}
                description={tr(
                  'Alternativa conservadora caso prefira 30 FPS travados sem Frame Generation.',
                  'Conservative alternative if you prefer locked 30 FPS without Frame Generation.',
                )}
              />
            </div>

            {/* Diagnóstico Real da Última Sessão */}
            <div className="rounded-xl bg-[#09090F] border border-white/10 p-3.5 text-xs space-y-1.5">
              <div className="font-semibold text-[#34D399] flex items-center gap-1.5">
                <Cpu className="w-3.5 h-3.5" />
                {tr('Telemetria medida nos seus logs (`play.log.err`):', 'Telemetry measured from your logs (`play.log.err`):')}
              </div>
              {tel?.last_fps ? (
                <div className="text-[#D4D4D8] space-y-1">
                  <div>
                    • {tr('Última sessão', 'Last session')}: <strong>{tel.aggregates.avg_fps?.toFixed(1) ?? tel.last_fps.toFixed(1)} FPS</strong> ({tel.last_fps.toFixed(1)} FPS / {tel.last_frametime_ms?.toFixed(1)} ms), GPU{' '}
                    <strong>{tel.aggregates.avg_gpu_busy_pct ?? '—'}%</strong>.
                  </div>
                  <div>
                    • {tr(
                      `Streaming: ${(tel.streamed_refusals_count ?? 0).toLocaleString('pt-BR')} recusas registradas.`,
                      `Streaming: ${(tel.streamed_refusals_count ?? 0).toLocaleString('en-US')} refusals recorded.`,
                    )}
                  </div>
                </div>
              ) : (
                <div className="text-[#A1A1AA] flex items-center gap-1.5">
                  <Info className="w-3.5 h-3.5 shrink-0" />
                  {tr(
                    'Os cortes de sombra/tesselação reduzem o peso em CPU e GPU e podem ser revertidos a qualquer momento.',
                    'Shadow and tessellation trims reduce CPU and GPU load and can be reverted anytime.',
                  )}
                </div>
              )}
            </div>
          </div>
        </div>
      </div>

      {/* Card Otimizações AMD Radeon (iceboerg00/larp-amd) */}
      <div className="nexus-panel rounded-2xl p-5 space-y-4 border border-rose-500/25">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="text-base font-bold text-white flex items-center gap-2">
              <Cpu className="w-4 h-4 text-rose-400" />
              {tr('Otimizações AMD Radeon (iceboerg00/larp-amd)', 'AMD Radeon Optimizations (iceboerg00/larp-amd)')}
            </h2>
            <p className="text-xs text-[#A1A1AA] mt-0.5">
              {tr(
                'Parâmetros nativos do fork larp-amd para RX 6000 / 7000 / 9000 (também compatível com XeSS/FSR).',
                'Native larp-amd flags for AMD Radeon RX 6000 / 7000 / 9000 GPUs.',
              )}
            </p>
          </div>
          <div className="flex items-center gap-2">
            <StatusBadge tone={activeEdition === 'amd' ? 'warning' : 'neutral'}>
              {activeEdition === 'amd'
                ? tr('Edição AMD Ativa', 'AMD Edition Active')
                : tr('Edição NVIDIA Ativa', 'NVIDIA Edition Active')}
            </StatusBadge>
            {activeEdition !== 'amd' && (
              <button
                type="button"
                disabled={busy || running_status.running}
                onClick={async () => {
                  try {
                    setBusy(true);
                    await api.switchLarpEdition('amd');
                    await onRefresh();
                    onToast('success', tr('Canal AMD (larp-amd) ativado!', 'AMD channel (larp-amd) enabled!'));
                  } catch (e) {
                    onToast('error', formatError(e));
                  } finally {
                    setBusy(false);
                  }
                }}
                className="px-3 py-1.5 rounded-xl text-xs font-semibold bg-rose-500/20 border border-rose-500/40 text-rose-200 hover:bg-rose-500/30 disabled:opacity-40"
              >
                {tr('Ativar Canal AMD', 'Switch to AMD')}
              </button>
            )}
          </div>
        </div>

        {activeEdition !== 'amd' ? (
          <div className="rounded-xl bg-[#09090F] border border-white/10 p-3.5 text-xs text-[#A1A1AA] flex flex-wrap items-center justify-between gap-2">
            <span>
              {tr(
                'Opções exclusivas AMD (`LARP_COMPILER_GUARD`, `LARP_PIPELINE_HOLD=drawn`, `XeSS 2× / FSR 2×`, `LARP_ANTILAG2`) permanecem desativadas e NÃO são injetadas enquanto a Edição NVIDIA estiver selecionada.',
                'AMD-exclusive options (`LARP_COMPILER_GUARD`, `LARP_PIPELINE_HOLD=drawn`, `XeSS 2× / FSR 2×`, `LARP_ANTILAG2`) stay inactive and are NOT injected while NVIDIA Edition is active.',
              )}
            </span>
          </div>
        ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          <div className="rounded-xl bg-[#09090F] border border-white/10 p-3.5 space-y-2.5">
            <ToggleSwitch
              checked={config.amd_compiler_guard}
              disabled={busy || running_status.running}
              onChange={async (v) => {
                try {
                  setBusy(true);
                  await api.saveLauncherConfig({ ...config, amd_compiler_guard: v });
                  await onRefresh();
                } catch (e) {
                  onToast('error', formatError(e));
                } finally {
                  setBusy(false);
                }
              }}
              label={tr('Compiler Guard SEH (`LARP_COMPILER_GUARD=1`)', 'SEH Compiler Guard (`LARP_COMPILER_GUARD=1`)')}
              description={tr(
                'Protege Create*PipelineState contra crashes do driver AMD ao compilar shaders.',
                'Wraps D3D12 Create*PipelineState calls so driver shader faults do not crash.',
              )}
            />
            <ToggleSwitch
              checked={config.amd_pipeline_hold_drawn}
              disabled={busy || running_status.running}
              onChange={async (v) => {
                try {
                  setBusy(true);
                  await api.saveLauncherConfig({ ...config, amd_pipeline_hold_drawn: v });
                  await onRefresh();
                } catch (e) {
                  onToast('error', formatError(e));
                } finally {
                  setBusy(false);
                }
              }}
              label={tr('Hold apenas pipelines desenhados (`LARP_PIPELINE_HOLD=drawn`)', 'Hold drawn pipelines (`LARP_PIPELINE_HOLD=drawn`)')}
              description={tr(
                'Libera o menu principal muito mais rápido e compila o restante em segundo plano.',
                'Lets the main menu start faster while remaining pipelines compile in background.',
              )}
            />
          </div>

          <div className="rounded-xl bg-[#09090F] border border-white/10 p-3.5 space-y-3">
            <div className="space-y-1.5">
              <div className="text-xs font-semibold text-white">
                {tr('Frame Generation na edição AMD', 'Frame Generation on AMD edition')}
              </div>
              <SegmentedControl
                value={config.amd_fg_backend}
                options={[
                  { value: 'xess', label: 'XeSS 2×' },
                  { value: 'fsr', label: 'FSR 2×' },
                  { value: 'off', label: 'Off' },
                ]}
                onChange={async (v) => {
                  try {
                    setBusy(true);
                    await api.saveLauncherConfig({ ...config, amd_fg_backend: v });
                    await onRefresh();
                  } catch (e) {
                    onToast('error', formatError(e));
                  } finally {
                    setBusy(false);
                  }
                }}
              />
            </div>

            <ToggleSwitch
              checked={config.amd_antilag2}
              disabled={busy || running_status.running || config.amd_fg_backend !== 'off'}
              onChange={async (v) => {
                try {
                  setBusy(true);
                  await api.saveLauncherConfig({ ...config, amd_antilag2: v });
                  await onRefresh();
                } catch (e) {
                  onToast('error', formatError(e));
                } finally {
                  setBusy(false);
                }
              }}
              label={tr('AMD Anti-Lag 2 (`LARP_ANTILAG2=1`)', 'AMD Anti-Lag 2 (`LARP_ANTILAG2=1`)')}
              description={tr(
                'Ativo apenas quando Frame Generation está em Off (padrão do larp-amd).',
                'Only active when Frame Generation is set to Off (per larp-amd spec).',
              )}
            />
          </div>
        </div>
        )}
      </div>
    </div>
  );
}
