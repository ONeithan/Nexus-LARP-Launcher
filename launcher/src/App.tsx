import { runtimeName } from './lib/runtimeName';
import { useCallback, useEffect, useRef, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { FirstRunWizard } from './components/FirstRunWizard';
import { GamePictureMode } from './components/GamePictureMode';
import { Modal } from './components/Modal';
import { Sidebar } from './components/Sidebar';
import { StorageMigrationModal } from './components/StorageMigrationModal';
import { TitleBar } from './components/TitleBar';
import { ToastContainer, type ToastMessage } from './components/Toast';
import { CURRENT_LAUNCHER_VERSION, WhatsNewModal } from './components/WhatsNewModal';
import { I18nProvider, type AppLang } from './i18n';
import { api, formatError } from './lib/tauri';
import { compareSemver, isNewerVersion } from './lib/version';
import { CachePage } from './pages/CachePage';
import { ControlsPage } from './pages/ControlsPage';
import { DiagnosticsPage } from './pages/DiagnosticsPage';
import { GraphicsPage } from './pages/GraphicsPage';
import { HomePage } from './pages/HomePage';
import { ModsPage } from './pages/ModsPage';
import { ProfilesPage } from './pages/ProfilesPage';
import { ProjectsPage } from './pages/ProjectsPage';
import { SavesPage } from './pages/SavesPage';
import { SettingsPage } from './pages/SettingsPage';
import { UpdatesPage } from './pages/UpdatesPage';
import type {
  AllIniSettings,
  AppSnapshot,
  BackgroundJobProgress,
  ControllersStatusReport,
  DiagnosticsReport,
  DiscordRpcStatus,
  GameExitedEvent,
  LarpEditionChannel,
  LauncherReleaseCheck,
  LauncherUpdateProgress,
  NavRoute,
  NvidiaShaderHeapStatus,
  SaveScanResult,
  UpdateMonitorState,
} from './types/api';

interface ConfirmState {
  open: boolean;
  title: string;
  body: string;
  onConfirm?: () => Promise<void>;
}

const ROUTES_ORDER: NavRoute[] = [
  'home',
  'graphics',
  'controls',
  'mods',
  'profiles',
  'saves',
  'cache',
  'updates',
  'diagnostics',
  'settings',
];

export default function App() {
  const [route, setRoute] = useState<NavRoute>('home');
  const [snapshot, setSnapshot] = useState<AppSnapshot | null>(null);
  const [ini, setIni] = useState<AllIniSettings | null>(null);
  const [nvHeap, setNvHeap] = useState<NvidiaShaderHeapStatus | null>(null);
  const [controllers, setControllers] = useState<ControllersStatusReport | null>(null);
  const [saves, setSaves] = useState<SaveScanResult | null>(null);
  const [diagnostics, setDiagnostics] = useState<DiagnosticsReport | null>(null);
  const [updateState, setUpdateState] = useState<UpdateMonitorState>({
    checking: false,
    lastCheckedAt: null,
    latestStable: null,
    availableUpdate: null,
    releases: [],
    error: null,
  });
  const [migrationOpen, setMigrationOpen] = useState(false);
  const [wizardOpen, setWizardOpen] = useState(false);
  const [wizardDismissed, setWizardDismissed] = useState(false);
  const [whatsNewOpen, setWhatsNewOpen] = useState(false);
  const whatsNewDismissedRef = useRef(false);
  const [prep, setPrep] = useState<[string, number, number] | null>(null);
  useEffect(() => {
    const subscription = listen<[string, number, number]>('launch-preparation', ({payload}) => {
      setPrep(payload[0] === 'done' ? null : payload);
    });
    return () => { void subscription.then(stop => stop()); };
  }, []);
  const [bgJob, setBgJob] = useState<BackgroundJobProgress | null>(null);

  useEffect(() => {
    if (!snapshot || wizardOpen || whatsNewDismissedRef.current) return;
    if (snapshot.config.last_seen_launcher_version !== CURRENT_LAUNCHER_VERSION) {
      setWhatsNewOpen(true);
    }
  }, [snapshot, wizardOpen]);

  const handleCloseWhatsNew = useCallback(() => {
    whatsNewDismissedRef.current = true;
    setWhatsNewOpen(false);
    api.markWhatsNewSeen(CURRENT_LAUNCHER_VERSION).then(setSnapshot).catch(() => {});
  }, []);
  const [discordStatus, setDiscordStatus] = useState<DiscordRpcStatus | null>(null);
  const [launcherUpdate, setLauncherUpdate] = useState<LauncherReleaseCheck | null>(null);
  const [launcherUpdateProgress, setLauncherUpdateProgress] = useState<LauncherUpdateProgress | null>(null);
  const [launcherUpdateApplying, setLauncherUpdateApplying] = useState(false);
  const autoUpdateTriedRef = useRef<string | null>(null);

  const [toasts, setToasts] = useState<ToastMessage[]>([]);
  const [modal, setModal] = useState<ConfirmState>({ open: false, title: '', body: '' });
  const [modalBusy, setModalBusy] = useState(false);
  const lastFingerprintRef = useRef<string | null>(null);
  const notifiedTagRef = useRef<string | null>(null);
  const installedVerRef = useRef<string>('');
  const langRef = useRef<string>('pt-BR');
  const lastCheckAtRef = useRef<number>(0);

  const pushToast = useCallback((kind: 'success' | 'error' | 'info', text: string) => {
    const id = Date.now() + Math.random();
    setToasts((prev) => [...prev.slice(-3), { id, kind, text }]);
    setTimeout(() => {
      setToasts((prev) => prev.filter((t) => t.id !== id));
    }, 5500);
  }, []);

  const refreshAll = useCallback(async () => {
    try {
      const snap = await api.getAppState();
      setSnapshot(snap);
      installedVerRef.current = snap.larp_validation.build_info?.version ?? '';
      langRef.current = snap.config.language;
      const [iniData, heap, savesData, diagData, ctrlData, rpcData] = await Promise.all([
        api.readAllIniSettings().catch(() => null),
        api.queryNvHeap().catch(() => null),
        api.scanSaves().catch(() => null),
        api.analyzeLogs().catch(() => null),
        api.getControllersStatus().catch(() => null),
        api.getDiscordRpcStatus().catch(() => null),
      ]);
      if (iniData) setIni(iniData);
      setNvHeap(heap);
      if (savesData) setSaves(savesData);
      if (diagData) setDiagnostics(diagData);
      if (ctrlData) setControllers(ctrlData);
      if (rpcData) setDiscordStatus(rpcData);
    } catch (e) {
      pushToast('error', formatError(e));
    }
  }, [pushToast]);

  const checkForUpdates = useCallback(
    async (silent = true, editionOverride?: LarpEditionChannel, forceRefresh = false) => {
      setUpdateState((prev) => ({ ...prev, checking: true, error: null }));
      try {
        const rels = await api.fetchReleases(editionOverride, forceRefresh);
        const stableCandidates = rels
          .filter((r) => !r.prerelease && r.assets.some((a) => a.compatible_with_host))
          .sort((a, b) => compareSemver(b.tag_name, a.tag_name));
        const latestStable = stableCandidates[0] ?? null;
        const curVer = installedVerRef.current;
        const availableUpdate =
          latestStable && isNewerVersion(latestStable.tag_name, curVer)
            ? latestStable
            : null;
        const now = Date.now();
        lastCheckAtRef.current = now;
        setUpdateState({
          checking: false,
          lastCheckedAt: now,
          latestStable,
          availableUpdate,
          releases: rels,
          error: null,
        });
        if (availableUpdate && notifiedTagRef.current !== availableUpdate.tag_name) {
          notifiedTagRef.current = availableUpdate.tag_name;
          const isEnglish = langRef.current === 'en-US';
          pushToast(
            'info',
            isEnglish
              ? `New LARP update available: ${availableUpdate.tag_name}`
              : `Nova atualização do LARP disponível: ${availableUpdate.tag_name}`,
          );
        }
      } catch (e) {
        const msg = formatError(e);
        setUpdateState((prev) => ({ ...prev, checking: false, error: msg }));
        if (!silent) {
          pushToast('error', msg);
        }
      }
    },
    [pushToast],
  );

  useEffect(() => {
    refreshAll().then(() => checkForUpdates(true));

    const unlisten = listen<GameExitedEvent>('game-exited', (ev) => {
      const code = ev.payload.exit_code;
      const en = langRef.current === 'en-US';
      const bakNote = ev.payload.post_exit_backup_id
        ? en
          ? ` Post-session backup: ${ev.payload.post_exit_backup_id}.`
          : ` Backup pós-sessão: ${ev.payload.post_exit_backup_id}.`
        : '';
      pushToast(
        code === 0 ? 'info' : 'error',
        en
          ? `Session ended (${ev.payload.duration_seconds}s, exit code ${code ?? '—'}).${bakNote}`
          : `Sessão encerrada (${ev.payload.duration_seconds}s, código ${code ?? '—'}).${bakNote}`,
      );
      refreshAll();
    });

    const unlistenBg = listen<BackgroundJobProgress>('background-job-progress', (ev) => {
      setBgJob(ev.payload);
      if (ev.payload.done) {
        setTimeout(() => {
          setBgJob((cur) => (cur?.job_id === ev.payload.job_id && cur?.done ? null : cur));
        }, 4200);
      }
    });

    const unlistenLauncherUp = listen<LauncherUpdateProgress>('launcher-update-progress', (ev) => {
      setLauncherUpdateProgress(ev.payload);
    });

    const refreshControllersOnly = () => {
      api.getControllersStatus().then(setControllers).catch(() => {});
    };
    window.addEventListener('gamepadconnected', refreshControllersOnly);
    window.addEventListener('gamepaddisconnected', refreshControllersOnly);
    window.addEventListener('focus', refreshControllersOnly);

    const timer = setInterval(() => {
      api
        .getRunningStatus()
        .then((rs) => {
          setSnapshot((prev) => (prev ? { ...prev, running_status: rs } : prev));
          if (!rs.running && !document.hidden) refreshControllersOnly();
        })
        .catch(() => {});
    }, 3500);

    return () => {
      unlisten.then((u) => u());
      unlistenBg.then((u) => u());
      unlistenLauncherUp.then((u) => u());
      window.removeEventListener('gamepadconnected', refreshControllersOnly);
      window.removeEventListener('gamepaddisconnected', refreshControllersOnly);
      window.removeEventListener('focus', refreshControllersOnly);
      clearInterval(timer);
    };
  }, [refreshAll, checkForUpdates, pushToast]);

  const applyLauncherUpdateNow = useCallback(
    async (silent = false) => {
      if (launcherUpdateApplying) return;
      try {
        setLauncherUpdateApplying(true);
        pushToast(
          'info',
          langRef.current === 'en-US'
            ? 'Updating Nexus LARP Launcher from GitHub...'
            : 'Atualizando Nexus LARP Launcher pelo GitHub...',
        );
        await api.applyLauncherUpdate();
      } catch (e) {
        setLauncherUpdateProgress(null);
        setLauncherUpdateApplying(false);
        if (!silent) {
          pushToast('error', formatError(e));
        }
      }
    },
    [launcherUpdateApplying, pushToast],
  );

  const checkLauncherUpdateNow = useCallback(
    async (silent = true, forceRefresh = false) => {
      try {
        const res = await api.checkLauncherUpdate(forceRefresh);
        setLauncherUpdate(res);
        const shouldPrompt =
          res.update_available &&
          !snapshot?.running_status.running &&
          (!silent || (snapshot?.config.auto_update_launcher && autoUpdateTriedRef.current !== res.latest_version));
        if (shouldPrompt) {
          autoUpdateTriedRef.current = res.latest_version;
          const isEn = langRef.current === 'en-US';
          setModal({
            open: true,
            title: isEn
              ? `Launcher Update Available (${res.latest_version})`
              : `Nova atualização do Launcher disponível (${res.latest_version})`,
            body: isEn
              ? `A new version of Nexus LARP Launcher (${res.latest_version}) was found on GitHub. Would you like to download and restart now to update, or stay on v${res.current_version} for now?`
              : `Uma nova versão do Nexus LARP Launcher (${res.latest_version}) foi encontrada no GitHub. Deseja baixar e reiniciar agora para atualizar ou continuar na v${res.current_version}?`,
            onConfirm: async () => {
              await applyLauncherUpdateNow(false);
            },
          });
        } else if (!silent && !res.update_available) {
          pushToast(
            'success',
            langRef.current === 'en-US'
              ? `Launcher is up to date (v${res.current_version}).`
              : `Launcher já atualizado (v${res.current_version}).`,
          );
        }
      } catch (e) {
        if (!silent) {
          pushToast('error', formatError(e));
        }
      }
    },
    [snapshot?.config.auto_update_launcher, snapshot?.running_status.running, applyLauncherUpdateNow, pushToast],
  );

  useEffect(() => {
    const bootTimer = window.setTimeout(() => {
      checkLauncherUpdateNow(true, false);
    }, 3000);
    const interval = window.setInterval(() => {
      checkLauncherUpdateNow(true, false);
    }, 3_600_000);
    return () => {
      clearTimeout(bootTimer);
      clearInterval(interval);
    };
  }, [checkLauncherUpdateNow]);

  // Monitoramento saudável de atualizações (a cada 60 min com cache em disco/ETag — sem flood no foco de janela)
  useEffect(() => {
    if (!snapshot?.config.auto_check_updates) return;
    const intervalId = window.setInterval(() => {
      checkForUpdates(true, undefined, false);
    }, 3_600_000);
    return () => {
      clearInterval(intervalId);
    };
  }, [snapshot?.config.auto_check_updates, checkForUpdates]);

  // Recalcula disponibilidade imediatamente sempre que a versão instalada mudar
  useEffect(() => {
    const installed = snapshot?.larp_validation.build_info?.version ?? '';
    installedVerRef.current = installed;
    const needsSetup =
      !snapshot?.config.initial_setup_completed &&
      (!snapshot?.config.larp_dir.trim() ||
        (!snapshot?.config.game_dir.trim() && !snapshot?.larp_validation.larp_exe_exists));
    if (snapshot && needsSetup && !wizardDismissed) {
      setWizardOpen(true);
    }
    setUpdateState((prev) => {
      if (!prev.latestStable) return prev;
      const nextAvail = isNewerVersion(prev.latestStable.tag_name, installed)
        ? prev.latestStable
        : null;
      if (prev.availableUpdate?.tag_name === nextAvail?.tag_name) return prev;
      return { ...prev, availableUpdate: nextAvail };
    });
  }, [
    snapshot?.larp_validation.build_info?.version,
    snapshot?.config.initial_setup_completed,
    snapshot?.config.larp_dir,
    snapshot?.config.game_dir,
    snapshot?.larp_validation.larp_exe_exists,
    wizardDismissed,
  ]);

  // Monitoramento periódico opcional de alterações nos saves
  useEffect(() => {
    if (!snapshot?.config.backup_on_change) return;
    const ms = Math.max(15, snapshot.config.backup_check_interval_sec || 60) * 1000;
    const id = window.setInterval(async () => {
      if (snapshot.running_status.running) return;
      try {
        const fp = await api.checkSavesFingerprint();
        if (lastFingerprintRef.current === null) {
          lastFingerprintRef.current = fp;
        } else if (fp && fp !== lastFingerprintRef.current) {
          lastFingerprintRef.current = fp;
          const meta = await api.createSaveBackup('auto-on-change');
          pushToast(
            'info',
            langRef.current === 'en-US'
              ? `Save change detected — automatic backup ${meta.id} created.`
              : `Alteração em save detectada — backup automático ${meta.id} criado.`,
          );
          refreshAll();
        }
      } catch {
        // Silencioso em monitoramento de fundo
      }
    }, ms);
    return () => clearInterval(id);
  }, [
    snapshot?.config.backup_on_change,
    snapshot?.config.backup_check_interval_sec,
    snapshot?.running_status.running,
    pushToast,
    refreshAll,
  ]);

  // Atalhos globais de teclado (Alt+1..9 e F11 para Modo Sala)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.altKey && e.key >= '1' && e.key <= '9') {
        e.preventDefault();
        const idx = Number(e.key) - 1;
        if (ROUTES_ORDER[idx]) setRoute(ROUTES_ORDER[idx]);
      } else if (e.altKey && e.key.toLowerCase() === 'p') {
        e.preventDefault();
        setRoute('projects');
      } else if (e.altKey && e.key === '0') {
        e.preventDefault();
        setRoute('settings');
      } else if (e.key === 'F11' && snapshot) {
        e.preventDefault();
        api
          .saveLauncherConfig({
            ...snapshot.config,
            room_mode_enabled: !snapshot.config.room_mode_enabled,
          })
          .then(setSnapshot)
          .catch(() => {});
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [snapshot]);

  const askModal = useCallback(
    (opts: { title: string; body: string; onConfirm?: () => Promise<void> }) => {
      setModal({ open: true, ...opts });
    },
    [],
  );

  const startAppliedRef = useRef(false);
  useEffect(() => {
    if (!snapshot || startAppliedRef.current) return;
    startAppliedRef.current = true;
    if (snapshot.config.start_in_game_picture && !snapshot.config.room_mode_enabled) {
      api
        .saveLauncherConfig({ ...snapshot.config, room_mode_enabled: true })
        .then(setSnapshot)
        .catch(() => {});
    }
  }, [snapshot]);

  if (!snapshot) {
    return (
      <I18nProvider language="pt-BR" onChangeLanguage={() => {}}>
        <div className="h-screen w-screen bg-[#09090F] flex flex-col">
          <TitleBar
            larpVersion="..."
            running={false}
            controllerConnected={false}
            roomMode={false}
            onToggleRoomMode={() => {}}
            onGoControls={() => {}}
          />
          <div className="flex-1 flex items-center justify-center text-sm text-[#A1A1AA]">
            Inicializando Nexus LARP Launcher v{CURRENT_LAUNCHER_VERSION}...
          </div>
        </div>
      </I18nProvider>
    );
  }

  const isEn = snapshot.config.language === 'en-US';
  async function handleLanguageChange(nextLang: AppLang) {
    if (!snapshot) return;
    try {
      const next = await api.saveLauncherConfig({
        ...snapshot.config,
        language: nextLang,
      });
      setSnapshot(next);
    } catch (e) {
      pushToast('error', formatError(e));
    }
  }

  const larpVer = snapshot.larp_validation.build_info?.version ?? '—';
  const availableUpdateTag = updateState.availableUpdate?.tag_name ?? null;
  const activeIssueCount = diagnostics?.active_issue_count ?? 0;
  const hasSaveConflict = Boolean(saves?.conflict_warning);

  async function toggleSidebar() {
    if (!snapshot) return;
    try {
      const next = await api.saveLauncherConfig({
        ...snapshot.config,
        sidebar_collapsed: !snapshot.config.sidebar_collapsed,
      });
      setSnapshot(next);
    } catch {
      // ignora
    }
  }

  async function toggleRoomMode(goRoute?: NavRoute) {
    if (!snapshot) return;
    try {
      const entering = !snapshot.config.room_mode_enabled;
      const targetMon = entering
        ? snapshot.config.game_picture_monitor_id || 'primary'
        : snapshot.config.launcher_monitor_id || 'primary';
      const moveRes = await api
        .applyWindowMonitor(
          targetMon,
          entering,
          entering || snapshot.config.always_start_maximized,
        )
        .catch(() => null);
      const next = await api.saveLauncherConfig({
        ...snapshot.config,
        room_mode_enabled: entering,
      });
      setSnapshot(next);
      if (moveRes?.fell_back_to_primary) {
        pushToast(
          'info',
          isEn
            ? `Saved display unavailable; opened on primary display: ${moveRes.target_monitor_label}`
            : `Monitor salvo desconectado; aberto no monitor padrão: ${moveRes.target_monitor_label}`,
        );
      }
      if (goRoute) setRoute(goRoute);
    } catch (e) {
      pushToast('error', formatError(e));
    }
  }

  return (
    <I18nProvider language={snapshot.config.language} onChangeLanguage={handleLanguageChange}>
    <div
      className={`h-screen w-screen bg-[#09090F] text-[#F4F4F5] flex flex-col overflow-hidden ${
        !snapshot.config.animations_enabled ? 'reduce-motion' : ''
      }`}
    >
      <TitleBar
        runtimeName={runtimeName(snapshot.config.active_project_id)}
        larpVersion={snapshot.config.active_project_id === 'nexus-vodka' ? snapshot.config.active_project_version : larpVer}
        availableUpdateTag={availableUpdateTag}
        launcherUpdateVersion={launcherUpdate?.update_available ? launcherUpdate.latest_version : null}
        onApplyLauncherUpdate={() =>
          askModal({
            title: isEn
              ? `Update Launcher to ${launcherUpdate?.latest_version ?? ''}?`
              : `Atualizar Launcher para ${launcherUpdate?.latest_version ?? ''}?`,
            body: isEn
              ? 'Downloads the new Nexus-LARP-Launcher.exe from GitHub (SHA-256 verified) and restarts the launcher cleanly.'
              : 'Baixa o novo Nexus-LARP-Launcher.exe do GitHub (com verificação SHA-256) e reinicia o launcher automaticamente.',
            onConfirm: () => applyLauncherUpdateNow(false),
          })
        }
        onOpenWhatsNew={() => setWhatsNewOpen(true)}
        onGoUpdates={() => setRoute('updates')}
        running={snapshot.running_status.running}
        controllerConnected={Boolean(controllers?.any_connected)}
        controllerName={controllers?.controllers[0]?.display_name}
        roomMode={snapshot.config.room_mode_enabled}
        onToggleRoomMode={() => toggleRoomMode()}
        onGoControls={() => {
          if (snapshot.config.room_mode_enabled) {
            toggleRoomMode('controls');
          } else {
            setRoute('controls');
          }
        }}
      />

      {snapshot.config.room_mode_enabled ? (
        <GamePictureMode
          snapshot={snapshot}
          controllers={controllers}
          saves={saves}
          updateState={updateState}
          launcherUpdate={launcherUpdate}
          onExitGamePicture={(goRoute) => toggleRoomMode(goRoute)}
          onApplyLauncherUpdate={async () =>
            askModal({
              title: isEn
                ? `Update Launcher to ${launcherUpdate?.latest_version ?? ''}?`
                : `Atualizar Launcher para ${launcherUpdate?.latest_version ?? ''}?`,
              body: isEn
                ? 'Downloads the new Nexus-LARP-Launcher.exe from GitHub (SHA-256 verified) and restarts cleanly.'
                : 'Baixa o novo Nexus-LARP-Launcher.exe do GitHub (com verificação SHA-256) e reinicia o launcher automaticamente.',
              onConfirm: () => applyLauncherUpdateNow(false),
            })
          }
          onCheckUpdates={() => checkForUpdates(false, undefined, true)}
          onRefresh={refreshAll}
          onToast={pushToast}
        />
      ) : (
        <div className="flex-1 flex min-h-0 overflow-hidden">
          <Sidebar
            active={route}
            onSelect={setRoute}
            activeIssueCount={activeIssueCount}
            hasSaveConflict={hasSaveConflict}
            availableUpdateTag={availableUpdateTag}
            collapsed={snapshot.config.sidebar_collapsed}
            onToggleCollapse={toggleSidebar}
          />

          <main className="flex-1 min-w-0 overflow-y-auto p-5 lg:p-7 bg-[radial-gradient(ellipse_at_top_right,rgba(139,92,246,0.08),transparent_45%),linear-gradient(180deg,#0b0b12_0%,#09090f_100%)]">
            {route === 'home' && (
              <HomePage
                snapshot={snapshot}
                ini={ini}
                nvHeap={nvHeap}
                controllers={controllers}
                saves={saves}
                diagnostics={diagnostics}
                discordStatus={discordStatus}
                launcherUpdate={launcherUpdate}
                updateState={updateState}
                onCheckUpdates={() => checkForUpdates(false, undefined, true)}
                onApplyLauncherUpdate={async () =>
                  askModal({
                    title: isEn
                      ? `Update Launcher to ${launcherUpdate?.latest_version ?? ''}?`
                      : `Atualizar Launcher para ${launcherUpdate?.latest_version ?? ''}?`,
                    body: isEn
                      ? 'Downloads the new Nexus-LARP-Launcher.exe from GitHub (SHA-256 verified) and restarts cleanly.'
                      : 'Baixa o novo Nexus-LARP-Launcher.exe do GitHub (com verificação SHA-256) e reinicia o launcher automaticamente.',
                    onConfirm: () => applyLauncherUpdateNow(false),
                  })
                }
                onEditionChanged={async () => {
                  await refreshAll();
                  await checkForUpdates(true, undefined, false);
                }}
                onRefresh={refreshAll}
                onNavigate={setRoute}
                onToast={pushToast}
                onOpenMigration={() => setMigrationOpen(true)}
              />
            )}
            {route === 'graphics' && (
              <GraphicsPage
                snapshot={snapshot}
                ini={ini}
                diagnostics={diagnostics}
                running={snapshot.running_status.running}
                onRefresh={refreshAll}
                onToast={pushToast}
                onAskModal={askModal}
              />
            )}
            {route === 'controls' && (
              <ControlsPage
                snapshot={snapshot}
                ini={ini}
                larpValidation={snapshot.larp_validation}
                controllers={controllers}
                running={snapshot.running_status.running}
                onRefresh={refreshAll}
                onToast={pushToast}
              />
            )}
            {route === 'mods' && (
              <ModsPage
                snapshot={snapshot}
                diagnostics={diagnostics}
                onRefresh={refreshAll}
                onToast={pushToast}
              />
            )}
            {route === 'profiles' && (
              <ProfilesPage
                profiles={snapshot.profiles}
                activeProfileId={snapshot.config.active_profile_id}
                effective={snapshot.effective_settings}
                gpuVramMb={snapshot.hardware.gpu.vram_mb}
                running={snapshot.running_status.running}
                onRefresh={refreshAll}
                onToast={pushToast}
                onAskModal={askModal}
              />
            )}
            {route === 'projects' && (
              <ProjectsPage
                snapshot={snapshot}
                onRefresh={refreshAll}
                onNavigate={setRoute}
                onToast={pushToast}
              />
            )}
            {route === 'saves' && (
              <SavesPage
                snapshot={snapshot}
                onRefresh={refreshAll}
                onToast={pushToast}
                onAskModal={askModal}
                onOpenMigration={() => setMigrationOpen(true)}
              />
            )}
            {route === 'cache' && (
              <CachePage
                snapshot={snapshot}
                onRefresh={refreshAll}
                onToast={pushToast}
                onAskModal={askModal}
                onOpenMigration={() => setMigrationOpen(true)}
              />
            )}
            {route === 'updates' && (
              <UpdatesPage
                snapshot={snapshot}
                updateState={updateState}
                launcherUpdate={launcherUpdate}
                launcherUpdateApplying={launcherUpdateApplying}
                onCheckLauncherUpdate={() => checkLauncherUpdateNow(false, true)}
                onApplyLauncherUpdate={async () =>
                  askModal({
                    title: isEn
                      ? `Update Launcher to ${launcherUpdate?.latest_version ?? ''}?`
                      : `Atualizar Launcher para ${launcherUpdate?.latest_version ?? ''}?`,
                    body: isEn
                      ? 'Downloads the new Nexus-LARP-Launcher.exe from GitHub (SHA-256 verified) and restarts cleanly.'
                      : 'Baixa o novo Nexus-LARP-Launcher.exe do GitHub (com verificação SHA-256) e reinicia o launcher automaticamente.',
                    onConfirm: () => applyLauncherUpdateNow(false),
                  })
                }
                onCheckUpdates={(ed) => checkForUpdates(false, ed, true)}
                onRefresh={refreshAll}
                onToast={pushToast}
                onAskModal={askModal}
              />
            )}
            {route === 'diagnostics' && (
              <DiagnosticsPage
                snapshot={snapshot}
                onRefresh={refreshAll}
                onToast={pushToast}
              />
            )}
            {route === 'settings' && (
              <SettingsPage
                snapshot={snapshot}
                discordStatus={discordStatus}
                launcherUpdate={launcherUpdate}
                onCheckLauncherUpdate={() => checkLauncherUpdateNow(false, true)}
                onApplyLauncherUpdate={async () =>
                  askModal({
                    title: isEn
                      ? `Update Launcher to ${launcherUpdate?.latest_version ?? ''}?`
                      : `Atualizar Launcher para ${launcherUpdate?.latest_version ?? ''}?`,
                    body: isEn
                      ? 'Downloads the new Nexus-LARP-Launcher.exe from GitHub (SHA-256 verified) and restarts cleanly.'
                      : 'Baixa o novo Nexus-LARP-Launcher.exe do GitHub (com verificação SHA-256) e reinicia o launcher automaticamente.',
                    onConfirm: () => applyLauncherUpdateNow(false),
                  })
                }
                onRefresh={refreshAll}
                onToast={pushToast}
                onAskModal={askModal}
                onOpenMigration={() => setMigrationOpen(true)}
                onOpenFirstRunWizard={() => setWizardOpen(true)}
                onOpenWhatsNew={() => setWhatsNewOpen(true)}
              />
            )}
          </main>
        </div>
      )}

      <FirstRunWizard
        open={wizardOpen}
        snapshot={snapshot}
        updateState={updateState}
        onRefresh={refreshAll}
        onCheckUpdates={(ed) => checkForUpdates(false, ed, true)}
        onClose={() => {
          setWizardOpen(false);
          setWizardDismissed(true);
          if (!snapshot.config.initial_setup_completed) {
            api
              .saveLauncherConfig({
                ...snapshot.config,
                initial_setup_completed: true,
              })
              .then(setSnapshot)
              .catch(() => {});
          }
        }}
        onGoManualSettings={() => {
          setWizardOpen(false);
          setWizardDismissed(true);
          setRoute('settings');
          if (!snapshot.config.initial_setup_completed) {
            api
              .saveLauncherConfig({
                ...snapshot.config,
                initial_setup_completed: true,
              })
              .then(setSnapshot)
              .catch(() => {});
          }
        }}
        onToast={pushToast}
      />

      <StorageMigrationModal
        open={migrationOpen}
        onClose={() => setMigrationOpen(false)}
        currentDataDir={snapshot.larp_validation.effective_data_dir}
        currentCacheDir={snapshot.larp_validation.effective_cache_dir}
        currentBackupsDir={snapshot.config.backups_dir ?? ''}
        running={snapshot.running_status.running}
        jobProgress={bgJob}
        onMigrated={refreshAll}
        onToast={pushToast}
      />
      <WhatsNewModal open={whatsNewOpen} onClose={handleCloseWhatsNew} />

      {prep && (
        <div role="status" className="fixed top-16 left-1/2 -translate-x-1/2 z-50 nexus-panel rounded-xl px-5 py-3 text-sm shadow-xl">
          {prep[0] === 'files' ? (isEn
            ? `Preparing cache · ${prep[1]} / ${prep[2]} files · ${prep[2]-prep[1]} remaining`
            : `Preparando cache · ${prep[1]} / ${prep[2]} arquivos · faltam ${prep[2]-prep[1]}`)
            : prep[0] === 'scan' ? (isEn ? 'Checking missing cache files…' : 'Contando arquivos que faltam no cache…')
            : prep[0] === 'starting' ? (isEn ? 'Starting game…' : 'Iniciando o jogo…')
            : (isEn ? 'Preparing launch…' : 'Preparando a inicialização…')}
          {prep[0] === 'files' && prep[2] > 0 && <progress className="block w-full mt-2" value={prep[1]} max={prep[2]} />}
        </div>
      )}
      {/* Indicador flutuante de auto-atualização do Nexus LARP Launcher */}
      {launcherUpdateProgress && (
        <div className="fixed bottom-4 right-4 z-50 w-80 nexus-panel rounded-2xl p-3.5 border border-emerald-400/50 shadow-2xl space-y-1.5">
          <div className="flex items-center justify-between text-xs font-semibold text-white">
            <span className="truncate">{launcherUpdateProgress.message}</span>
            <span className="text-emerald-300 ml-2 shrink-0">
              {launcherUpdateProgress.percent.toFixed(0)}%
            </span>
          </div>
          <div className="h-1.5 rounded-full bg-white/10 overflow-hidden">
            <div
              className="h-full bg-emerald-400 transition-all duration-150"
              style={{ width: `${Math.max(4, launcherUpdateProgress.percent)}%` }}
            />
          </div>
        </div>
      )}

      {/* Indicador flutuante de tarefa pesada rodando em segundo plano (Backup / Migração / Shader Pack) */}
      {bgJob && (
        <div className="fixed bottom-4 left-4 z-40 w-80 nexus-panel rounded-2xl p-3.5 border border-[#8B5CF6]/45 shadow-2xl space-y-1.5">
          <div className="flex items-center justify-between text-xs font-semibold text-white">
            <span className="truncate">{bgJob.message}</span>
            <span className="text-[#A78BFA] ml-2 shrink-0">{bgJob.percent.toFixed(0)}%</span>
          </div>
          <div className="h-1.5 rounded-full bg-white/10 overflow-hidden">
            <div
              className={`h-full transition-all duration-150 ${
                bgJob.done ? 'bg-[#34D399]' : 'bg-gradient-to-r from-[#8B5CF6] to-[#6366F1]'
              }`}
              style={{ width: `${Math.max(4, bgJob.percent)}%` }}
            />
          </div>
        </div>
      )}

      <Modal
        open={modal.open}
        title={modal.title}
        onClose={() => !modalBusy && setModal({ open: false, title: '', body: '' })}
        footer={
          <>
            <button
              type="button"
              onClick={() => setModal({ open: false, title: '', body: '' })}
              disabled={modalBusy}
              className="px-4 py-2 rounded-xl text-xs text-[#A1A1AA] hover:text-white hover:bg-white/5"
            >
              {isEn ? 'Cancel' : 'Cancelar'}
            </button>
            {modal.onConfirm && (
              <button
                type="button"
                onClick={async () => {
                  try {
                    setModalBusy(true);
                    await modal.onConfirm?.();
                    setModal({ open: false, title: '', body: '' });
                  } finally {
                    setModalBusy(false);
                  }
                }}
                disabled={modalBusy}
                className="nexus-play-glow px-5 py-2 rounded-xl text-xs font-semibold text-white disabled:opacity-40"
              >
                {modalBusy ? (isEn ? 'Processing...' : 'Processando...') : isEn ? 'Confirm' : 'Confirmar'}
              </button>
            )}
          </>
        }
      >
        <p className="text-sm leading-relaxed text-[#D4D4D8]">{modal.body}</p>
      </Modal>

      <ToastContainer
        toasts={toasts}
        onDismiss={(id) => setToasts((prev) => prev.filter((t) => t.id !== id))}
      />
    </div>
    </I18nProvider>
  );
}
