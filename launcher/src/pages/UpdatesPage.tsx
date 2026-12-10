import { useEffect, useMemo, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import {
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  Download,
  Filter,
  RefreshCw,
  RotateCcw,
  ShieldCheck,
  Trash2,
} from 'lucide-react';
import { Modal } from '../components/Modal';
import { StatusBadge } from '../components/ui/StatusBadge';
import { CURRENT_LAUNCHER_VERSION } from '../components/WhatsNewModal';
import { useI18n } from '../i18n';
import { api, formatBytes, formatError } from '../lib/tauri';
import { compareBaseSemver, compareSemver, isNewerVersion, parseSemver } from '../lib/version';
import type {
  AppSnapshot,
  LarpEditionChannel,
  LauncherReleaseCheck,
  PreparedUpdate,
  ReleaseAssetInfo,
  RollbackSnapshot,
  UpdateMonitorState,
  UpdateProgressEvent,
} from '../types/api';

interface UpdatesPageProps {
  snapshot: AppSnapshot;
  updateState: UpdateMonitorState;
  launcherUpdate: LauncherReleaseCheck | null;
  launcherUpdateApplying: boolean;
  onCheckLauncherUpdate: () => Promise<void>;
  onApplyLauncherUpdate: () => Promise<void>;
  onCheckUpdates: (edition?: LarpEditionChannel) => Promise<void>;
  onRefresh: () => Promise<void>;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
  onAskModal: (opts: { title: string; body: string; onConfirm?: () => Promise<void> }) => void;
}

export function UpdatesPage({
  snapshot,
  updateState,
  launcherUpdate,
  launcherUpdateApplying,
  onCheckLauncherUpdate,
  onApplyLauncherUpdate,
  onCheckUpdates,
  onRefresh,
  onToast,
  onAskModal,
}: UpdatesPageProps) {
  const { lang, tr } = useI18n();
  const [rollbacks, setRollbacks] = useState<RollbackSnapshot[]>([]);
  const [showPrereleases, setShowPrereleases] = useState(false);
  const [showIncompatible, setShowIncompatible] = useState(false);
  const [showOlder, setShowOlder] = useState(false);
  const [progress, setProgress] = useState<UpdateProgressEvent | null>(null);
  const [prepared, setPrepared] = useState<PreparedUpdate | null>(null);
  const [busyAction, setBusyAction] = useState(false);
  const [uninstallOpen, setUninstallOpen] = useState(false);

  const detected = snapshot.larp_validation.build_info;
  const binaryMismatch = detected?.sha256_matches === false;
  const installedVer = snapshot.larp_validation.larp_exe_exists && !binaryMismatch
    ? detected?.version ?? ''
    : '';
  const isUnknownInstalled =
    !installedVer.trim() || /^(desconhecida|unknown|—|-)$/i.test(installedVer.trim());
  const { releases, latestStable, checking } = updateState;
  const activeChannel: LarpEditionChannel =
    snapshot.config.larp_edition === 'amd-fork'
      ? 'amd-fork'
      : snapshot.config.larp_edition === 'amd'
      ? 'amd'
      : snapshot.config.larp_edition === 'nvidia'
      ? 'nvidia'
      : snapshot.hardware.gpu.vendor === 'AMD'
      ? 'amd'
      : 'nvidia';
  const isAnyAmdChannel = activeChannel === 'amd' || activeChannel === 'amd-fork';
  const activeRepo =
    activeChannel === 'amd-fork'
      ? 'iceboerg00/larp-amd (Fork AMD)'
      : activeChannel === 'amd'
      ? 'larpcity/larp (AMD Oficial)'
      : 'larpcity/larp (NVIDIA)';

  async function refreshRollbacks() {
    try {
      const rbs = await api.listRollbacks();
      setRollbacks(rbs);
    } catch {
      // ignora erro se pasta ainda não configurada
    }
  }

  useEffect(() => {
    refreshRollbacks();
    const unlistenPromise = listen<UpdateProgressEvent>('update-progress', (ev) => {
      setProgress(ev.payload);
    });
    return () => {
      unlistenPromise.then((u) => u());
    };
  }, [snapshot.config.larp_dir]);

  const visibleReleases = useMemo(() => {
    const hostVendor = snapshot.hardware.gpu.vendor;
    return releases
      .filter((r) => {
        if (!r.prerelease || r.tag_name === installedVer) return true;
        if (showPrereleases || isAnyAmdChannel) return true;
        // Pacotes AMD e Linux oficiais são publicados como pre-release no GitHub:
        // exibimos automaticamente quando o filtro "Mostrar AMD/Linux" está ativo ou na GPU AMD do usuário.
        if (
          showIncompatible &&
          r.assets.some((a) => a.gpu_channel === 'AMD' || a.platform === 'Linux')
        ) {
          return true;
        }
        if (hostVendor === 'AMD' && r.assets.some((a) => a.gpu_channel === 'AMD')) {
          return true;
        }
        return false;
      })
      .sort((a, b) => compareSemver(b.tag_name, a.tag_name));
  }, [releases, installedVer, showPrereleases, showIncompatible, snapshot.hardware.gpu.vendor, isAnyAmdChannel]);

  const newerOrInstalledReleases = useMemo(() => {
    if (isUnknownInstalled) return visibleReleases;
    return visibleReleases.filter((r) => {
      if (isNewerVersion(r.tag_name, installedVer) || compareSemver(r.tag_name, installedVer) === 0) {
        return true;
      }
      if (showIncompatible && compareBaseSemver(r.tag_name, installedVer) >= 0) {
        return true;
      }
      return false;
    });
  }, [visibleReleases, installedVer, isUnknownInstalled, showIncompatible]);

  const olderReleases = useMemo(() => {
    if (isUnknownInstalled) return [];
    return visibleReleases.filter((r) => {
      const isInTop =
        isNewerVersion(r.tag_name, installedVer) ||
        compareSemver(r.tag_name, installedVer) === 0 ||
        (showIncompatible && compareBaseSemver(r.tag_name, installedVer) >= 0);
      return !isInTop;
    });
  }, [visibleReleases, installedVer, isUnknownInstalled, showIncompatible]);

  const hasNewerStable = Boolean(
    latestStable && !isUnknownInstalled && isNewerVersion(latestStable.tag_name, installedVer),
  );

  async function handleCheckAll() {
    await Promise.all([onCheckUpdates(), refreshRollbacks()]);
  }

  async function handleDownload(tagName: string, asset: ReleaseAssetInfo) {
    try {
      setBusyAction(true);
      setProgress({
        stage: 'starting',
        downloaded_bytes: 0,
        total_bytes: asset.size,
        percent: 0,
        message: tr('Iniciando download...', 'Starting download...'),
      });
      const res = await api.downloadPrepareUpdate(tagName, asset);
      setPrepared(res);
      onToast(
        'success',
        tr(
          `${asset.name} baixado e validado via SHA-256!`,
          `${asset.name} downloaded and SHA-256 verified!`,
        ),
      );
    } catch (e) {
      setProgress(null);
      onToast('error', formatError(e));
    } finally {
      setBusyAction(false);
    }
  }

  function handleApplyPrepared() {
    if (!prepared) return;
    const targetPrepared = prepared;
    onAskModal({
      title: tr(`Aplicar atualização ${targetPrepared.tag_name}?`, `Apply update ${targetPrepared.tag_name}?`),
      body: tr(
        `Backup prévio de saves (${snapshot.config.backup_before_update ? 'ativado' : 'desativado'}) e snapshot de rollback serão garantidos antes de substituir bin\\ em segundo plano sem travar a janela.`,
        `Pre-update save backup (${snapshot.config.backup_before_update ? 'enabled' : 'disabled'}) and rollback snapshot will be created before updating bin\\ in the background without freezing the UI.`,
      ),
      onConfirm: async () => {
        try {
          setBusyAction(true);
          setProgress({
            stage: 'applying',
            downloaded_bytes: 0,
            total_bytes: null,
            percent: 10,
            message: tr('Preparando atualização em segundo plano...', 'Preparing update in background...'),
          });
          const snap = await api.applyPreparedUpdate(targetPrepared.extracted_dir, targetPrepared.tag_name);
          setPrepared(null);
          setProgress(null);
          await onRefresh();
          await Promise.all([refreshRollbacks(), onCheckUpdates()]);
          onToast(
            'success',
            tr(
              `Atualização aplicada! Rollback salvo: ${snap.id}`,
              `Update applied! Rollback saved: ${snap.id}`,
            ),
          );
        } catch (e) {
          setProgress(null);
          onToast('error', formatError(e));
        } finally {
          setBusyAction(false);
        }
      },
    });
  }

  function renderReleaseCard(rel: (typeof releases)[number]) {
    const filteredAssets = rel.assets.filter((a) =>
      showIncompatible ? true : a.compatible_with_host,
    );
    if (filteredAssets.length === 0) return null;
    const isInstalled = Boolean(installedVer) && compareSemver(rel.tag_name, installedVer) === 0;
    const isNewer = Boolean(installedVer) && isNewerVersion(rel.tag_name, installedVer);

    return (
      <div
        key={`${rel.tag_name}-${rel.html_url}`}
        className={`rounded-2xl p-5 space-y-4 border ${
          isNewer
            ? 'bg-gradient-to-br from-amber-500/10 to-[#11111B] border-amber-400/40'
            : 'nexus-panel'
        }`}
      >
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex flex-wrap items-center gap-2.5">
            <span className="text-lg font-bold text-[#F4F4F5]">{rel.tag_name}</span>
            {rel.html_url.toLowerCase().includes('iceboerg00/larp-amd') ? (
              <StatusBadge tone="info">Fork iceboerg00/larp-amd</StatusBadge>
            ) : (
              <StatusBadge tone="neutral">LarpCity Oficial</StatusBadge>
            )}
            {isNewer && <StatusBadge tone="warning">{tr('Nova', 'New')}</StatusBadge>}
            {isInstalled && <StatusBadge tone="success">{tr('Instalada', 'Installed')}</StatusBadge>}
            {rel.prerelease ? (
              <StatusBadge tone="warning">{tr('Pré-lançamento', 'Pre-release')}</StatusBadge>
            ) : (
              <StatusBadge tone="purple">{tr('Estável', 'Stable')}</StatusBadge>
            )}
          </div>
          <span className="text-xs text-[#A1A1AA]">
            {tr('Publicado em', 'Published on')}{' '}
            {new Date(rel.published_at).toLocaleDateString(lang === 'en-US' ? 'en-US' : 'pt-BR')}
          </span>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-3">
          {filteredAssets.map((a) => (
            <div
              key={a.name}
              className="bg-[#09090F] border border-white/10 rounded-xl p-4 flex flex-col justify-between gap-3"
            >
              <div className="space-y-1">
                <div className="flex items-center justify-between gap-2">
                  <span className="text-sm font-semibold text-white truncate">{a.name}</span>
                  <StatusBadge tone={a.package_kind === 'FULL' ? 'purple' : 'info'}>
                    {a.package_kind}
                  </StatusBadge>
                </div>
                <div className="text-xs text-[#A1A1AA]">
                  {formatBytes(a.size)} · {a.platform} ({a.gpu_channel})
                </div>
                <div className="text-xs text-[#D4D4D8]">{a.compatibility_note}</div>
              </div>

              <button
                type="button"
                disabled={
                  busyAction ||
                  snapshot.running_status.running ||
                  (!a.compatible_with_host && !(showIncompatible && a.platform === 'Windows'))
                }
                title={
                  !a.compatible_with_host && a.platform !== 'Windows'
                    ? tr(
                        'Pacote Linux (.zip) exibido apenas para referência em PCs Windows.',
                        'Linux package (.zip) shown for reference only on Windows hosts.',
                      )
                    : undefined
                }
                onClick={() => handleDownload(rel.tag_name, a)}
                className="px-4 py-2 rounded-xl text-xs font-semibold bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white disabled:opacity-40 disabled:cursor-not-allowed flex items-center justify-center gap-1.5"
              >
                <Download className="w-3.5 h-3.5" />
                {a.platform !== 'Windows' && !a.compatible_with_host
                  ? tr('Referência Linux', 'Linux Reference')
                  : tr('Baixar e verificar SHA-256', 'Download & verify SHA-256')}
              </button>
            </div>
          ))}
        </div>
      </div>
    );
  }

  return (
    <div className="space-y-6 w-full">
      {/* Auto-Atualização do Próprio Launcher (ONeithan/Nexus-LARP-Launcher) */}
      <div
        className={`rounded-2xl border p-4 flex flex-wrap items-center justify-between gap-3 ${
          launcherUpdate?.update_available
            ? 'bg-gradient-to-r from-emerald-500/15 via-[#8B5CF6]/15 to-[#11111B] border-emerald-400/45'
            : 'nexus-surface'
        }`}
      >
        <div className="space-y-0.5 text-xs">
          <div className="flex flex-wrap items-center gap-2">
            <span className="font-bold text-sm text-white">Nexus LARP Launcher</span>
            <StatusBadge tone="purple">v{launcherUpdate?.current_version ?? CURRENT_LAUNCHER_VERSION}</StatusBadge>
            <StatusBadge tone={launcherUpdate?.update_available ? 'warning' : 'success'}>
              {launcherUpdate?.update_available
                ? tr(`Nova versão ${launcherUpdate.latest_version}`, `New version ${launcherUpdate.latest_version}`)
                : tr('Atualizado no GitHub', 'Up to date on GitHub')}
            </StatusBadge>
          </div>
          <p className="text-[#A1A1AA]">
            {tr(
              `Repositório do launcher: ONeithan/Nexus-LARP-Launcher · Auto-atualização: ${snapshot.config.auto_update_launcher ? 'ativa (atualiza sozinho sem baixar manualmente)' : 'manual'}.`,
              `Launcher repository: ONeithan/Nexus-LARP-Launcher · Auto-update: ${snapshot.config.auto_update_launcher ? 'enabled' : 'manual'}.`,
            )}
          </p>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            disabled={launcherUpdateApplying}
            onClick={onCheckLauncherUpdate}
            className="px-3 py-1.5 rounded-xl text-xs font-medium bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1.5 disabled:opacity-40"
          >
            <RefreshCw className="w-3.5 h-3.5" /> {tr('Checar Launcher', 'Check Launcher')}
          </button>
          {launcherUpdate?.update_available && (
            <button
              type="button"
              disabled={launcherUpdateApplying}
              onClick={onApplyLauncherUpdate}
              className="nexus-play-glow px-4 py-1.5 rounded-xl text-xs font-semibold text-white flex items-center gap-1.5 disabled:opacity-40"
            >
              <Download className="w-3.5 h-3.5" />
              {launcherUpdateApplying
                ? tr('Atualizando...', 'Updating...')
                : tr(`Atualizar para ${launcherUpdate.latest_version}`, `Update to ${launcherUpdate.latest_version}`)}
            </button>
          )}
        </div>
      </div>

      {/* Resumo Instalado vs Mais Recente */}
      <div className="nexus-panel rounded-2xl p-5 flex flex-wrap items-center justify-between gap-4">
        <div className="space-y-1">
          <div className="flex flex-wrap items-center gap-2.5">
            <h2 className="text-xl font-bold text-[#F4F4F5]">
              {tr('Central de Atualizações do LARP', 'LARP Updates Center')}
            </h2>
            <StatusBadge tone={binaryMismatch ? 'warning' : 'purple'}>
              {tr('Instalado', 'Installed')}:{' '}
              {binaryMismatch
                ? tr('Executável difere do manifesto', 'Executable differs from manifest')
                : isUnknownInstalled ? tr('Não identificado', 'Not detected') : installedVer}
            </StatusBadge>
            {latestStable && !isUnknownInstalled && (
              <StatusBadge tone={hasNewerStable ? 'warning' : 'success'}>
                {hasNewerStable
                  ? `${tr('Nova versão disponível', 'New version available')}: ${latestStable.tag_name}`
                  : parseSemver(installedVer)?.pre
                    ? tr('Pré-lançamento instalado', 'Pre-release installed')
                    : tr('Atualizado com a última estável', 'Up to date with latest stable')}
              </StatusBadge>
            )}
          </div>
          <p className="text-xs text-[#A1A1AA]">
            {tr('Repositório ativo', 'Active repository')}: <code>{activeRepo}</code> ·{' '}
            {tr(
              `Verificação automática: ${snapshot.config.auto_check_updates ? 'ativa' : 'pausada'} · Canal: ${activeChannel === 'amd-fork' ? 'Fork larp-amd' : activeChannel === 'amd' ? 'AMD Oficial' : 'NVIDIA'} (GPU: ${snapshot.hardware.gpu.vendor}).`,
              `Auto-check: ${snapshot.config.auto_check_updates ? 'enabled' : 'paused'} · Channel: ${activeChannel === 'amd-fork' ? 'Fork larp-amd' : activeChannel === 'amd' ? 'Official AMD' : 'NVIDIA'} (GPU: ${snapshot.hardware.gpu.vendor}).`,
            )}
            {snapshot.larp_validation.build_info?.shader_cache_impact && (
              <div className="text-[11px] text-[#A78BFA] mt-1">
                Shader Cache Impact: {snapshot.larp_validation.build_info.shader_cache_impact}
              </div>
            )}
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <div className="inline-flex flex-wrap items-center rounded-xl bg-[#191927] border border-white/10 p-0.5 text-xs font-semibold gap-0.5">
            {([
              { id: 'nvidia' as const, label: 'LarpCity (NVIDIA)' },
              { id: 'amd' as const, label: tr('LarpCity (AMD Oficial)', 'LarpCity (Official AMD)') },
              { id: 'amd-fork' as const, label: 'Fork larp-amd (iceboerg00)' },
            ]).map((opt) => {
              const selected = activeChannel === opt.id;
              return (
                <button
                  key={opt.id}
                  type="button"
                  disabled={checking || busyAction}
                  onClick={async () => {
                    if (selected) return;
                    try {
                      setBusyAction(true);
                      await api.switchLarpEdition(opt.id);
                      await onRefresh();
                      await onCheckUpdates(opt.id);
                    } catch (e) {
                      onToast('error', formatError(e));
                    } finally {
                      setBusyAction(false);
                    }
                  }}
                  className={`px-2.5 py-1.5 rounded-lg transition-colors cursor-pointer disabled:opacity-40 ${
                    selected
                      ? opt.id === 'amd'
                        ? 'bg-rose-500/25 text-rose-200 border border-rose-500/40'
                        : opt.id === 'amd-fork'
                        ? 'bg-amber-500/25 text-amber-200 border border-amber-500/40'
                        : 'bg-emerald-500/20 text-emerald-200 border border-emerald-500/40'
                      : 'text-[#A1A1AA] hover:text-white'
                  }`}
                >
                  {opt.label}
                </button>
              );
            })}
          </div>
          <button
            type="button"
            onClick={() => setShowPrereleases((v) => !v)}
            className={`px-3 py-2 rounded-xl text-xs border flex items-center gap-1.5 ${
              showPrereleases
                ? 'bg-[#8B5CF6]/20 border-[#8B5CF6] text-white'
                : 'bg-[#191927] border-white/10 text-[#A1A1AA]'
            }`}
          >
            <Filter className="w-3.5 h-3.5" /> {tr('Pré-lançamentos', 'Pre-releases')}
          </button>
          <button
            type="button"
            onClick={() => setShowIncompatible((v) => !v)}
            className={`px-3 py-2 rounded-xl text-xs border flex items-center gap-1.5 ${
              showIncompatible
                ? 'bg-[#8B5CF6]/20 border-[#8B5CF6] text-white'
                : 'bg-[#191927] border-white/10 text-[#A1A1AA]'
            }`}
          >
            <Filter className="w-3.5 h-3.5" />{' '}
            {isAnyAmdChannel
              ? tr('Mostrar NVIDIA/Linux', 'Show NVIDIA/Linux')
              : tr('Mostrar AMD/Linux', 'Show AMD/Linux')}
          </button>
          <button
            type="button"
            disabled={checking || busyAction}
            onClick={handleCheckAll}
            className="px-4 py-2 rounded-xl text-xs font-semibold bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1.5 disabled:opacity-40"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${checking ? 'animate-spin' : ''}`} />
            {tr('Verificar GitHub', 'Check GitHub')}
          </button>
          <button
            type="button"
            disabled={busyAction || snapshot.running_status.running || !snapshot.config.larp_dir.trim()}
            onClick={() => setUninstallOpen(true)}
            className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-rose-500/15 border border-rose-500/35 hover:bg-rose-500/25 text-rose-200 flex items-center gap-1.5 disabled:opacity-40"
          >
            <Trash2 className="w-3.5 h-3.5" />
            {tr('Desinstalar / Limpar LARP', 'Uninstall / Clean LARP')}
          </button>
        </div>
      </div>

      {updateState.error && (
        <div className="rounded-xl border border-[#FBBF24]/40 bg-[#FBBF24]/10 px-4 py-2.5 text-xs text-[#FDE68A]">
          {updateState.error}
        </div>
      )}

      {progress && (
        <div className="nexus-surface rounded-2xl p-4 space-y-2 border border-[#8B5CF6]/40">
          <div className="flex justify-between text-xs text-white font-semibold">
            <span>{progress.message}</span>
            <span>{progress.percent.toFixed(1)}%</span>
          </div>
          <div className="h-2 rounded-full bg-white/10 overflow-hidden">
            <div
              className="h-full bg-gradient-to-r from-[#8B5CF6] to-[#6366F1] transition-all duration-150"
              style={{ width: `${Math.max(4, progress.percent)}%` }}
            />
          </div>
        </div>
      )}

      {prepared && (
        <div className="rounded-2xl bg-[#34D399]/10 border border-[#34D399]/35 p-5 flex flex-wrap items-center justify-between gap-4">
          <div className="space-y-1">
            <div className="text-sm font-bold text-[#34D399] flex items-center gap-2">
              <ShieldCheck className="w-5 h-5" />
              {tr(
                `Pacote ${prepared.tag_name} (${prepared.asset_name}) pronto para aplicação manual`,
                `Package ${prepared.tag_name} (${prepared.asset_name}) ready to apply`,
              )}
            </div>
            <div className="text-xs font-mono text-[#D4D4D8]">
              SHA-256: {prepared.computed_sha256}{' '}
              {prepared.sha256_verified === true && tr('(✓ conferido)', '(✓ verified)')}
            </div>
          </div>
          <button
            type="button"
            disabled={busyAction || snapshot.running_status.running}
            onClick={handleApplyPrepared}
            className="nexus-play-glow px-5 py-2.5 rounded-xl text-xs font-bold text-white disabled:opacity-40"
          >
            {tr('Aplicar na pasta do LARP', 'Apply to LARP folder')}
          </button>
        </div>
      )}

      {/* Novas versões e versão atual */}
      {!checking && updateState.lastCheckedAt !== null && !updateState.error && releases.length === 0 && (
        <div className="nexus-panel rounded-2xl p-5 text-sm text-[#D4D4D8]" role="status">
          {tr('O repositório não retornou releases. A instalação local e os snapshots abaixo continuam disponíveis. Tente Verificar GitHub novamente mais tarde.', 'The repository returned no releases. Your local installation and snapshots below remain available. Try Check GitHub again later.')}
        </div>
      )}
      <div className="space-y-4">
        {newerOrInstalledReleases.map(renderReleaseCard)}
      </div>

      {/* Versões anteriores recolhíveis */}
      {olderReleases.length > 0 && (
        <div className="space-y-3">
          <button
            type="button"
            onClick={() => setShowOlder((v) => !v)}
            className="px-4 py-2 rounded-xl text-xs font-semibold bg-[#191927] border border-white/10 hover:border-white/25 text-[#D4D4D8] flex items-center gap-2"
          >
            {showOlder ? <ChevronUp className="w-4 h-4" /> : <ChevronDown className="w-4 h-4" />}
            {showOlder
              ? tr(`Ocultar versões anteriores (${olderReleases.length})`, `Hide older versions (${olderReleases.length})`)
              : tr(`Mostrar versões anteriores (${olderReleases.length})`, `Show older versions (${olderReleases.length})`)}
          </button>
          {showOlder && <div className="space-y-4">{olderReleases.map(renderReleaseCard)}</div>}
        </div>
      )}

      {/* Rollbacks */}
      <div className="nexus-surface rounded-2xl p-5 space-y-3">
        <div className="text-sm font-bold text-white flex items-center gap-2">
          <RotateCcw className="w-4 h-4 text-[#A78BFA]" />
          {tr(`Snapshots de Rollback Disponíveis (${rollbacks.length})`, `Available Rollback Snapshots (${rollbacks.length})`)}
        </div>
        {rollbacks.length === 0 ? (
          <div className="text-xs text-[#A1A1AA]">
            {tr(
              'Nenhum rollback criado ainda (um snapshot é gerado automaticamente antes de aplicar qualquer atualização).',
              'No rollback created yet (a snapshot is generated automatically before applying any update).',
            )}
          </div>
        ) : (
          <div className="space-y-2">
            {rollbacks.map((rb) => (
              <div
                key={rb.id}
                className="bg-[#09090F] border border-white/10 rounded-xl p-3 flex items-center justify-between gap-3 text-xs"
              >
                <div>
                  <div className="font-semibold text-white flex items-center gap-2">
                    <CheckCircle2 className="w-3.5 h-3.5 text-[#34D399]" /> {rb.id}
                  </div>
                  <div className="text-[#A1A1AA]">
                    {tr('Versão anterior', 'Previous version')}: {rb.previous_version} ·{' '}
                    {new Date(rb.created_at).toLocaleString(lang === 'en-US' ? 'en-US' : 'pt-BR')}
                  </div>
                </div>
                <button
                  type="button"
                  disabled={busyAction || snapshot.running_status.running}
                  onClick={() =>
                    onAskModal({
                      title: tr(`Restaurar versão ${rb.previous_version}?`, `Restore version ${rb.previous_version}?`),
                      body: tr(
                        'Restaura bin\\ e scripts deste snapshot em segundo plano preservando seus saves e caches.',
                        'Restores bin\\ and scripts from this snapshot in the background preserving saves and caches.',
                      ),
                      onConfirm: async () => {
                        setBusyAction(true);
                        try {
                          await api.restoreRollback(rb.id);
                          await onRefresh();
                          await Promise.all([refreshRollbacks(), onCheckUpdates()]);
                          onToast('success', tr('Rollback restaurado.', 'Rollback restored.'));
                        } finally {
                          setBusyAction(false);
                        }
                      },
                    })
                  }
                  className="px-3 py-1.5 rounded-lg bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white disabled:opacity-40"
                >
                  {tr('Restaurar', 'Restore')}
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Modal: Desinstalar / Instalação Limpa do LARP */}
      <Modal
        open={uninstallOpen}
        onClose={() => !busyAction && setUninstallOpen(false)}
        title={tr('Desinstalar / Instalação Limpa do LARP', 'Uninstall / Clean Install LARP')}
        footer={
          <button
            type="button"
            disabled={busyAction}
            onClick={() => setUninstallOpen(false)}
            className="px-4 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 text-[#D4D4D8] hover:text-white"
          >
            {tr('Fechar', 'Close')}
          </button>
        }
      >
        <div className="space-y-3 text-xs">
          <div className="rounded-xl bg-emerald-500/10 border border-emerald-500/35 px-3.5 py-2.5 text-emerald-200">
            {tr(
              'Seus saves nunca são apagados: em qualquer modo abaixo, o launcher cria um backup automático em backups\\ antes de remover arquivos.',
              'Your saves are never deleted: all modes create an automatic save backup under backups\\ before removing files.',
            )}
          </div>

          {([
            {
              mode: 'binaries_only' as const,
              title: tr(
                '1. Desinstalar apenas o LARP (Trocar NVIDIA ↔ AMD)',
                '1. Uninstall LARP Binaries Only (Switch NVIDIA ↔ AMD)',
              ),
              desc: tr(
                'Remove somente bin\\, scripts e logs antigos dentro de larp\\. Preserva 100% os seus saves, caches de shaders e configurações gráficas — ideal se baixou a edição errada ou quer instalar uma versão do zero.',
                'Removes only bin\\, scripts, and logs in larp\\. Preserves saves, shader caches, and INIs.',
              ),
              tone: 'border-white/15 hover:border-[#8B5CF6]',
            },
            {
              mode: 'binaries_and_cache' as const,
              title: tr(
                '2. Desinstalar LARP + Zerar Shaders & Pipelines',
                '2. Uninstall LARP + Wipe Shaders & Pipelines',
              ),
              desc: tr(
                'Remove os binários do LARP e limpa cache\\ (shaders DXIL, blobs PSO e DirectStorage) para recompilar tudo do zero sem lixo antigo. Mantém saves e settings.ini.',
                'Removes LARP binaries and wipes cache\\ (DXIL, PSO blobs, DirectStorage) to recompile shaders from scratch while keeping saves and INIs.',
              ),
              tone: 'border-amber-400/35 hover:border-amber-400',
            },
            {
              mode: 'full_reset' as const,
              title: tr(
                '3. Reset Total (Binários + Shaders + INIs)',
                '3. Full Environment Reset (Binaries + Shaders + INIs)',
              ),
              desc: tr(
                'Remove binários, cache completo e os arquivos .ini de vídeo/controle (settings.ini, menu_style.ini, controls.ini). Cria backup prévio e preserva seus saves em storage\\.',
                'Removes binaries, caches, and video/control INIs while backing up and preserving storage\\ saves.',
              ),
              tone: 'border-rose-500/40 hover:border-rose-400',
            },
          ]).map((opt) => (
            <button
              key={opt.mode}
              type="button"
              disabled={busyAction || snapshot.running_status.running}
              onClick={async () => {
                try {
                  setBusyAction(true);
                  const res = await api.uninstallLarp(opt.mode);
                  setPrepared(null);
                  await onRefresh();
                  await Promise.all([refreshRollbacks(), onCheckUpdates()]);
                  setUninstallOpen(false);
                  onToast(
                    'success',
                    tr(
                      `LARP limpo (${res.removed_items} itens · ${formatBytes(res.freed_bytes)} liberados${res.backup_id ? ` · Backup: ${res.backup_id}` : ''}). Escolha a nova versão para instalar.`,
                      `LARP cleaned (${res.removed_items} items · ${formatBytes(res.freed_bytes)} freed${res.backup_id ? ` · Backup: ${res.backup_id}` : ''}).`,
                    ),
                  );
                } catch (e) {
                  onToast('error', formatError(e));
                } finally {
                  setBusyAction(false);
                }
              }}
              className={`w-full text-left rounded-xl bg-[#09090F] border ${opt.tone} p-3.5 space-y-1 transition-colors disabled:opacity-40 cursor-pointer`}
            >
              <div className="font-bold text-white">{opt.title}</div>
              <p className="text-[#A1A1AA] leading-relaxed">{opt.desc}</p>
            </button>
          ))}
        </div>
      </Modal>
    </div>
  );
}
