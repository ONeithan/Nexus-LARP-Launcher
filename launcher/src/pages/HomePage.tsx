import { runtimeName } from '../lib/runtimeName';
import { useEffect, useState } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import {
  AlertCircle,
  AlertTriangle,
  CheckCircle2,
  Cpu,
  Download,
  FolderCog,
  Gamepad2,
  HardDrive,
  Image as ImageIcon,
  Layers,
  Play,
  Radio,
  RefreshCw,
  Save,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
  Square,
  Terminal,
  X,
  Zap,
} from 'lucide-react';
import heroAssetUrl from '../assets/game/gta-vi-hero.jpg';
import { Modal } from '../components/Modal';
import { ChoiceButtons } from '../components/ui/ChoiceButtons';
import { SegmentedControl } from '../components/ui/SegmentedControl';
import { StatusBadge } from '../components/ui/StatusBadge';
import { ToggleSwitch } from '../components/ui/ToggleSwitch';
import { useI18n } from '../i18n';
import { translateValue } from '../lib/labels';
import { api, formatError } from '../lib/tauri';
import type {
  AllIniSettings,
  AppSnapshot,
  BackgroundVramReport,
  ControllersStatusReport,
  DiagnosticsReport,
  DiscordRpcStatus,
  DryRunResult,
  LaunchPreview,
  LauncherReleaseCheck,
  NavRoute,
  NvidiaShaderHeapStatus,
  SaveScanResult,
  UpdateMonitorState,
} from '../types/api';

interface HomePageProps {
  snapshot: AppSnapshot;
  ini: AllIniSettings | null;
  nvHeap: NvidiaShaderHeapStatus | null;
  controllers: ControllersStatusReport | null;
  saves: SaveScanResult | null;
  diagnostics: DiagnosticsReport | null;
  discordStatus: DiscordRpcStatus | null;
  launcherUpdate: LauncherReleaseCheck | null;
  updateState: UpdateMonitorState;
  onCheckUpdates: () => Promise<void>;
  onApplyLauncherUpdate: () => Promise<void>;
  onEditionChanged: () => Promise<void>;
  onRefresh: () => Promise<void>;
  onNavigate: (r: NavRoute) => void;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
  onOpenMigration: () => void;
}

export function HomePage({
  snapshot,
  nvHeap,
  controllers,
  saves,
  diagnostics,
  discordStatus,
  launcherUpdate,
  updateState,
  onCheckUpdates,
  onApplyLauncherUpdate,
  onEditionChanged,
  onRefresh,
  onNavigate,
  onToast,
  onOpenMigration,
}: HomePageProps) {
  const { lang, tr } = useI18n();
  const {
    config,
    hardware,
    larp_validation,
    game_validation,
    running_status,
    profiles,
    effective_settings: eff,
  } = snapshot;
  const vodkaSelected = config.active_project_id === 'nexus-vodka';
  const runtimeReady = vodkaSelected ? Boolean(config.active_project_version) : larp_validation.valid;

  const activeProfile =
    profiles.find((p) => p.id === config.active_profile_id) ?? profiles[0] ?? null;

  const [busy, setBusy] = useState(false);
  const [dryRun, setDryRun] = useState<DryRunResult | null>(null);
  const [previewOpen, setPreviewOpen] = useState(false);
  const [launchPreview, setLaunchPreview] = useState<LaunchPreview | null>(null);
  const [noControllerModalOpen, setNoControllerModalOpen] = useState(false);
  const [checkingController, setCheckingController] = useState(false);
  const [controllerRecheckMsg, setControllerRecheckMsg] = useState<string | null>(null);
  const [discordModalOpen, setDiscordModalOpen] = useState(false);
  const [discordAppIdDraft, setDiscordAppIdDraft] = useState(snapshot.config.discord_app_id || '');
  const [bgVram, setBgVram] = useState<BackgroundVramReport | null>(null);
  const [pagerFixJustApplied, setPagerFixJustApplied] = useState(false);
  const [resNoticeDismissed, setResNoticeDismissed] = useState(false);

  const heroSrc = config.custom_cover_path
    ? convertFileSrc(config.custom_cover_path)
    : heroAssetUrl;

  const primarySave =
    saves?.containers.find((c) => c.valid && c.is_manual_slot) ??
    saves?.containers.find((c) => c.valid) ??
    null;

  useEffect(() => {
    if (previewOpen) {
      api.getLaunchPreview(true).then(setLaunchPreview).catch(() => {});
    }
  }, [previewOpen, snapshot]);

  useEffect(() => {
    api.inspectBackgroundVram().then(setBgVram).catch(() => {});
  }, []);

  async function applyQuickField(patch: {
    picture?: Record<string, string>;
    options?: Record<string, string>;
    menu?: Record<string, string>;
  }) {
    if (running_status.running) {
      onToast('error', tr('Feche o jogo antes de gravar alterações nos INIs.', 'Close the game before writing INI changes.'));
      return;
    }
    try {
      setBusy(true);
      await api.saveGraphicsSettings({
        settings_picture: patch.picture ?? {},
        settings_untested: {},
        settings_layer: {},
        options_ini: patch.options ?? {},
        menu_style_ini: patch.menu ?? {},
      });
      await onRefresh();
      onToast('success', tr('Ajuste salvo com sucesso.', 'Setting saved successfully.'));
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function executeLaunchNow() {
    try {
      setBusy(true);
      setNoControllerModalOpen(false);
      await api.launchGame();
      await onRefresh();
      onToast('info', tr('Jogo iniciado via bin\\larp.exe --execute.', 'Game launched via bin\\larp.exe --execute.'));
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function handlePlayClick() {
    if (running_status.running) return;
    if (config.warn_no_controller) {
      const freshCtrl = await api.getControllersStatus().catch(() => controllers);
      if (freshCtrl && !freshCtrl.any_connected) {
        setNoControllerModalOpen(true);
        return;
      }
    }
    await executeLaunchNow();
  }

  async function handleForceXboxAndLaunch() {
    try {
      setBusy(true);
      await api.saveControlsSettings({}, { prompts: 'xbox' });
      await onRefresh();
      await executeLaunchNow();
    } catch (e) {
      onToast('error', formatError(e));
      setBusy(false);
    }
  }

  async function handleDryRun() {
    try {
      setBusy(true);
      const res = await api.dryRunLarp();
      setDryRun(res);
      onToast(
        res.success ? 'success' : 'error',
        res.success
          ? tr('Dry-run concluído sem iniciar a janela do jogo (código 0).', 'Dry-run finished cleanly without launching the game window (exit 0).')
          : tr(`Dry-run retornou código ${res.exit_code ?? '—'}.`, `Dry-run returned exit code ${res.exit_code ?? '—'}.`),
      );
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function pickCoverImage() {
    const picked = await api.pickFile(tr('Selecionar imagem de capa local', 'Select local cover image'), [
      { name: tr('Imagens', 'Images'), extensions: ['png', 'jpg', 'jpeg', 'webp'] },
    ]);
    if (!picked) return;
    try {
      await api.saveLauncherConfig({ ...config, custom_cover_path: picked });
      await onRefresh();
      onToast('success', tr('Capa atualizada.', 'Cover image updated.'));
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  async function dismissMigrationBanner() {
    try {
      await api.saveLauncherConfig({ ...config, migration_banner_dismissed: true });
      await onRefresh();
    } catch {
      // ignora
    }
  }

  const showMigrationBanner =
    (!config.persistent_data_dir || !config.persistent_cache_dir) &&
    !config.migration_banner_dismissed;

  return (
    <div className="space-y-3.5 w-full">
      {/* Linha 1: Poster 4:3 exato sem cortes à esquerda + Painel JOGAR & Mods à direita */}
      <section className="flex flex-col lg:flex-row gap-4 items-stretch">
        {/* Arte 4:3 completa sem corte, texto ou gradiente por cima */}
        <div className="w-full lg:w-[356px] xl:w-[384px] shrink-0 aspect-[4/3] rounded-2xl overflow-hidden border border-white/10 shadow-2xl bg-[#09090F] flex items-center justify-center">
          <img
            src={heroSrc}
            alt="Grand Theft Auto VI"
            className="w-full h-full object-contain select-none"
          />
        </div>

        {/* Painel de Ação ao lado da imagem */}
        <div className="flex-1 min-w-0 nexus-panel rounded-2xl p-4 flex flex-col justify-between gap-2.5">
          <div className="space-y-1.5">
            {(() => {
              const activeEdition: 'nvidia' | 'amd' =
                config.larp_edition === 'amd' || config.larp_edition === 'amd-fork'
                  ? 'amd'
                  : config.larp_edition === 'nvidia'
                  ? 'nvidia'
                  : hardware.gpu.vendor === 'AMD'
                  ? 'amd'
                  : 'nvidia';
              const rawVer = vodkaSelected ? config.active_project_version : larp_validation.build_info?.version ?? '';
              const displayVer =
                !rawVer.trim() || /^(desconhecida|unknown)$/i.test(rawVer.trim())
                  ? tr('desconhecida', 'unknown')
                  : rawVer;
              return (
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex flex-wrap items-center gap-1.5">
                    <StatusBadge tone="purple">
                      {runtimeName(config.active_project_id)} {displayVer}
                    </StatusBadge>
                    <StatusBadge tone="info">ID {game_validation.title_id}</StatusBadge>
                    <StatusBadge tone={eff.profile_in_sync ? 'success' : 'warning'}>
                      {eff.profile_in_sync
                        ? activeProfile?.name ?? tr('Sincronizado', 'Synced')
                        : tr('Personalizado', 'Custom')}
                    </StatusBadge>
                    {activeEdition === 'amd' && (
                      <StatusBadge tone="warning">
                        AMD · {config.amd_compiler_guard ? 'Compiler Guard' : 'FSR'}
                      </StatusBadge>
                    )}
                    {config.nexus_booster_enabled && (
                      <StatusBadge tone="success">
                        Booster ON
                      </StatusBadge>
                    )}
                  </div>

                  <div className="flex flex-wrap items-center gap-1.5">
                    <div
                      className="inline-flex items-center rounded-lg bg-[#09090F] border border-white/10 p-0.5 text-[11px] font-semibold"
                      title={tr(
                        'Alterna entre builds NVIDIA e AMD Radeon para LARP (incluindo v1.3.0+), pré-carregando flags e settings.ini.',
                        'Switch between NVIDIA and AMD Radeon LARP editions (v1.3.0+ ready), preloading flags and settings.ini.',
                      )}
                    >
                      {(['nvidia', 'amd'] as const).map((ed) => {
                        const selected = activeEdition === ed;
                        return (
                          <button
                            key={ed}
                            type="button"
                            disabled={busy || running_status.running}
                            onClick={async () => {
                              if (selected) return;
                              try {
                                setBusy(true);
                                await api.switchLarpEdition(ed);
                                await onEditionChanged();
                                onToast(
                                  'success',
                                  ed === 'amd'
                                    ? tr(
                                        'Edição AMD ativada com FSR, Compiler Guard e Pipeline Hold pré-carregados.',
                                        'AMD edition enabled with FSR, Compiler Guard and Pipeline Hold preloaded.',
                                      )
                                    : tr(
                                        'Edição NVIDIA ativada com DLSS pré-carregado.',
                                        'NVIDIA edition enabled with DLSS preloaded.',
                                      ),
                                );
                              } catch (e) {
                                onToast('error', formatError(e));
                              } finally {
                                setBusy(false);
                              }
                            }}
                            className={`px-2 py-0.5 rounded-md transition-colors cursor-pointer disabled:opacity-40 ${
                              selected
                                ? ed === 'amd'
                                  ? 'bg-rose-500/25 text-rose-200 border border-rose-500/40'
                                  : 'bg-emerald-500/20 text-emerald-200 border border-emerald-500/40'
                                : 'text-[#A1A1AA] hover:text-white'
                            }`}
                          >
                            {ed.toUpperCase()}
                          </button>
                        );
                      })}
                    </div>
                    <StatusBadge
                      tone={
                        config.execution_mode === 'nexus_research'
                          ? 'warning'
                          : config.execution_mode === 'original'
                          ? 'neutral'
                          : 'purple'
                      }
                    >
                      {config.execution_mode === 'nexus_research'
                        ? 'Research'
                        : config.execution_mode === 'original'
                        ? 'Original'
                        : 'Nexus Optimized'}
                    </StatusBadge>
                  </div>
                </div>
              );
            })()}

            <div className="flex items-center justify-between gap-2">
              <h1 className="text-2xl font-extrabold tracking-tight text-white">
                Grand Theft Auto VI
              </h1>
              {!eff.profile_in_sync && activeProfile && !running_status.running && (
                <button
                  type="button"
                  disabled={busy}
                  onClick={async () => {
                    try {
                      setBusy(true);
                      await api.activateProfile(activeProfile.id);
                      await onRefresh();
                      onToast(
                        'success',
                        tr(
                          `Perfil "${activeProfile.name}" sincronizado.`,
                          `Profile "${activeProfile.name}" synced.`,
                        ),
                      );
                    } catch (e) {
                      onToast('error', formatError(e));
                    } finally {
                      setBusy(false);
                    }
                  }}
                  className="text-[11px] font-semibold px-2.5 py-1 rounded-lg bg-[#8B5CF6]/20 border border-[#8B5CF6]/45 text-[#A78BFA] hover:bg-[#8B5CF6]/35 shrink-0"
                >
                  {tr('Sincronizar INI', 'Sync INI')}
                </button>
              )}
            </div>

            <div className="text-xs text-[#A1A1AA] truncate">
              {translateValue('console', eff.console.value, lang)} ·{' '}
              {translateValue('resolution', eff.resolution.value, lang)} ·{' '}
              {translateValue('frame_rate', eff.frame_rate.value, lang)} ·{' '}
              {translateValue('upscaler', eff.upscaler.value, lang)} (
              {translateValue('upscaler_mode', eff.upscaler_mode.value, lang)})
            </div>
          </div>

          {/* Botões de Lançamento */}
          <div className="flex items-center gap-2">
            {running_status.running ? (
              <button
                type="button"
                onClick={async () => {
                  try {
                    await api.terminateRunningGame();
                    await onRefresh();
                    onToast('info', tr('Sessão encerrada.', 'Session stopped.'));
                  } catch (e) {
                    onToast('error', formatError(e));
                  }
                }}
                className="flex-1 py-3 rounded-xl text-sm font-bold bg-rose-600 hover:bg-rose-500 text-white shadow-lg flex items-center justify-center gap-2"
              >
                <Square className="w-4 h-4 fill-current" />
                {tr('Encerrar sessão', 'Stop Session')}
              </button>
            ) : (
              <button
                type="button"
                disabled={busy || !runtimeReady || !game_validation.valid}
                onClick={handlePlayClick}
                className="nexus-play-glow flex-1 py-3 rounded-xl text-base font-extrabold tracking-wide text-white flex items-center justify-center gap-2 disabled:opacity-40 cursor-pointer"
              >
                <Play className="w-5 h-5 fill-current" />
                {tr('JOGAR', 'PLAY')}
              </button>
            )}

            <button
              type="button"
              onClick={() => setPreviewOpen((v) => !v)}
              title={tr('Prévia técnica de linha de comando e env vars', 'Command line & env vars preview')}
              className="p-3 rounded-xl bg-[#09090F] border border-white/15 hover:border-[#8B5CF6] text-[#D4D4D8]"
            >
              <Terminal className="w-4 h-4 text-[#A78BFA]" />
            </button>
            <button
              type="button"
              disabled={busy || running_status.running}
              onClick={handleDryRun}
              title={tr('Testar inicialização (Dry-run)', 'Test startup (Dry-run)')}
              className="p-3 rounded-xl bg-[#09090F] border border-white/15 hover:border-white/30 text-[#34D399] disabled:opacity-40"
            >
              <ShieldCheck className="w-4 h-4" />
            </button>
            <button
              type="button"
              onClick={pickCoverImage}
              title={tr('Trocar imagem de capa', 'Change cover image')}
              className="p-3 rounded-xl bg-[#09090F] border border-white/15 hover:border-white/30 text-[#A1A1AA] hover:text-white"
            >
              <ImageIcon className="w-4 h-4" />
            </button>
          </div>

          {(!runtimeReady || !game_validation.valid) && (
            <div className="rounded-xl border border-[#FBBF24]/40 bg-[#FBBF24]/10 px-3 py-2 flex flex-wrap items-center justify-between gap-2 text-xs">
              <div className="flex items-start gap-2 text-[#FDE68A] min-w-0 flex-1">
                <AlertTriangle className="w-4 h-4 text-[#FBBF24] shrink-0 mt-0.5" />
                <span>
                  {!larp_validation.valid && !game_validation.valid
                    ? tr(
                        'Configure a instalação do LARP (Atualizações) e a pasta do jogo GTA VI (Configurações) para liberar o botão JOGAR.',
                        'Configure both the LARP installation (Updates) and GTA VI game folder (Settings) to enable PLAY.',
                      )
                    : !larp_validation.valid
                    ? tr(
                        'LARP não encontrado ou incompleto na pasta configurada. Baixe ou selecione a pasta em Atualizações.',
                        'LARP installation is missing or incomplete. Download or select it in Updates.',
                      )
                    : tr(
                        'Pasta do jogo GTA VI não configurada ou inválida. Selecione a pasta em Configurações.',
                        'GTA VI game folder is missing or invalid. Select the folder in Settings.',
                      )}
                </span>
              </div>
              <button
                type="button"
                onClick={() => onNavigate(!larp_validation.valid ? 'updates' : 'settings')}
                className="px-2.5 py-1 rounded-lg text-[11px] font-semibold bg-[#FBBF24]/20 hover:bg-[#FBBF24]/30 border border-[#FBBF24]/40 text-[#FEF3C7] shrink-0"
              >
                {!larp_validation.valid
                  ? tr('Ir para Atualizações', 'Open Updates')
                  : tr('Selecionar Pasta do Jogo', 'Select Game Folder')}
              </button>
            </div>
          )}

          {(() => {
            const hasPagerCritical =
              Boolean(diagnostics?.findings.some((f) => f.id === 'pager-saturation-critical')) &&
              (!diagnostics?.play_log_signature ||
                config.dismissed_pager_log_signature !== diagnostics.play_log_signature);

            if (pagerFixJustApplied) {
              return (
                <div className="rounded-xl bg-emerald-500/15 border border-emerald-400/45 px-3 py-2 flex items-center justify-between gap-2 text-xs text-emerald-100">
                  <span className="flex items-center gap-2">
                    <CheckCircle2 className="w-4 h-4 text-emerald-300 shrink-0" />
                    {tr(
                      'Nexus Adaptive Streaming aplicado (3000–3200 MB em 8 GB)! O resultado será validado na próxima sessão do jogo.',
                      'Nexus Adaptive Streaming applied (3000–3200 MB on 8 GB)! Results will be verified on your next game session.',
                    )}
                  </span>
                  <button
                    type="button"
                    onClick={() => setPagerFixJustApplied(false)}
                    className="p-1 rounded-md hover:bg-white/10 text-emerald-200"
                    title={tr('Fechar', 'Close')}
                  >
                    <X className="w-3.5 h-3.5" />
                  </button>
                </div>
              );
            }

            if (!hasPagerCritical) return null;

            return (
              <div className="rounded-xl bg-rose-500/15 border border-rose-400/45 px-3 py-2 flex flex-wrap items-center justify-between gap-2 text-xs text-rose-100">
                <div className="min-w-0 flex-1 space-y-0.5">
                  <div className="font-bold text-white">
                    {tr(
                      'Alerta do Último Log: Saturação do Pager (Texturas recusadas)',
                      'Last Session Alert: Pager Saturation (Refused Textures)',
                    )}
                  </div>
                  <div className="text-[11px] text-rose-200">
                    {tr(
                      `${diagnostics?.telemetry.streamed_metrics.refusals_count?.toLocaleString('pt-BR')} recusas do pager em ${diagnostics?.telemetry.streamed_metrics.active_budget_mb?.toFixed(0) ?? '2376'} MB (causa texturas faltando pós-prólogo). Não altera sua resolução.`,
                      `${diagnostics?.telemetry.streamed_metrics.refusals_count?.toLocaleString('en-US')} pager refusals at ${diagnostics?.telemetry.streamed_metrics.active_budget_mb?.toFixed(0) ?? '2376'} MB (causes missing textures post-prologue). Leaves resolution untouched.`,
                    )}
                  </div>
                </div>
                <div className="flex items-center gap-1.5 shrink-0">
                  <button
                    type="button"
                    disabled={busy || running_status.running}
                    onClick={async () => {
                      try {
                        setBusy(true);
                        await api.applyRecommendedStreamingFix(
                          false,
                          diagnostics?.play_log_signature ?? null,
                        );
                        setPagerFixJustApplied(true);
                        await onRefresh();
                        onToast(
                          'success',
                          tr(
                            'Nexus Adaptive Streaming (3000–3200 MB) aplicado sem alterar sua resolução!',
                            'Nexus Adaptive Streaming (3000–3200 MB) applied without changing resolution!',
                          ),
                        );
                      } catch (e) {
                        onToast('error', formatError(e));
                      } finally {
                        setBusy(false);
                      }
                    }}
                    className="px-3 py-1.5 rounded-lg text-[11px] font-bold bg-rose-500/25 hover:bg-rose-500/40 border border-rose-400/50 text-white shrink-0 disabled:opacity-40"
                  >
                    {tr('Corrigir Texturas (1 Clique)', 'Fix Textures (1 Click)')}
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      if (diagnostics?.play_log_signature) {
                        api.dismissPagerBanner(diagnostics.play_log_signature).then(() => onRefresh()).catch(() => {});
                      }
                    }}
                    className="p-1.5 rounded-lg hover:bg-white/10 text-rose-200"
                    title={tr('Dispensar alerta para este log', 'Dismiss alert for this log')}
                  >
                    <X className="w-3.5 h-3.5" />
                  </button>
                </div>
              </div>
            );
          })()}

          {diagnostics?.telemetry.supersampling_mismatch && !resNoticeDismissed && (
            <div className="rounded-xl bg-sky-500/10 border border-sky-400/35 px-3 py-1.5 flex flex-wrap items-center justify-between gap-2 text-xs text-sky-100">
              <span className="min-w-0 flex-1">
                {tr(
                  `Swap chain ${diagnostics.telemetry.configured_resolution} num monitor ${diagnostics.telemetry.monitor_resolution_from_log} (+77,78% pixels). Se estiver usando monitor secundário/espelhamento ou DSR intencional, pode manter.`,
                  `Swap chain ${diagnostics.telemetry.configured_resolution} on a ${diagnostics.telemetry.monitor_resolution_from_log} display (+77.78% pixels). Safe to ignore when using a larger secondary display, mirroring, or intentional DSR.`,
                )}
              </span>
              <div className="flex items-center gap-1.5 shrink-0">
                <button
                  type="button"
                  onClick={() => onNavigate('settings')}
                  className="px-2.5 py-1 rounded-lg text-[11px] font-semibold bg-sky-500/20 hover:bg-sky-500/30 border border-sky-400/40 text-sky-100"
                >
                  {tr('Monitores', 'Monitors')}
                </button>
                <button
                  type="button"
                  onClick={() => setResNoticeDismissed(true)}
                  className="p-1 rounded-md hover:bg-white/10 text-sky-200"
                  title={tr('Fechar', 'Close')}
                >
                  <X className="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
          )}

          {hardware.gpu.vram_mb > 0 &&
            hardware.gpu.vram_mb <= 8500 &&
            (bgVram?.non_game_vram_mb ?? 0) > 4096 && (
              <div className="rounded-xl bg-amber-500/10 border border-amber-400/35 px-3 py-1.5 flex items-center justify-between gap-2 text-xs text-amber-200">
                <span>
                  {tr(
                    `VRAM alta em 2º plano (> 4 GB): ${((bgVram?.non_game_vram_mb ?? 0) / 1024).toFixed(1)} GB em uso fora do jogo (${bgVram?.heavy_apps.length ?? 0} apps gráficos detectados).`,
                    `High non-game VRAM (> 4 GB): ${((bgVram?.non_game_vram_mb ?? 0) / 1024).toFixed(1)} GB in use outside the game.`,
                  )}
                </span>
                <button
                  type="button"
                  onClick={() => onNavigate('mods')}
                  className="px-2.5 py-1 rounded-lg text-[11px] font-semibold bg-amber-500/20 hover:bg-amber-500/30 border border-amber-400/40 text-amber-100 shrink-0"
                >
                  {tr('Liberar VRAM', 'Free VRAM')}
                </button>
              </div>
            )}

          {/* Switches Rápidos de Mods Nexus: Shaders (independente) + Seletor de Perfil FPS (Off | FPS 30+ | Qual.+FPS) */}
          <div className="flex flex-wrap items-center gap-2 pt-0.5">
            <div className="rounded-xl bg-[#09090F] border border-white/10 px-2.5 py-1 flex items-center justify-between gap-1.5 shrink-0">
              <div className="text-[11px] font-semibold text-[#F4F4F5] flex items-center gap-1">
                <Sparkles className="w-3 h-3 text-[#A78BFA] shrink-0" />
                <span>{tr('Shaders', 'Shaders')}</span>
              </div>
              <div className="shrink-0 scale-90 origin-right">
                <ToggleSwitch
                  checked={config.mod_shader_turbo_cache}
                  disabled={busy}
                  onChange={async (v) => {
                    try {
                      setBusy(true);
                      await api.setShaderTurboMod(v);
                      await onRefresh();
                      onToast(
                        'success',
                        v
                          ? tr('Mod Turbo Shaders ativado.', 'Turbo Shaders Mod enabled.')
                          : tr('Mod Turbo Shaders desativado.', 'Turbo Shaders Mod disabled.'),
                      );
                    } catch (e) {
                      onToast('error', formatError(e));
                    } finally {
                      setBusy(false);
                    }
                  }}
                />
              </div>
            </div>

            <div className="rounded-xl bg-[#09090F] border border-white/10 px-2.5 py-1 flex items-center gap-1.5 shrink-0">
              <Radio
                className={`w-3 h-3 shrink-0 ${
                  config.discord_rpc_enabled && discordStatus?.connected
                    ? 'text-[#34D399]'
                    : config.discord_rpc_enabled
                    ? 'text-[#818CF8]'
                    : 'text-[#71717A]'
                }`}
              />
              <span className="text-[11px] font-semibold text-[#F4F4F5]">Discord</span>
              <div className="shrink-0 scale-90 origin-right">
                <ToggleSwitch
                  checked={config.discord_rpc_enabled}
                  disabled={busy}
                  onChange={async (v) => {
                    try {
                      setBusy(true);
                      await api.setDiscordRpcEnabled(v);
                      await onRefresh();
                      onToast(
                        'success',
                        v
                          ? tr(
                              'Discord Rich Presence ativado (exibindo GTA VI automaticamente).',
                              'Discord Rich Presence enabled (auto GTA VI status active).',
                            )
                          : tr('Discord Rich Presence desativado.', 'Discord Rich Presence disabled.'),
                      );
                    } catch (e) {
                      onToast('error', formatError(e));
                    } finally {
                      setBusy(false);
                    }
                  }}
                />
              </div>
              <button
                type="button"
                onClick={() => {
                  setDiscordAppIdDraft(config.discord_app_id || '');
                  setDiscordModalOpen(true);
                }}
                title={tr('Configurar ID do Discord Rich Presence', 'Configure Discord Rich Presence App ID')}
                className="p-0.5 rounded text-[#A1A1AA] hover:text-white"
              >
                <SlidersHorizontal className="w-3 h-3" />
              </button>
            </div>

            <div className="rounded-xl bg-[#09090F] border border-white/10 px-2.5 py-1 flex items-center gap-1.5 shrink-0">
              <Zap className={`w-3 h-3 shrink-0 ${config.nexus_booster_enabled ? 'text-[#FBBF24]' : 'text-[#71717A]'}`} />
              <span className="text-[11px] font-semibold text-[#F4F4F5]">Booster</span>
              <div className="shrink-0 scale-90 origin-right">
                <ToggleSwitch
                  checked={config.nexus_booster_enabled}
                  disabled={busy || running_status.running}
                  onChange={async (v) => {
                    try {
                      setBusy(true);
                      await api.setNexusBooster(v, config.doomsday_audio_fix);
                      await onRefresh();
                      onToast(
                        'success',
                        v
                          ? tr('Nexus Turbo Booster ativado para LARP (NVIDIA/AMD)!', 'Nexus Turbo Booster enabled for LARP!')
                          : tr('Nexus Turbo Booster desativado.', 'Nexus Turbo Booster disabled.'),
                      );
                    } catch (e) {
                      onToast('error', formatError(e));
                    } finally {
                      setBusy(false);
                    }
                  }}
                />
              </div>
            </div>

            <div
              className="flex-1 min-w-[275px] rounded-xl bg-[#09090F] border border-white/10 p-1 flex items-center gap-1"
              title={tr(
                'FPS 30+, Qual.+FPS e 40+ FPS são presets exclusivos entre si. "40+ FPS" combina alívio seguro de GPU/RT (sem flicker e sem bugar o Pause) com o Nexus Turbo Booster.',
                'FPS 30+, Qual.+FPS and 40+ FPS are mutually exclusive presets. "40+ FPS" combines flicker-free, pause-safe GPU/RT relief with Nexus Turbo Booster.',
              )}
            >
              {(
                [
                  { id: 'off', label: tr('FPS Mod: Off', 'FPS Mod: Off'), activeClass: 'bg-white/10 text-white' },
                  { id: 'fps30', label: 'FPS 30+', activeClass: 'bg-[#34D399]/20 text-[#34D399] border border-[#34D399]/40' },
                  { id: 'quality', label: 'Qual.+FPS', activeClass: 'bg-[#38BDF8]/20 text-[#38BDF8] border border-[#38BDF8]/40' },
                  { id: 'ultra40', label: '40+ FPS', activeClass: 'bg-amber-500/20 text-amber-300 border border-amber-400/45' },
                ] as const
              ).map((mode) => {
                const currentMode = config.mod_quality_fps_boost
                  ? config.mod_quality_fps_tier === 'ultra_40fps'
                    ? 'ultra40'
                    : 'quality'
                  : config.mod_fps_boost
                  ? 'fps30'
                  : 'off';
                const active = currentMode === mode.id;
                return (
                  <button
                    key={mode.id}
                    type="button"
                    disabled={busy}
                    onClick={async () => {
                      if (active) return;
                      try {
                        setBusy(true);
                        if (mode.id === 'off') {
                          if (config.mod_quality_fps_boost) await api.setQualityFpsBoostMod(false);
                          if (config.mod_fps_boost) await api.setFpsBoostMod(false);
                          onToast('success', tr('Mods FPS desativados e INIs restaurados.', 'FPS Mods disabled and INIs restored.'));
                        } else if (mode.id === 'fps30') {
                          await api.setFpsBoostMod(true);
                          onToast('success', tr('Mod FPS Boost 30+ aplicado (snapshot salvo).', 'FPS Boost 30+ applied (snapshot saved).'));
                        } else if (mode.id === 'ultra40') {
                          const is8Gb = hardware.gpu.vram_mb > 0 && hardware.gpu.vram_mb <= 8500;
                          await api.setQualityFpsBoostMod(true, 'ultra_40fps', is8Gb ? 'off' : '2x');
                          onToast(
                            'success',
                            is8Gb
                              ? tr(
                                  'Modo 40+ FPS (zero-flicker + pause seguro) aplicado: stream_budget=default + 1 level down + Nexus Turbo Booster!',
                                  '40+ FPS Mode (flicker-free & pause-safe) applied: stream_budget=default + 1 level down + Nexus Turbo Booster!',
                                )
                              : tr(
                                  'Modo Ultra 40+ FPS + Nexus Turbo Booster aplicados!',
                                  'Ultra 40+ FPS Mode + Nexus Turbo Booster applied!',
                                ),
                          );
                        } else {
                          const safeTier = config.mod_quality_fps_tier === 'ultra_40fps' ? 'quality' : config.mod_quality_fps_tier;
                          await api.setQualityFpsBoostMod(true, safeTier);
                          onToast('success', tr('Mod Qualidade + Alto FPS aplicado mantendo sua resolução.', 'Quality + High FPS Mod applied keeping your resolution.'));
                        }
                        await onRefresh();
                      } catch (e) {
                        onToast('error', formatError(e));
                      } finally {
                        setBusy(false);
                      }
                    }}
                    className={`flex-1 py-1 px-2 rounded-lg text-[11px] font-semibold transition-colors whitespace-nowrap disabled:opacity-40 cursor-pointer ${
                      active ? mode.activeClass : 'text-[#A1A1AA] hover:text-white'
                    }`}
                  >
                    {mode.label}
                  </button>
                );
              })}
            </div>
          </div>
        </div>
      </section>

      {/* Prévia Técnica Expansível */}
      {previewOpen && launchPreview && (
        <section className="nexus-panel rounded-2xl p-4 space-y-2.5">
          <div className="flex items-center justify-between text-xs font-semibold text-[#F4F4F5]">
            <span className="flex items-center gap-2">
              <Terminal className="w-4 h-4 text-[#A78BFA]" /> {tr('Prévia Técnica Exata de Inicialização', 'Exact Launch Command Preview')}
            </span>
            <button type="button" onClick={() => setPreviewOpen(false)} className="text-[#A1A1AA] hover:text-white">
              {tr('Fechar', 'Close')}
            </button>
          </div>
          <div className="bg-[#09090F] border border-white/10 rounded-xl p-2.5 font-mono text-xs text-emerald-300 overflow-x-auto">
            {launchPreview.full_command_line}
          </div>
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-2.5 text-[11px]">
            <div className="bg-[#09090F] border border-white/10 rounded-xl p-2.5 max-h-28 overflow-y-auto font-mono text-[#D4D4D8]">
              {launchPreview.env_vars.map(([k, v]) => (
                <div key={k} className="truncate">
                  <span className="text-[#A1A1AA]">{k}=</span>
                  {v}
                </div>
              ))}
            </div>
            <div className="bg-[#09090F] border border-white/10 rounded-xl p-2.5 font-mono text-[#A1A1AA] space-y-0.5">
              <div>Data: {launchPreview.effective_data_dir}</div>
              <div>Cache: {launchPreview.effective_cache_dir}</div>
              <div>Pipelines: {launchPreview.effective_pipeline_cache_dir}</div>
            </div>
          </div>
        </section>
      )}

      {/* Linha 2: 4 Chips Compactos de Status Real */}
      <section className="grid grid-cols-2 xl:grid-cols-4 gap-3">
        <button
          type="button"
          onClick={() => onNavigate('cache')}
          className="nexus-surface rounded-xl px-3.5 py-2.5 text-left hover:border-[#8B5CF6]/40 transition-colors"
        >
          <div className="flex items-center justify-between text-[11px] text-[#A1A1AA]">
            <span className="flex items-center gap-1.5 font-medium">
              <Cpu className="w-3.5 h-3.5 text-[#A78BFA]" /> GPU & Shader Heap
            </span>
            <StatusBadge tone={nvHeap?.heap_mb === 1024 || nvHeap?.heap_mb === 2048 ? 'success' : 'warning'}>
              {nvHeap?.heap_mb ? `${nvHeap.heap_mb} MiB` : tr('Padrão', 'Default')}
            </StatusBadge>
          </div>
          <div className="text-xs font-semibold text-[#F4F4F5] mt-1 truncate">{hardware.gpu.name}</div>
        </button>

        <button
          type="button"
          onClick={() => onNavigate('controls')}
          className="nexus-surface rounded-xl px-3.5 py-2.5 text-left hover:border-[#8B5CF6]/40 transition-colors"
        >
          <div className="flex items-center justify-between text-[11px] text-[#A1A1AA]">
            <span className="flex items-center gap-1.5 font-medium">
              <Gamepad2 className="w-3.5 h-3.5 text-[#A78BFA]" /> {tr('Controle', 'Controller')}
            </span>
            <StatusBadge tone={controllers?.any_connected ? 'success' : 'neutral'}>
              {controllers?.any_connected ? tr('Conectado', 'Connected') : tr('Desconectado', 'Disconnected')}
            </StatusBadge>
          </div>
          <div className="text-xs font-semibold text-[#F4F4F5] mt-1 truncate">
            {controllers?.controllers[0]?.display_name ?? tr('Nenhum controle XInput', 'No XInput controller')}
          </div>
        </button>

        <button
          type="button"
          onClick={() => onNavigate('saves')}
          className="nexus-surface rounded-xl px-3.5 py-2.5 text-left hover:border-[#8B5CF6]/40 transition-colors"
        >
          <div className="flex items-center justify-between text-[11px] text-[#A1A1AA]">
            <span className="flex items-center gap-1.5 font-medium">
              <Save className="w-3.5 h-3.5 text-[#A78BFA]" /> {tr('Save Principal', 'Primary Save')}
            </span>
            <StatusBadge tone={saves?.conflict_warning ? 'warning' : primarySave?.valid ? 'success' : 'neutral'}>
              {primarySave?.progress_percent !== null && primarySave?.progress_percent !== undefined
                ? `${primarySave.progress_percent.toFixed(2)}%`
                : primarySave ? tr('Válido', 'Valid') : tr('Sem slot', 'No slot')}
            </StatusBadge>
          </div>
          <div className="text-xs font-semibold text-[#F4F4F5] mt-1 truncate">
            {primarySave?.mission_title ?? primarySave?.container_name ?? tr('Nenhum slot', 'No slot')}
          </div>
        </button>

        <button
          type="button"
          onClick={() => onNavigate('diagnostics')}
          className="nexus-surface rounded-xl px-3.5 py-2.5 text-left hover:border-[#8B5CF6]/40 transition-colors"
        >
          <div className="flex items-center justify-between text-[11px] text-[#A1A1AA]">
            <span className="flex items-center gap-1.5 font-medium">
              <HardDrive className="w-3.5 h-3.5 text-[#A78BFA]" /> {tr('Saúde & Disco', 'Health & Disk')}
            </span>
            <StatusBadge
              tone={
                larp_validation.valid && game_validation.valid && (diagnostics?.active_issue_count ?? 0) === 0
                  ? 'success'
                  : 'warning'
              }
            >
              {larp_validation.valid && game_validation.valid
                ? tr('Operacional', 'Operational')
                : tr('Verificar', 'Check')}
            </StatusBadge>
          </div>
          <div className="text-xs font-semibold text-[#F4F4F5] mt-1 truncate">
            {hardware.larp_storage
              ? `${hardware.larp_storage.drive} ${hardware.larp_storage.bus_type} (${hardware.larp_storage.free_gb.toFixed(0)} GB ${tr('livres', 'free')})`
              : config.larp_dir || tr('Configure nas Configurações', 'Configure in Settings')}
          </div>
        </button>
      </section>

      {/* Campo Dedicado na Tela Inicial: Central de Atualizações (LARP + Nexus Launcher) */}
      <section
        className={`rounded-xl border px-4 py-3 space-y-2 text-xs ${
          updateState.availableUpdate || launcherUpdate?.update_available
            ? 'bg-gradient-to-r from-amber-500/15 via-[#8B5CF6]/15 to-[#11111B] border-amber-400/45 shadow-[0_0_20px_rgba(245,158,11,0.12)]'
            : 'nexus-surface'
        }`}
      >
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-2.5 min-w-0 flex-1">
            {updateState.checking ? (
              <RefreshCw className="w-4 h-4 text-[#A78BFA] animate-spin shrink-0" />
            ) : updateState.availableUpdate || launcherUpdate?.update_available ? (
              <Download className="w-4 h-4 text-amber-300 shrink-0" />
            ) : (
              <CheckCircle2 className="w-4 h-4 text-[#34D399] shrink-0" />
            )}
            <div className="min-w-0 space-y-0.5">
              <div className="truncate">
                <span className="font-semibold text-[#F4F4F5]">
                  {tr('Atualizações do LARP', 'LARP Updates')}:
                </span>{' '}
                {updateState.checking ? (
                  <span className="text-[#D4D4D8]">
                    {tr('Verificando novas versões no GitHub...', 'Checking GitHub for new releases...')}
                  </span>
                ) : updateState.availableUpdate ? (
                  <span className="text-amber-200 font-semibold">
                    {tr(
                      `Nova versão do LARP disponível (${larp_validation.build_info?.version ?? '—'} → ${updateState.availableUpdate.tag_name})`,
                      `New LARP release available (${larp_validation.build_info?.version ?? '—'} → ${updateState.availableUpdate.tag_name})`,
                    )}
                  </span>
                ) : updateState.error ? (
                  <span className="text-[#A1A1AA]">
                    {tr('Sem conexão no momento para checar updates.', 'Unable to reach GitHub right now.')}
                  </span>
                ) : !updateState.latestStable ? (
                  <span className="text-[#D4D4D8]">
                    {tr('Sem versão estável disponível para comparação.', 'No stable release available for comparison.')}
                  </span>
                ) : (
                  <span className="text-[#D4D4D8]">
                    {tr(
                      `LARP atualizado (${larp_validation.build_info?.version ?? '—'})`,
                      `LARP up to date (${larp_validation.build_info?.version ?? '—'})`,
                    )}
                  </span>
                )}
              </div>
              <div className="truncate text-[11px]">
                <span className="font-semibold text-[#A1A1AA]">
                  {tr('Nexus Launcher', 'Nexus Launcher')}:
                </span>{' '}
                {launcherUpdate?.update_available ? (
                  <span className="text-emerald-300 font-semibold">
                    {tr(
                      `Nova versão disponível (${launcherUpdate.current_version} → ${launcherUpdate.latest_version}) — clique para instalar com confirmação`,
                      `New launcher release available (${launcherUpdate.current_version} → ${launcherUpdate.latest_version}) — click to review & install`,
                    )}
                  </span>
                ) : (
                  <span className="text-[#A1A1AA]">
                    {tr('Atualizado', 'Up to date')}
                    {updateState.lastCheckedAt && (
                      <>
                        {' '}· {tr('Última verificação:', 'Last check:')}{' '}
                        {new Date(updateState.lastCheckedAt).toLocaleTimeString(
                          lang === 'en-US' ? 'en-US' : 'pt-BR',
                          { hour: '2-digit', minute: '2-digit' },
                        )}
                      </>
                    )}
                  </span>
                )}
              </div>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2 shrink-0">
            {launcherUpdate?.update_available && (
              <button
                type="button"
                onClick={onApplyLauncherUpdate}
                className="px-3 py-1.5 rounded-lg font-semibold bg-emerald-500/20 border border-emerald-400/40 text-emerald-200 hover:bg-emerald-500/30 flex items-center gap-1.5"
              >
                <Download className="w-3.5 h-3.5" />
                {tr(`Atualizar Launcher ${launcherUpdate.latest_version}`, `Update Launcher ${launcherUpdate.latest_version}`)}
              </button>
            )}
            {updateState.availableUpdate && (
              <button
                type="button"
                onClick={() => onNavigate('updates')}
                className="nexus-play-glow px-3.5 py-1.5 rounded-lg font-semibold text-white flex items-center gap-1.5"
              >
                <Download className="w-3.5 h-3.5" />
                {tr(`Atualizar LARP (${updateState.availableUpdate.tag_name})`, `Update LARP (${updateState.availableUpdate.tag_name})`)}
              </button>
            )}
            <button
              type="button"
              disabled={updateState.checking}
              onClick={() => onCheckUpdates()}
              className="px-3 py-1.5 rounded-lg bg-[#09090F] border border-white/15 hover:border-[#8B5CF6] text-[#F4F4F5] font-medium flex items-center gap-1.5 disabled:opacity-40"
            >
              <RefreshCw className={`w-3.5 h-3.5 ${updateState.checking ? 'animate-spin' : ''}`} />
              {tr('Verificar', 'Check')}
            </button>
          </div>
        </div>
      </section>

      {/* Linha 3: Ajustes Rápidos + Perfis Compactados para caber sem scroll */}
      <section className="grid grid-cols-1 xl:grid-cols-12 gap-3.5">
        <div className="xl:col-span-8 nexus-panel rounded-2xl p-4 space-y-3">
          <div className="flex items-center justify-between gap-2">
            <h2 className="text-sm font-bold text-[#F4F4F5]">{tr('Ajustes Rápidos', 'Quick Settings')}</h2>
            <div className="flex items-center gap-3 text-xs">
              <button
                type="button"
                onClick={() => onNavigate('mods')}
                className="text-[#34D399] hover:underline font-medium"
              >
                {tr('Configurar Mods & Boost →', 'Configure Mods & Boost →')}
              </button>
              <button
                type="button"
                onClick={() => onNavigate('graphics')}
                className="text-[#A78BFA] hover:underline font-medium"
              >
                {tr('Gráficos avançados →', 'Advanced graphics →')}
              </button>
            </div>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            <div className="space-y-1">
              <div className="text-[11px] font-semibold text-[#A1A1AA]">Console</div>
              <SegmentedControl
                size="sm"
                value={eff.console.value}
                disabled={busy || running_status.running}
                onChange={(v) => applyQuickField({ menu: { console: v } })}
                options={[
                  { value: 'series-s', label: 'Series S' },
                  { value: 'series-x', label: 'Series X' },
                ]}
              />
            </div>

            <div className="space-y-1">
              <div className="text-[11px] font-semibold text-[#A1A1AA]">{tr('Modo de Tela & Limite FPS', 'Display Mode & FPS Limit')}</div>
              <div className="flex flex-wrap gap-1.5">
                <SegmentedControl
                  size="sm"
                  value={eff.display_mode.value}
                  disabled={busy || running_status.running}
                  onChange={(v) => applyQuickField({ menu: { display_mode: v } })}
                  options={[
                    { value: 'borderless', label: tr('Sem bordas', 'Borderless') },
                    { value: 'windowed', label: tr('Janela', 'Windowed') },
                  ]}
                />
                <SegmentedControl
                  size="sm"
                  value={eff.frame_rate.value}
                  disabled={busy || running_status.running}
                  onChange={(v) =>
                    applyQuickField({ options: { frame_rate: v }, picture: { frame_rate: v } })
                  }
                  options={[
                    { value: '30', label: '30' },
                    { value: '40', label: '40' },
                    { value: '60', label: '60' },
                  ]}
                />
              </div>
            </div>

            <div className="space-y-1">
              <div className="text-[11px] font-semibold text-[#A1A1AA]">{tr('Resolução de saída', 'Output Resolution')}</div>
              <ChoiceButtons
                compact
                value={eff.resolution.value}
                disabled={busy || running_status.running}
                onChange={(v) => applyQuickField({ picture: { resolution: v } })}
                options={[
                  { value: 'default', label: tr('Padrão', 'Default') },
                  { value: '1280x720', label: '720p' },
                  { value: '1664x936', label: '936p' },
                  { value: '1920x1080', label: '1080p' },
                  { value: '2560x1440', label: '1440p' },
                ]}
              />
            </div>

            <div className="space-y-1">
              <div className="text-[11px] font-semibold text-[#A1A1AA]">Upscaler, Frame Gen & F9</div>
              <div className="flex flex-wrap gap-1.5">
                <SegmentedControl
                  size="sm"
                  value={eff.upscaler.value}
                  disabled={busy || running_status.running}
                  onChange={(v) => applyQuickField({ picture: { upscaler: v } })}
                  options={[
                    { value: 'dlss', label: 'DLSS' },
                    { value: 'fsr', label: 'FSR' },
                    { value: 'dittosr', label: 'DittoSR' },
                    { value: 'off', label: 'Off' },
                  ]}
                />
                <SegmentedControl
                  size="sm"
                  value={eff.frame_generation.value}
                  disabled={busy || running_status.running}
                  onChange={(v) => applyQuickField({ picture: { frame_generation: v } })}
                  options={[
                    { value: 'off', label: 'FG Off' },
                    { value: '2x', label: 'FG 2×' },
                  ]}
                />
                <SegmentedControl
                  size="sm"
                  value={eff.perf_overlay.value}
                  disabled={busy || running_status.running}
                  onChange={(v) => applyQuickField({ menu: { perf_overlay: v } })}
                  options={[
                    { value: '0', label: 'F9 Off' },
                    { value: 'mini', label: 'Mini' },
                    { value: '1', label: 'Full' },
                  ]}
                />
              </div>
            </div>
          </div>
        </div>

        {/* Perfis compactos */}
        <div className="xl:col-span-4 nexus-panel rounded-2xl p-4 space-y-2">
          <div className="flex items-center justify-between">
            <div className="text-sm font-bold text-[#F4F4F5] flex items-center gap-1.5">
              <Layers className="w-4 h-4 text-[#A78BFA]" /> {tr('Perfis', 'Profiles')}
            </div>
            <button
              type="button"
              onClick={() => onNavigate('profiles')}
              className="text-xs text-[#A78BFA] hover:underline"
            >
              {tr('Comparar / Editar', 'Compare / Edit')}
            </button>
          </div>
          <div className="grid grid-cols-2 gap-1.5">
            {(() => {
              const currentConsole = eff.console.value === 'series-x' ? 'series-x' : 'series-s';
              const filtered = profiles.filter(
                (p) => p.console === currentConsole || p.id === 'personalizado',
              );
              const labelEnMap: Record<string, string> = {
                'series-s-padrao': 'Series S Default',
                'desempenho-maximo': 'Max Performance',
                equilibrado: 'Balanced',
                'qualidade-series-s': 'Graphics Quality (Series S)',
                estabilidade: 'Stability',
                'series-x-padrao': 'Series X Default',
                'qualidade-grafica': 'Graphics Quality (Series X)',
                'series-x-desempenho': 'Max Performance (Series X)',
                'series-x-estabilidade': 'Stability (Series X)',
                personalizado: 'Custom',
              };
              return filtered.slice(0, 6).map((p) => {
                const isSelected = p.id === config.active_profile_id;
                const isSynced = isSelected && eff.profile_in_sync;
                const displayName = lang === 'en-US' ? labelEnMap[p.id] ?? p.name : p.name;
                return (
                  <button
                    key={p.id}
                    type="button"
                    disabled={busy || running_status.running}
                    onClick={async () => {
                      try {
                        setBusy(true);
                        await api.activateProfile(p.id);
                        await onRefresh();
                        onToast(
                          'success',
                          tr(`Perfil "${displayName}" ativado.`, `Profile "${displayName}" activated.`),
                        );
                      } catch (e) {
                        onToast('error', formatError(e));
                      } finally {
                        setBusy(false);
                      }
                    }}
                    className={`text-left px-2.5 py-2 rounded-xl border text-xs transition-all ${
                      isSynced
                        ? 'bg-[#8B5CF6]/20 border-[#8B5CF6] text-white'
                        : isSelected
                        ? 'bg-[#FBBF24]/10 border-[#FBBF24]/45 text-white'
                        : 'bg-[#09090F] border-white/10 text-[#A1A1AA] hover:text-white'
                    }`}
                  >
                    <div className="font-semibold truncate">{displayName}</div>
                    <div className="text-[10px] opacity-80">
                      {p.console === 'series-s' ? 'Series S' : 'Series X'} · {p.frame_rate} FPS
                    </div>
                  </button>
                );
              });
            })()}
          </div>
        </div>
      </section>

      {dryRun && (
        <section
          className={`rounded-xl border p-3 text-xs ${
            dryRun.success
              ? 'bg-emerald-500/10 border-emerald-500/30 text-emerald-200'
              : 'bg-rose-500/10 border-rose-500/30 text-rose-200'
          }`}
        >
          <div className="flex items-center justify-between font-semibold">
            <span className="flex items-center gap-1.5">
              {dryRun.success ? <CheckCircle2 className="w-4 h-4" /> : <AlertCircle className="w-4 h-4" />}
              Dry-run LARP (exit {dryRun.exit_code ?? '—'})
            </span>
            <button type="button" onClick={() => setDryRun(null)} className="underline">
              {tr('Fechar', 'Close')}
            </button>
          </div>
          <pre className="whitespace-pre-wrap font-mono text-[11px] max-h-24 overflow-y-auto mt-1">
            {dryRun.output || tr('(sem saída)', '(no output)')}
          </pre>
        </section>
      )}

      {/* Mensagem de Migração movida para o RODAPÉ e ocultada após configurar ou dispensar */}
      {showMigrationBanner && (
        <div className="rounded-xl bg-[#11111B] border border-[#8B5CF6]/30 px-4 py-2.5 flex flex-wrap items-center justify-between gap-3 text-xs">
          <div className="flex items-center gap-2 min-w-0">
            <FolderCog className="w-4 h-4 text-[#A78BFA] shrink-0" />
            <span className="text-[#D4D4D8] truncate">
              {tr(
                'Dica: separe saves e caches em pastas persistentes fora da pasta do LARP para proteger contra futuras atualizações.',
                'Tip: move saves and shader caches to persistent folders outside the LARP folder to protect them across future updates.',
              )}
            </span>
          </div>
          <div className="flex items-center gap-2 shrink-0">
            <button
              type="button"
              onClick={onOpenMigration}
              className="px-3 py-1.5 rounded-lg font-semibold bg-[#8B5CF6] hover:bg-[#7c4dff] text-white"
            >
              {tr('Migrar agora', 'Migrate now')}
            </button>
            <button
              type="button"
              onClick={dismissMigrationBanner}
              title={tr('Não mostrar novamente', 'Do not show again')}
              className="p-1.5 rounded-lg text-[#A1A1AA] hover:text-white hover:bg-white/10"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          </div>
        </div>
      )}

      {/* Modal setup rápido do Discord Rich Presence */}
      <Modal
        open={discordModalOpen}
        onClose={() => setDiscordModalOpen(false)}
        title={tr('Discord Rich Presence — GTA VI no seu perfil', 'Discord Rich Presence Setup')}
        footer={
          <>
            <button
              type="button"
              onClick={() => setDiscordModalOpen(false)}
              className="px-4 py-2 rounded-xl text-xs text-[#A1A1AA] hover:text-white"
            >
              {tr('Fechar', 'Close')}
            </button>
            <button
              type="button"
              onClick={async () => {
                try {
                  setBusy(true);
                  const [, rpcSt] = await api.saveDiscordRpcConfig(true, discordAppIdDraft.trim());
                  await onRefresh();
                  setDiscordModalOpen(false);
                  onToast(
                    'success',
                    rpcSt.connected
                      ? tr('Discord Rich Presence conectado!', 'Discord Rich Presence connected!')
                      : rpcSt.activity_summary,
                  );
                } catch (e) {
                  onToast('error', formatError(e));
                } finally {
                  setBusy(false);
                }
              }}
              className="nexus-play-glow px-5 py-2 rounded-xl text-xs font-semibold text-white"
            >
              {tr('Salvar e Conectar', 'Save & Connect')}
            </button>
          </>
        }
      >
        <div className="space-y-3 text-xs text-[#D4D4D8]">
          <p className="leading-relaxed">
            {tr(
              'O Nexus já conecta automaticamente ao Discord como "Jogando Grand Theft Auto VI" usando o App ID integrado (1445160676522856458). Só preencha abaixo se quiser usar um App ID próprio com arte personalizada:',
              'Nexus automatically connects to Discord as "Playing Grand Theft Auto VI" using the built-in App ID (1445160676522856458). Only enter a custom App ID below if you uploaded custom art assets:',
            )}
          </p>
          <ol className="list-decimal list-inside space-y-1 text-[#A1A1AA]">
            <li>{tr('Deixe o campo em branco para usar o status oficial automático de GTA VI.', 'Leave blank to use automatic GTA VI Rich Presence.')}</li>
            <li>{tr('(Opcional) Para ícones personalizados (gta_vi / nexus_logo), crie um App em discord.com/developers/applications.', '(Optional) For custom icons (gta_vi / nexus_logo), create an App at discord.com/developers/applications.')}</li>
          </ol>
          <label className="block space-y-1 pt-1">
            <span className="font-semibold text-white">Discord Application ID ({tr('Opcional — vazio = padrão GTA VI', 'Optional — blank = GTA VI default')})</span>
            <input
              value={discordAppIdDraft}
              onChange={(e) => setDiscordAppIdDraft(e.target.value)}
              placeholder={tr('Vazio = automático GTA VI (1445160676522856458)', 'Blank = automatic GTA VI (1445160676522856458)')}
              className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-xs text-white font-mono"
            />
          </label>
          {discordStatus && (
            <div className="text-[11px] text-[#A1A1AA]">
              Status atual: <strong className="text-white">{discordStatus.activity_summary}</strong>
            </div>
          )}
        </div>
      </Modal>

      {/* Modal aviso controle desconectado */}
      <Modal
        open={noControllerModalOpen}
        onClose={() => {
          setNoControllerModalOpen(false);
          setControllerRecheckMsg(null);
        }}
        title={tr('Nenhum controle XInput detectado neste momento', 'No active controller detected right now')}
        footer={
          <>
            <button
              type="button"
              onClick={() => {
                setNoControllerModalOpen(false);
                setControllerRecheckMsg(null);
              }}
              className="px-4 py-2 rounded-xl text-sm text-[#A1A1AA] hover:text-white"
            >
              {tr('Cancelar', 'Cancel')}
            </button>
            <button
              type="button"
              disabled={checkingController}
              onClick={async () => {
                try {
                  setCheckingController(true);
                  const rep = await api.getControllersStatus();
                  await onRefresh();
                  if (rep.any_connected) {
                    setNoControllerModalOpen(false);
                    setControllerRecheckMsg(null);
                    const name = rep.controllers[0]?.display_name ?? 'Controller';
                    onToast(
                      'success',
                      tr(`Controle detectado: ${name}!`, `Controller detected: ${name}!`),
                    );
                  } else {
                    const nowStr = new Date().toLocaleTimeString(lang === 'en-US' ? 'en-US' : 'pt-BR');
                    setControllerRecheckMsg(
                      tr(
                        `Verificado às ${nowStr} — nenhum controle ativo. Pressione qualquer botão no controle para acordá-lo.`,
                        `Checked at ${nowStr} — no active controller. Press any button on your controller to wake it up.`,
                      ),
                    );
                  }
                } catch (e) {
                  onToast('error', formatError(e));
                } finally {
                  setCheckingController(false);
                }
              }}
              className="px-4 py-2 rounded-xl text-sm bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1.5 disabled:opacity-50"
            >
              <RefreshCw className={`w-4 h-4 ${checkingController ? 'animate-spin' : ''}`} />
              {checkingController ? tr('Verificando...', 'Checking...') : tr('Verificar novamente', 'Check again')}
            </button>
            <button
              type="button"
              onClick={executeLaunchNow}
              className="px-4 py-2 rounded-xl text-sm bg-white/10 hover:bg-white/15 text-white"
            >
              {tr('Continuar sem controle', 'Continue without controller')}
            </button>
            <button
              type="button"
              onClick={handleForceXboxAndLaunch}
              className="nexus-play-glow px-5 py-2 rounded-xl text-sm font-semibold text-white"
            >
              {tr('Forçar ícones Xbox e Jogar', 'Force Xbox Icons & Play')}
            </button>
          </>
        }
      >
        <div className="space-y-3">
          <div className="flex items-start gap-3 rounded-xl bg-[#FBBF24]/10 border border-[#FBBF24]/30 p-3.5 text-sm text-[#FDE68A]">
            <AlertTriangle className="w-5 h-5 text-[#FBBF24] shrink-0 mt-0.5" />
            <div>
              {tr(
                'Com LARP_PROMPTS=auto, se você ligar o controle só depois que o jogo abrir, o controle funcionará, mas os ícones na tela podem ficar presos em teclas de teclado.',
                'With LARP_PROMPTS=auto, if you turn on your controller after launching the game, inputs work but on-screen prompts may stay stuck on keyboard keys.',
              )}
            </div>
          </div>
          {controllerRecheckMsg && (
            <div className="rounded-xl bg-[#09090F] border border-white/10 px-3 py-2 text-xs text-[#D4D4D8]">
              {controllerRecheckMsg}
            </div>
          )}
        </div>
      </Modal>
    </div>
  );
}
