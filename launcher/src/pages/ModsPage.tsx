import { useState } from 'react';
import {
  AlertTriangle,
  Archive,
  CheckCircle2,
  Cpu,
  Download,
  HardDrive,
  Info,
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
import type { AppSnapshot, DiagnosticsReport } from '../types/api';

interface ModsPageProps {
  snapshot: AppSnapshot;
  diagnostics: DiagnosticsReport | null;
  onRefresh: () => Promise<void>;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
}

export function ModsPage({ snapshot, diagnostics, onRefresh, onToast }: ModsPageProps) {
  const { tr } = useI18n();
  const { config, hardware, running_status } = snapshot;
  const [busy, setBusy] = useState(false);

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
                'Combina as otimizações de engenharia mais fortes disponíveis no LARP (`v1.2.4` / `v1.3.0+` NVIDIA e AMD): núcleos rápidos (`LARP_CORES=fast`), áudio travado sem reverb/cortes (`LARP_AUDIO_LOCK=1` + `LARP_DSP_REVERB=0`), salto de command-lists vazias (`LARP_OPT_SKIP_UNTOUCHED_LISTS=1`), cache DirectStorage em RAM (`LARP_DSTORAGE_CACHE_GB` em 16+ GB RAM) e liberação assíncrona (`LARP_OPT_RELEASE_HELD=1`).',
                'Combines verified high-throughput LARP flags (`v1.2.4` / `v1.3.0+` NVIDIA & AMD): fast core affinity (`LARP_CORES=fast`), stutter-free audio (`LARP_AUDIO_LOCK=1` + `LARP_DSP_REVERB=0`), untouched list skipping (`LARP_OPT_SKIP_UNTOUCHED_LISTS=1`), DirectStorage RAM store (`LARP_DSTORAGE_CACHE_GB` on 16+ GB RAM), and background release (`LARP_OPT_RELEASE_HELD=1`).',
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
            <p className="text-xs text-[#D4D4D8]">
              {tr(
                'Preset exclusivo com snapshot reversível preservando sua resolução: escolha entre **Qualidade + Fluidez**, **Alto FPS Real** ou **Ultra 40+ FPS** (zero-flicker: mantém iluminação/GI/sombras base intactos e alivia apenas RT extra, sombras pesadas, água e volumetria + ativa o Nexus Turbo Booster e Frame Generation 2×–4×).',
                'Exclusive preset with reversible snapshot keeping your chosen resolution: pick **Quality + Smooth**, **Max Real FPS**, or **Ultra 40+ FPS** (zero-flicker: leaves core lighting/GI/shadows untouched and trims extra RT, heavy shadows, water, and volumetrics + activates Nexus Turbo Booster and Frame Gen).',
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
          </div>

          <div className="lg:col-span-6 rounded-xl bg-[#09090F] border border-white/10 p-4 text-xs space-y-2">
            <div className="font-semibold text-[#38BDF8] flex items-center gap-1.5">
              <Info className="w-4 h-4 shrink-0" />
              {tr('Lendo o overlay FPS / FG e diferença 720p vs 1080p', 'Understanding FPS / FG overlay & 720p vs 1080p clarity')}
            </div>
            <p className="text-[#D4D4D8] leading-relaxed">
              {tr(
                'No overlay (`18 FPS  FG 37`), o primeiro número (`18`) é o FPS base real do motor e **`FG 37`** é o FPS final exibido com Frame Generation. Para buscar **35–45+ FPS reais (e 60–100+ com FG)**, selecione **`Ultra 40+ FPS`** — ele combina o alívio completo de RT/sombras/água/async_compute com o **Nexus Turbo Booster** no LARP.',
                'In the overlay (`18 FPS  FG 37`), the first number (`18`) is real base engine FPS and **`FG 37`** is final displayed FPS. To reach **35–45+ real FPS (and 60–100+ with FG)**, choose **`Ultra 40+ FPS`** — it pairs full RT/shadow/water/async_compute relief with the **Nexus Turbo Booster** in LARP.',
              )}
            </p>
            <p className="text-[#A1A1AA] leading-relaxed">
              {tr(
                'Em `720p` no LARP a janela estica para o monitor: com `DLSS Quality` o render interno cai para `480p` e perde nitidez (agora em `720p` o mod aplica **`Ultra Quality` + nitidez `0.4`** automaticamente), enquanto em `1080p + DLSS Quality` ele renderiza a `720p` reais e reconstrói para `1080p` muito mais nítido. `FPS 30+` e `Qual.+FPS` são presets exclusivos; o **Mod Turbo Shaders** funciona com ambos.',
                'At `720p`, LARP stretches borderless to your screen: `DLSS Quality` drops internal render to `480p` (so this mod now uses **`Ultra Quality` + `0.4` sharpening** at `720p`), while `1080p + DLSS Quality` renders internal `720p` upscaled cleanly to `1080p`. `FPS 30+` and `Qual.+FPS` are mutually exclusive; **Turbo Shaders** works with either.',
              )}
            </p>
          </div>
        </div>
      </div>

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
                  {config.mod_shader_isolate_cache_by_version ? 'Isolado (c/ pré-seed)' : 'Pool Compartilhado (ON)'}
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
      </div>
    </div>
  );
}
