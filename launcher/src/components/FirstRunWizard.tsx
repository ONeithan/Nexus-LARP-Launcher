import { useEffect, useMemo, useRef, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import {
  CheckCircle2,
  Download,
  FolderCheck,
  FolderOpen,
  HardDrive,
  RefreshCw,
  Rocket,
  ShieldCheck,
  Sparkles,
} from 'lucide-react';
import { Modal } from './Modal';
import { StatusBadge } from './ui/StatusBadge';
import { useI18n } from '../i18n';
import { api, formatBytes, formatError } from '../lib/tauri';
import { compareSemver } from '../lib/version';
import type {
  AppSnapshot,
  LarpEditionChannel,
  ReleaseAssetInfo,
  ReleaseInfo,
  UpdateMonitorState,
  UpdateProgressEvent,
} from '../types/api';

interface FirstRunWizardProps {
  open: boolean;
  snapshot: AppSnapshot;
  updateState: UpdateMonitorState;
  onRefresh: () => Promise<void>;
  onCheckUpdates: (edition?: LarpEditionChannel) => Promise<void>;
  onClose: () => void;
  onGoManualSettings: () => void;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
}

function suggestNexusRootFromGameDir(gameDir: string): string {
  const cleaned = gameDir.trim().replace(/[\\/]+$/, '');
  const driveMatch = /^([A-Za-z]:)/.exec(cleaned);
  if (driveMatch) {
    return `${driveMatch[1]}\\Nexus-LARP`;
  }
  return cleaned ? `${cleaned}\\Nexus-LARP` : '';
}

function normalizeNexusRootDisplay(raw: string): string {
  const cleaned = raw.trim().replace(/[\\/]+$/, '');
  if (!cleaned) return '';
  if (/nexus-larp$/i.test(cleaned)) return cleaned;
  return `${cleaned}\\Nexus-LARP`;
}

function inferNexusRootFromLarpDir(larpDir: string): string {
  const cleaned = larpDir.trim().replace(/[\\/]+$/, '');
  const match = /^(.*)[\\/]larp$/i.exec(cleaned);
  if (match && /nexus-larp$/i.test(match[1])) {
    return match[1];
  }
  return '';
}

export function FirstRunWizard({
  open,
  snapshot,
  updateState,
  onRefresh,
  onCheckUpdates,
  onClose,
  onGoManualSettings,
  onToast,
}: FirstRunWizardProps) {
  const { tr } = useI18n();
  const inferredRoot = inferNexusRootFromLarpDir(snapshot.config.larp_dir);
  const [step, setStep] = useState<1 | 2>(1);
  const [gameDir, setGameDir] = useState(snapshot.config.game_dir || '');
  const [workspaceRoot, setWorkspaceRoot] = useState(
    inferredRoot ||
      (snapshot.config.game_dir ? suggestNexusRootFromGameDir(snapshot.config.game_dir) : ''),
  );
  const [includePrereleases, setIncludePrereleases] = useState(
    snapshot.hardware.gpu.vendor !== 'NVIDIA',
  );
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<UpdateProgressEvent | null>(null);
  const [installedNow, setInstalledNow] = useState(false);
  const prevOpenRef = useRef(false);

  useEffect(() => {
    const justOpened = open && !prevOpenRef.current;
    prevOpenRef.current = open;
    if (!open) return;
    if (justOpened) {
      const readyForStep2 =
        Boolean(snapshot.config.larp_dir.trim()) &&
        Boolean(snapshot.config.game_dir.trim()) &&
        !snapshot.larp_validation.larp_exe_exists;
      setStep(readyForStep2 ? 2 : 1);
    }
    if (snapshot.config.game_dir && !gameDir) {
      setGameDir(snapshot.config.game_dir);
    }
    const curInferred = inferNexusRootFromLarpDir(snapshot.config.larp_dir);
    if (curInferred && !workspaceRoot) {
      setWorkspaceRoot(curInferred);
    } else if (snapshot.config.game_dir && !workspaceRoot) {
      setWorkspaceRoot(suggestNexusRootFromGameDir(snapshot.config.game_dir));
    }
    setInstalledNow(snapshot.larp_validation.larp_exe_exists);
  }, [open, snapshot.config.larp_dir, snapshot.config.game_dir, snapshot.larp_validation.larp_exe_exists]);

  useEffect(() => {
    if (!open) return;
    const unlistenPromise = listen<UpdateProgressEvent>('update-progress', (ev) => {
      setProgress(ev.payload);
    });
    return () => {
      unlistenPromise.then((u) => u());
    };
  }, [open]);

  const previewRoot = normalizeNexusRootDisplay(workspaceRoot);

  const wizardEdition: LarpEditionChannel =
    snapshot.config.larp_edition === 'amd-fork'
      ? 'amd-fork'
      : snapshot.config.larp_edition === 'amd'
      ? 'amd'
      : snapshot.config.larp_edition === 'nvidia'
      ? 'nvidia'
      : snapshot.hardware.gpu.vendor === 'AMD'
      ? 'amd'
      : 'nvidia';
  const isWizardAmd = wizardEdition === 'amd' || wizardEdition === 'amd-fork';

  const installableReleases = useMemo(() => {
    return [...updateState.releases]
      .filter((r) => (includePrereleases || isWizardAmd ? true : !r.prerelease))
      .sort((a, b) => compareSemver(b.tag_name, a.tag_name))
      .map((r) => {
        const compatFull = r.assets.filter(
          (a) => a.package_kind === 'FULL' && a.compatible_with_host,
        );
        const fallbackFull = r.assets.filter(
          (a) => a.package_kind === 'FULL' && a.platform === 'Windows',
        );
        return {
          release: r,
          assets:
            compatFull.length > 0
              ? compatFull
              : includePrereleases || isWizardAmd
              ? fallbackFull
              : [],
        };
      })
      .filter((item) => item.assets.length > 0)
      .slice(0, 6);
  }, [updateState.releases, includePrereleases, isWizardAmd]);

  async function handlePickGameDir() {
    const dir = await api.pickDirectory(
      tr('Selecionar pasta do jogo (onde fica game_scarlett_master.exe)', 'Select game folder (containing game_scarlett_master.exe)'),
    );
    if (!dir) return;
    setGameDir(dir);
    if (!workspaceRoot.trim()) {
      setWorkspaceRoot(suggestNexusRootFromGameDir(dir));
    }
  }

  async function handlePickWorkspaceRoot() {
    const dir = await api.pickDirectory(
      tr('Escolher onde criar a pasta Nexus-LARP (recomendado no mesmo disco do jogo)', 'Choose where to create Nexus-LARP folder (same drive as game recommended)'),
    );
    if (!dir) return;
    setWorkspaceRoot(normalizeNexusRootDisplay(dir));
  }

  async function handleCreateWorkspace() {
    if (!gameDir.trim()) {
      onToast(
        'error',
        tr('Selecione primeiro a pasta do jogo.', 'Select the game folder first.'),
      );
      return;
    }
    if (!previewRoot) {
      onToast(
        'error',
        tr('Escolha onde criar a pasta Nexus-LARP.', 'Choose where to create the Nexus-LARP folder.'),
      );
      return;
    }
    try {
      setBusy(true);
      await api.setupNexusWorkspace(gameDir.trim(), previewRoot);
      await onRefresh();
      onCheckUpdates().catch(() => {});
      onToast(
        'success',
        tr(
          `Pasta Nexus-LARP pronta em ${previewRoot}! Agora escolha qual versão do LARP baixar.`,
          `Nexus-LARP folder ready at ${previewRoot}! Now pick which LARP version to install.`,
        ),
      );
      setStep(2);
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleInstallRelease(rel: ReleaseInfo, asset: ReleaseAssetInfo) {
    try {
      setBusy(true);
      setProgress({
        stage: 'downloading',
        downloaded_bytes: 0,
        total_bytes: asset.size,
        percent: 0,
        message: tr(`Baixando ${asset.name}...`, `Downloading ${asset.name}...`),
      });
      const prepared = await api.downloadPrepareUpdate(rel.tag_name, asset);
      await api.applyPreparedUpdate(prepared.extracted_dir, rel.tag_name);
      await onRefresh();
      setInstalledNow(true);
      setProgress(null);
      onToast(
        'success',
        tr(
          `LARP ${rel.tag_name} instalado em ${snapshot.config.larp_dir || previewRoot + '\\larp'}!`,
          `LARP ${rel.tag_name} installed into ${snapshot.config.larp_dir || previewRoot + '\\larp'}!`,
        ),
      );
    } catch (e) {
      setProgress(null);
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Modal
      open={open}
      onClose={busy ? () => {} : onClose}
      title={tr(
        'Configuração Inicial — Estrutura Nexus-LARP',
        'First-Time Setup — Nexus-LARP Workspace',
      )}
      maxWidthClass="max-w-2xl"
      footer={
        step === 1 ? (
          <>
            <button
              type="button"
              disabled={busy}
              onClick={onGoManualSettings}
              className="px-4 py-2 rounded-xl text-xs text-[#A1A1AA] hover:text-white hover:bg-white/5 mr-auto"
            >
              {tr('Já tenho LARP instalado (configurar manual)', 'I already have LARP (manual setup)')}
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={onClose}
              className="px-4 py-2 rounded-xl text-xs text-[#A1A1AA] hover:text-white hover:bg-white/5"
            >
              {tr('Agora não', 'Not now')}
            </button>
            <button
              type="button"
              disabled={busy || !gameDir.trim() || !previewRoot}
              onClick={handleCreateWorkspace}
              className="nexus-play-glow px-5 py-2.5 rounded-xl text-xs font-bold text-white disabled:opacity-40 flex items-center gap-2"
            >
              <FolderCheck className="w-4 h-4" />
              {busy
                ? tr('Criando pastas...', 'Creating folders...')
                : tr('Criar pasta Nexus-LARP e continuar', 'Create Nexus-LARP folder & continue')}
            </button>
          </>
        ) : (
          <>
            <button
              type="button"
              disabled={busy}
              onClick={() => setStep(1)}
              className="px-4 py-2 rounded-xl text-xs text-[#A1A1AA] hover:text-white hover:bg-white/5 mr-auto"
            >
              ← {tr('Voltar', 'Back')}
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={onClose}
              className="nexus-play-glow px-5 py-2.5 rounded-xl text-xs font-bold text-white flex items-center gap-2"
            >
              <Rocket className="w-4 h-4" />
              {installedNow
                ? tr('Concluir e Abrir Launcher', 'Finish & Open Launcher')
                : tr('Pular e fazer depois em Atualizações', 'Skip (install later in Updates)')}
            </button>
          </>
        )
      }
    >
      {step === 1 ? (
        <div className="space-y-4">
          <p className="text-xs text-[#D4D4D8] leading-relaxed">
            {tr(
              'O Nexus cria tudo organizado em uma única pasta `Nexus-LARP`: a versão do LARP fica separada dos seus saves, caches de shaders e backups — assim você pode atualizar ou testar versões antigas/novas sem nunca perder nada.',
              'Nexus organizes everything inside one clean `Nexus-LARP` folder: the LARP binaries stay separate from saves, shader caches, and backups — so upgrading or switching LARP versions never touches your saves.',
            )}
          </p>

          <div className="space-y-3">
            <div>
              <label className="block text-xs font-semibold text-[#A1A1AA] mb-1">
                1. {tr('Pasta do Jogo (`game_scarlett_master.exe`)', 'Game Folder (`game_scarlett_master.exe`)')}
              </label>
              <div className="flex gap-2">
                <input
                  value={gameDir}
                  onChange={(e) => {
                    const v = e.target.value;
                    setGameDir(v);
                    if (!workspaceRoot.trim()) setWorkspaceRoot(suggestNexusRootFromGameDir(v));
                  }}
                  placeholder={tr('Ex.: D:\\Jogos\\PastaDoJogo (mesmo SSD/NVMe)', 'e.g. D:\\Games\\GameFolder (fast SSD/NVMe)')}
                  className="flex-1 bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-xs text-white font-mono"
                />
                <button
                  type="button"
                  onClick={handlePickGameDir}
                  className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1.5 shrink-0"
                >
                  <FolderOpen className="w-4 h-4" />
                  {tr('Escolher', 'Browse')}
                </button>
              </div>
            </div>

            <div>
              <label className="block text-xs font-semibold text-[#A1A1AA] mb-1">
                2. {tr('Pasta unificada `Nexus-LARP` (mesmo HD/SSD do jogo)', 'Unified `Nexus-LARP` folder (same drive as game)')}
              </label>
              <div className="flex gap-2">
                <input
                  value={workspaceRoot}
                  onChange={(e) => setWorkspaceRoot(e.target.value)}
                  placeholder={tr('Ex.: D:\\Nexus-LARP (no mesmo disco do jogo)', 'e.g. D:\\Nexus-LARP (on the same SSD as your game)')}
                  className="flex-1 bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-xs text-white font-mono"
                />
                <button
                  type="button"
                  onClick={handlePickWorkspaceRoot}
                  className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1.5 shrink-0"
                >
                  <HardDrive className="w-4 h-4" />
                  {tr('Escolher disco/pasta', 'Pick drive/folder')}
                </button>
              </div>
              {inferredRoot && inferredRoot.toLowerCase() === previewRoot.toLowerCase() && (
                <div className="mt-1.5 text-[11px] text-[#34D399] flex items-center gap-1.5">
                  <CheckCircle2 className="w-3.5 h-3.5 shrink-0" />
                  {tr(
                    `Estrutura Nexus-LARP já pronta em ${previewRoot} — só falta selecionar a pasta do jogo acima.`,
                    `Nexus-LARP workspace ready at ${previewRoot} — just select your game folder above.`,
                  )}
                </div>
              )}
            </div>
          </div>

          <div className="rounded-xl bg-[#09090F] border border-white/10 p-3.5 space-y-1.5 text-xs">
            <div className="font-semibold text-[#A78BFA] flex items-center gap-1.5">
              <Sparkles className="w-3.5 h-3.5" />
              {tr('Pastas que serão criadas automaticamente:', 'Subfolders created automatically:')}
            </div>
            <div className="font-mono text-[11px] text-[#D4D4D8] space-y-1">
              <div>📁 {previewRoot || '<Disco>\\Nexus-LARP'}\\<strong className="text-white">larp</strong> — {tr('Binários da versão escolhida (LARP)', 'Selected LARP binaries')}</div>
              <div>📁 {previewRoot || '<Disco>\\Nexus-LARP'}\\<strong className="text-[#34D399]">data</strong> — {tr('Saves e settings.ini persistentes (intocáveis)', 'Persistent saves & settings.ini')}</div>
              <div>📁 {previewRoot || '<Disco>\\Nexus-LARP'}\\<strong className="text-[#38BDF8]">cache</strong> — {tr('Shaders/pipelines (isolados por versão)', 'Shaders/pipelines (version-isolated)')}</div>
              <div>📁 {previewRoot || '<Disco>\\Nexus-LARP'}\\<strong className="text-[#FBBF24]">backups</strong> — {tr('Backups automáticos dos saves', 'Automatic versioned save backups')}</div>
            </div>
          </div>
        </div>
      ) : (
        <div className="space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="space-y-0.5">
              <div className="text-xs font-semibold text-[#F4F4F5] flex items-center gap-2">
                {installedNow ? (
                  <>
                    <CheckCircle2 className="w-4 h-4 text-[#34D399]" />
                    {tr(
                      `LARP instalado: ${snapshot.larp_validation.build_info?.version ?? 'pronto'}`,
                      `LARP installed: ${snapshot.larp_validation.build_info?.version ?? 'ready'}`,
                    )}
                  </>
                ) : (
                  tr(
                    `Escolha qual versão do LARP instalar em ${snapshot.config.larp_dir}`,
                    `Pick which LARP version to install into ${snapshot.config.larp_dir}`,
                  )
                )}
              </div>
              <div className="text-[11px] text-[#A1A1AA]">
                {tr(
                  `GPU detectada: ${snapshot.hardware.gpu.name} (${snapshot.hardware.gpu.vendor})`,
                  `Detected GPU: ${snapshot.hardware.gpu.name} (${snapshot.hardware.gpu.vendor})`,
                )}
              </div>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <div className="inline-flex items-center rounded-lg bg-[#191927] border border-white/10 p-0.5 text-[11px] font-semibold">
                {([
                  { id: 'nvidia' as const, label: 'NVIDIA' },
                  { id: 'amd' as const, label: 'AMD Oficial' },
                  { id: 'amd-fork' as const, label: 'Fork larp-amd' },
                ]).map((ed) => {
                  const selected = wizardEdition === ed.id;
                  return (
                    <button
                      key={ed.id}
                      type="button"
                      disabled={busy || updateState.checking}
                      onClick={async () => {
                        if (selected) return;
                        try {
                          setBusy(true);
                          await api.switchLarpEdition(ed.id);
                          await onRefresh();
                          await onCheckUpdates(ed.id);
                        } catch (e) {
                          onToast('error', formatError(e));
                        } finally {
                          setBusy(false);
                        }
                      }}
                      className={`px-2 py-1 rounded-md cursor-pointer disabled:opacity-40 ${
                        selected
                          ? ed.id === 'amd'
                            ? 'bg-rose-500/25 text-rose-200 border border-rose-500/40'
                            : ed.id === 'amd-fork'
                            ? 'bg-amber-500/25 text-amber-200 border border-amber-500/40'
                            : 'bg-emerald-500/20 text-emerald-200 border border-emerald-500/40'
                          : 'text-[#A1A1AA] hover:text-white'
                      }`}
                    >
                      {ed.label}
                    </button>
                  );
                })}
              </div>
              <button
                type="button"
                onClick={() => setIncludePrereleases((v) => !v)}
                className={`px-2.5 py-1.5 rounded-lg text-[11px] border ${
                  includePrereleases
                    ? 'bg-[#8B5CF6]/20 border-[#8B5CF6] text-white'
                    : 'bg-[#191927] border-white/10 text-[#A1A1AA]'
                }`}
              >
                {tr('Incluir AMD / Pré-releases', 'Include AMD / Pre-releases')}
              </button>
              <button
                type="button"
                disabled={busy || updateState.checking}
                onClick={() => onCheckUpdates()}
                className="px-2.5 py-1.5 rounded-lg text-[11px] bg-[#191927] border border-white/15 text-white flex items-center gap-1"
              >
                <RefreshCw className={`w-3 h-3 ${updateState.checking ? 'animate-spin' : ''}`} />
                {tr('Atualizar', 'Refresh')}
              </button>
            </div>
          </div>

          {progress && (
            <div className="rounded-xl bg-[#09090F] border border-[#8B5CF6]/45 p-3 space-y-1.5">
              <div className="flex justify-between text-xs text-white font-semibold">
                <span>{progress.message}</span>
                <span>{progress.percent.toFixed(1)}%</span>
              </div>
              <div className="h-2 rounded-full bg-white/10 overflow-hidden">
                <div
                  className="h-full bg-gradient-to-r from-[#8B5CF6] to-[#6366F1]"
                  style={{ width: `${Math.max(4, progress.percent)}%` }}
                />
              </div>
            </div>
          )}

          <div className="space-y-2 max-h-72 overflow-y-auto pr-1">
            {installableReleases.length === 0 ? (
              <div className="text-xs text-[#A1A1AA] py-6 text-center bg-[#09090F] rounded-xl border border-white/10">
                {updateState.checking
                  ? tr('Buscando versões oficiais do LARP no GitHub...', 'Fetching official LARP versions from GitHub...')
                  : tr('Clique em "Atualizar" acima para carregar as versões disponíveis no GitHub.', 'Click "Refresh" above to load available releases from GitHub.')}
              </div>
            ) : (
              installableReleases.map(({ release, assets }) => (
                <div
                  key={release.tag_name}
                  className="bg-[#09090F] border border-white/10 rounded-xl p-3 flex flex-wrap items-center justify-between gap-3"
                >
                  <div className="space-y-0.5 min-w-0">
                    <div className="flex items-center gap-2">
                      <span className="text-sm font-bold text-white">{release.tag_name}</span>
                      <StatusBadge tone={release.prerelease ? 'warning' : 'purple'}>
                        {release.prerelease ? tr('Pré-release', 'Pre-release') : tr('Estável', 'Stable')}
                      </StatusBadge>
                    </div>
                    <div className="text-[11px] text-[#A1A1AA]">
                      {assets[0].name} · {formatBytes(assets[0].size)} · {assets[0].gpu_channel}
                    </div>
                  </div>
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => handleInstallRelease(release, assets[0])}
                    className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#8B5CF6]/20 border border-[#8B5CF6]/50 hover:bg-[#8B5CF6]/35 text-white flex items-center gap-1.5 disabled:opacity-40"
                  >
                    {installedNow ? <ShieldCheck className="w-3.5 h-3.5" /> : <Download className="w-3.5 h-3.5" />}
                    {tr('Baixar e Instalar', 'Download & Install')}
                  </button>
                </div>
              ))
            )}
          </div>
        </div>
      )}
    </Modal>
  );
}
