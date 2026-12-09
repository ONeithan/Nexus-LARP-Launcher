import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import {
  ArrowLeft,
  CheckCircle2,
  Cpu,
  Download,
  Gamepad2,
  Globe,
  HardDrive,
  Layers,
  Monitor,
  Play,
  RefreshCw,
  Save,
  Sliders,
  Sparkles,
  Square,
  Zap,
} from 'lucide-react';
import heroAssetUrl from '../assets/game/gta-vi-hero.jpg';
import { StatusBadge } from './ui/StatusBadge';
import { useI18n, type AppLang } from '../i18n';
import { api, formatError } from '../lib/tauri';
import type {
  AppSnapshot,
  ControllersStatusReport,
  LauncherReleaseCheck,
  ManagedProject,
  NavRoute,
  SaveScanResult,
  UpdateMonitorState,
} from '../types/api';

type GpTabId = 'play' | 'mods' | 'projects' | 'display' | 'updates';

interface ActionItem {
  id: string;
  label: string;
  sublabel?: string;
  active?: boolean;
  tone?: 'primary' | 'danger' | 'success' | 'neutral';
  run: () => void | Promise<void>;
}

interface GamePictureModeProps {
  snapshot: AppSnapshot;
  controllers: ControllersStatusReport | null;
  saves: SaveScanResult | null;
  updateState: UpdateMonitorState;
  launcherUpdate: LauncherReleaseCheck | null;
  onExitGamePicture: (goRoute?: NavRoute) => void;
  onApplyLauncherUpdate: () => Promise<void>;
  onCheckUpdates: () => Promise<void>;
  onRefresh: () => Promise<void>;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
}

const TABS: GpTabId[] = ['play', 'mods', 'projects', 'display', 'updates'];

export function GamePictureMode({
  snapshot,
  controllers,
  saves,
  updateState,
  launcherUpdate,
  onExitGamePicture,
  onApplyLauncherUpdate,
  onCheckUpdates,
  onRefresh,
  onToast,
}: GamePictureModeProps) {
  const { lang, setLang, tr } = useI18n();
  const { config, hardware, profiles, larp_validation, running_status, effective_settings: eff } =
    snapshot;

  const [tab, setTab] = useState<GpTabId>('play');
  const [focusIdx, setFocusIdx] = useState(0);
  const [busy, setBusy] = useState(false);
  const [projects, setProjects] = useState<ManagedProject[]>([]);
  const [liveTime, setLiveTime] = useState(() => new Date());

  const itemRefs = useRef<(HTMLButtonElement | null)[]>([]);
  const lastNavTime = useRef(0);
  const prevBtn = useRef({
    a: false,
    b: false,
    lb: false,
    rb: false,
    start: false,
    y: false,
  });

  useEffect(() => {
    api.listManagedProjects().then(setProjects).catch(() => {});
    const t = window.setInterval(() => setLiveTime(new Date()), 15_000);
    return () => clearInterval(t);
  }, []);

  useEffect(() => {
    setFocusIdx(0);
  }, [tab]);

  useEffect(() => {
    const el = itemRefs.current[focusIdx];
    if (el) {
      el.scrollIntoView({ behavior: 'smooth', block: 'nearest', inline: 'nearest' });
    }
  }, [focusIdx, tab]);

  const heroSrc = config.custom_cover_path
    ? convertFileSrc(config.custom_cover_path)
    : heroAssetUrl;

  const primarySave =
    saves?.containers.find((c) => c.valid && c.is_manual_slot) ??
    saves?.containers.find((c) => c.valid) ??
    null;

  const activeProfile =
    profiles.find((p) => p.id === config.active_profile_id) ?? profiles[0] ?? null;

  const activeEdition: 'nvidia' | 'amd' =
    config.larp_edition === 'amd' || config.larp_edition === 'amd-fork'
      ? 'amd'
      : config.larp_edition === 'nvidia'
      ? 'nvidia'
      : hardware.gpu.vendor === 'AMD'
      ? 'amd'
      : 'nvidia';

  const monitors = hardware.monitors ?? [];
  const activeGameMonitor =
    monitors.find((m) => m.id.toLowerCase() === (config.game_monitor_id || '').toLowerCase()) ??
    monitors.find((m) => m.is_primary) ??
    monitors[0];
  const activeGpMonitor =
    monitors.find(
      (m) => m.id.toLowerCase() === (config.game_picture_monitor_id || '').toLowerCase(),
    ) ??
    monitors.find((m) => m.is_primary) ??
    monitors[0];

  const handlePlayOrStop = useCallback(async () => {
    if (running_status.running) {
      try {
        setBusy(true);
        await api.terminateRunningGame();
        await onRefresh();
        onToast('info', tr('Sessão do jogo encerrada.', 'Game session stopped.'));
      } catch (e) {
        onToast('error', formatError(e));
      } finally {
        setBusy(false);
      }
      return;
    }
    try {
      setBusy(true);
      await api.launchGame();
      await onRefresh();
      onToast(
        'info',
        tr('Jogo iniciado pelo Modo Game Picture.', 'Game launched from Game Picture Mode.'),
      );
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }, [running_status.running, onRefresh, onToast, tr]);

  const actions: ActionItem[] = useMemo(() => {
    if (tab === 'play') {
      const nextEdition = activeEdition === 'amd' ? 'nvidia' : 'amd';
      const nextConsole = eff.console.value === 'series-x' ? 'series-s' : 'series-x';
      return [
        {
          id: 'play-stop',
          label: running_status.running ? tr('Encerrar Sessão', 'Stop Session') : tr('JOGAR GTA VI', 'PLAY GTA VI'),
          sublabel: running_status.running
            ? `PID ${running_status.pid ?? '—'}`
            : `${eff.console.value === 'series-x' ? 'Series X' : 'Series S'} · ${eff.resolution.value} · ${activeGameMonitor?.friendly_name ?? 'Primary'}`,
          tone: running_status.running ? 'danger' : 'primary',
          active: true,
          run: handlePlayOrStop,
        },
        {
          id: 'toggle-console',
          label: tr(
            `Console: ${eff.console.value === 'series-x' ? 'Xbox Series X' : 'Xbox Series S'}`,
            `Console: ${eff.console.value === 'series-x' ? 'Xbox Series X' : 'Xbox Series S'}`,
          ),
          sublabel: tr(`Pressione A para alternar para ${nextConsole === 'series-x' ? 'Series X' : 'Series S'}`, `Press A to switch to ${nextConsole === 'series-x' ? 'Series X' : 'Series S'}`),
          run: async () => {
            if (running_status.running) return;
            await api.saveGraphicsSettings({
              settings_picture: {},
              settings_untested: {},
              settings_layer: {},
              options_ini: {},
              menu_style_ini: { console: nextConsole },
            });
            await onRefresh();
          },
        },
        {
          id: 'toggle-booster',
          label: tr(
            `Nexus Turbo Booster: ${config.nexus_booster_enabled ? 'ATIVADO' : 'Desativado'}`,
            `Nexus Turbo Booster: ${config.nexus_booster_enabled ? 'ENABLED' : 'Disabled'}`,
          ),
          sublabel: tr('Otimização de listas, som, cores e memórias do LARP', 'LARP lists, audio, core & memory optimizations'),
          active: config.nexus_booster_enabled,
          tone: config.nexus_booster_enabled ? 'success' : 'neutral',
          run: async () => {
            if (running_status.running) return;
            await api.setNexusBooster(!config.nexus_booster_enabled, config.doomsday_audio_fix);
            await onRefresh();
          },
        },
        {
          id: 'fix-adaptive',
          label: tr(
            `Adaptive Streaming: ${config.adaptive_streaming_enabled ? 'Ativo' : 'Desligado'}`,
            `Adaptive Streaming: ${config.adaptive_streaming_enabled ? 'Enabled' : 'Off'}`,
          ),
          sublabel: tr('Ajusta stream_budget automático contra recusas de textura', 'Safely raises auto stream_budget against texture refusals'),
          active: config.adaptive_streaming_enabled,
          run: async () => {
            if (running_status.running) return;
            await api.applyRecommendedStreamingFix(false, null);
            await onRefresh();
            onToast('success', tr('Adaptive Streaming aplicado!', 'Adaptive Streaming applied!'));
          },
        },
        {
          id: 'switch-edition',
          label: tr(
            `Edição LARP: ${activeEdition.toUpperCase()}`,
            `LARP Edition: ${activeEdition.toUpperCase()}`,
          ),
          sublabel: tr(`Alternar para ${nextEdition.toUpperCase()}`, `Switch to ${nextEdition.toUpperCase()}`),
          run: async () => {
            if (running_status.running) return;
            await api.switchLarpEdition(nextEdition);
            await onRefresh();
          },
        },
        {
          id: 'exit-gp',
          label: tr('Sair para Modo Desktop', 'Exit to Desktop Mode'),
          sublabel: tr('Volta para a interface completa com barra lateral', 'Return to full desktop launcher UI'),
          run: () => onExitGamePicture(),
        },
      ];
    }

    if (tab === 'mods') {
      const curConsole = eff.console.value === 'series-x' ? 'series-x' : 'series-s';
      const filteredProfiles = profiles
        .filter((p) => p.console === curConsole || p.id === 'personalizado')
        .slice(0, 6);
      const profileActions: ActionItem[] = filteredProfiles.map((p) => ({
        id: `prof-${p.id}`,
        label: p.name,
        sublabel: `${p.console === 'series-s' ? 'Series S' : 'Series X'} · ${p.frame_rate} FPS`,
        active: p.id === config.active_profile_id,
        run: async () => {
          if (running_status.running) return;
          await api.activateProfile(p.id);
          await onRefresh();
          onToast('success', tr(`Perfil "${p.name}" ativado.`, `Profile "${p.name}" activated.`));
        },
      }));
      const execModes: ActionItem[] = [
        ['original', tr('Modo Original (sem injeções)', 'Original Mode (zero extra flags)')],
        ['nexus_optimized', tr('Nexus Optimized (Recomendado)', 'Nexus Optimized (Recommended)')],
        ['nexus_research', tr('Nexus Research (LARP_CARD_TIMES=1)', 'Nexus Research (LARP_CARD_TIMES=1)')],
      ].map(([id, lbl]) => ({
        id: `exec-${id}`,
        label: lbl,
        sublabel: tr('Modo de execução Nexus', 'Nexus execution mode'),
        active: (config.execution_mode || 'nexus_optimized') === id,
        run: async () => {
          if (running_status.running) return;
          await api.saveLauncherConfig({ ...config, execution_mode: id });
          await onRefresh();
        },
      }));
      return [
        ...profileActions,
        ...execModes,
        {
          id: 'mod-shaders',
          label: tr(
            `Turbo Shaders & Cache: ${config.mod_shader_turbo_cache ? 'ON' : 'OFF'}`,
            `Turbo Shaders & Cache: ${config.mod_shader_turbo_cache ? 'ON' : 'OFF'}`,
          ),
          sublabel: tr('Mantém pipelines desenhados e world load em RAM', 'Keeps drawn pipelines & world load resident'),
          active: config.mod_shader_turbo_cache,
          run: async () => {
            if (running_status.running) return;
            await api.setShaderTurboMod(!config.mod_shader_turbo_cache);
            await onRefresh();
          },
        },
      ];
    }

    if (tab === 'projects') {
      const list: ActionItem[] = [];
      for (const proj of projects) {
        if (proj.installed_versions.length === 0) {
          list.push({
            id: `proj-${proj.manifest.id}`,
            label: proj.manifest.name,
            sublabel: tr('Nenhuma versão instalada — abra Projetos no Desktop para baixar', 'Not installed locally — open Projects in Desktop mode to download'),
            run: () => onExitGamePicture('projects'),
          });
        } else {
          for (const v of proj.installed_versions) {
            const isCur =
              config.active_project_id === proj.manifest.id &&
              config.active_project_version === v.tag;
            list.push({
              id: `proj-${proj.manifest.id}-${v.tag}`,
              label: `${proj.manifest.name} · ${v.tag}`,
              sublabel: isCur
                ? tr('Build ativa no launcher', 'Currently active runtime')
                : tr('Pressione A para ativar esta build (saves compartilhados)', 'Press A to activate this build (shared saves preserved)'),
              active: isCur,
              tone: isCur ? 'success' : 'neutral',
              run: async () => {
                if (running_status.running) return;
                await api.activateProjectVersion(proj.manifest.id, v.tag);
                await onRefresh();
                onToast(
                  'success',
                  tr(`Ativado ${proj.manifest.name} (${v.tag})!`, `Activated ${proj.manifest.name} (${v.tag})!`),
                );
              },
            });
          }
        }
      }
      return list;
    }

    if (tab === 'display') {
      const cycleMonitor = async (field: 'game_monitor_id' | 'game_picture_monitor_id' | 'launcher_monitor_id') => {
        const ids = ['primary', ...monitors.map((m) => m.id)];
        const cur = config[field] || 'primary';
        const idx = ids.findIndex((i) => i.toLowerCase() === cur.toLowerCase());
        const nextId = ids[(idx + 1) % ids.length] ?? 'primary';
        const updated = { ...config, [field]: nextId };
        await api.saveLauncherConfig(updated);
        if (field === 'game_picture_monitor_id') {
          const res = await api.applyWindowMonitor(nextId, true, true);
          onToast(
            'info',
            tr(
              `Game Picture movido para: ${res.target_monitor_label}`,
              `Game Picture moved to: ${res.target_monitor_label}`,
            ),
          );
        }
        await onRefresh();
      };

      const monLabel = (id: string) => {
        if (!id || id === 'primary') return tr('Padrão do Windows (Primário)', 'Windows Default (Primary)');
        const found = monitors.find((m) => m.id.toLowerCase() === id.toLowerCase());
        return found
          ? found.friendly_name
          : tr(`${id} (Desconectado — fallback padrão)`, `${id} (Disconnected — primary fallback)`);
      };

      return [
        {
          id: 'mon-gp',
          label: tr('Monitor do Game Picture', 'Game Picture Display'),
          sublabel: monLabel(config.game_picture_monitor_id),
          tone: 'primary',
          run: () => cycleMonitor('game_picture_monitor_id'),
        },
        {
          id: 'mon-game',
          label: tr('Monitor do Jogo (larp.exe)', 'Game Display (larp.exe)'),
          sublabel: monLabel(config.game_monitor_id),
          run: () => cycleMonitor('game_monitor_id'),
        },
        {
          id: 'mon-launcher',
          label: tr('Monitor do Launcher (Desktop)', 'Launcher Display (Desktop)'),
          sublabel: monLabel(config.launcher_monitor_id),
          run: () => cycleMonitor('launcher_monitor_id'),
        },
        {
          id: 'toggle-start-gp',
          label: tr(
            `Iniciar direto no Game Picture: ${config.start_in_game_picture ? 'ON' : 'OFF'}`,
            `Start directly in Game Picture: ${config.start_in_game_picture ? 'ON' : 'OFF'}`,
          ),
          sublabel: tr('Alterna preferência de inicialização', 'Toggle startup preference'),
          active: config.start_in_game_picture,
          run: async () => {
            await api.saveLauncherConfig({
              ...config,
              start_in_game_picture: !config.start_in_game_picture,
            });
            await onRefresh();
          },
        },
        {
          id: 'toggle-lang',
          label: tr(
            `Idioma: ${lang === 'en-US' ? 'English (EN-US)' : 'Português (PT-BR)'}`,
            `Language: ${lang === 'en-US' ? 'English (EN-US)' : 'Português (PT-BR)'}`,
          ),
          sublabel: tr('Pressione A para alternar PT-BR ↔ EN-US', 'Press A to toggle PT-BR ↔ EN-US'),
          run: () => {
            const nextLang: AppLang = lang === 'en-US' ? 'pt-BR' : 'en-US';
            setLang(nextLang);
          },
        },
      ];
    }

    return [
      {
        id: 'upd-check',
        label: updateState.checking
          ? tr('Verificando atualizações...', 'Checking for updates...')
          : tr('Verificar atualizações no GitHub', 'Check GitHub for updates'),
        sublabel: updateState.availableUpdate
          ? tr(`LARP disponível: ${updateState.availableUpdate.tag_name}`, `LARP update ready: ${updateState.availableUpdate.tag_name}`)
          : tr(`LARP instalado: ${larp_validation.build_info?.version ?? '—'}`, `Installed LARP: ${larp_validation.build_info?.version ?? '—'}`),
        run: onCheckUpdates,
      },
      ...(updateState.availableUpdate
        ? [
            {
              id: 'upd-larp-go',
              label: tr(
                `Ir para Atualizações do LARP (${updateState.availableUpdate.tag_name})`,
                `Open LARP Updates (${updateState.availableUpdate.tag_name})`,
              ),
              sublabel: tr('Abre a aba de atualização para revisar hashes e confirmar', 'Opens Updates tab to verify SHA-256 and confirm'),
              tone: 'primary' as const,
              run: () => onExitGamePicture('updates'),
            },
          ]
        : []),
      ...(launcherUpdate?.update_available
        ? [
            {
              id: 'upd-launcher-go',
              label: tr(
                `Atualizar Nexus Launcher (${launcherUpdate.latest_version})`,
                `Update Nexus Launcher (${launcherUpdate.latest_version})`,
              ),
              sublabel: tr('Abre confirmação para baixar e reiniciar', 'Opens confirmation to download and restart'),
              tone: 'success' as const,
              run: onApplyLauncherUpdate,
            },
          ]
        : []),
      {
        id: 'upd-exit',
        label: tr('Voltar ao Modo Desktop Completo', 'Return to Full Desktop Mode'),
        sublabel: tr('Sai do Game Picture preservando preferências', 'Exits Game Picture keeping all settings'),
        run: () => onExitGamePicture(),
      },
    ];
  }, [
    tab,
    activeEdition,
    eff,
    running_status,
    activeGameMonitor,
    config,
    profiles,
    projects,
    monitors,
    lang,
    updateState,
    launcherUpdate,
    larp_validation,
    handlePlayOrStop,
    onRefresh,
    onToast,
    onExitGamePicture,
    onCheckUpdates,
    onApplyLauncherUpdate,
    setLang,
    tr,
  ]);

  const actionsRef = useRef(actions);
  actionsRef.current = actions;
  const focusRef = useRef(focusIdx);
  focusRef.current = focusIdx;

  // Navegação por Teclado (Setas, Enter/Espaço, Esc, Q/E, F11)
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const len = actionsRef.current.length;
      if (len === 0) return;
      if (e.key === 'ArrowDown' || e.key === 'ArrowRight') {
        e.preventDefault();
        setFocusIdx((i) => (i + 1) % len);
      } else if (e.key === 'ArrowUp' || e.key === 'ArrowLeft') {
        e.preventDefault();
        setFocusIdx((i) => (i - 1 + len) % len);
      } else if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        actionsRef.current[focusRef.current]?.run();
      } else if (e.key === 'Escape' || e.key === 'Backspace') {
        e.preventDefault();
        onExitGamePicture();
      } else if (e.key === 'q' || e.key === 'Q') {
        e.preventDefault();
        setTab((t) => TABS[(TABS.indexOf(t) - 1 + TABS.length) % TABS.length]);
      } else if (e.key === 'e' || e.key === 'E' || e.key === 'Tab') {
        e.preventDefault();
        setTab((t) => TABS[(TABS.indexOf(t) + 1) % TABS.length]);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onExitGamePicture]);

  // Polling XInput + HTML5 Gamepad para controle 100% fluido (LB/RB abas, A confirmar, B sair, Start jogar)
  useEffect(() => {
    const timer = window.setInterval(async () => {
      try {
        let a = false;
        let b = false;
        let lb = false;
        let rb = false;
        let start = false;
        let dUp = false;
        let dDown = false;
        let dLeft = false;
        let dRight = false;
        let lx = 0;
        let ly = 0;

        const st = await api.pollControllerLive(0).catch(() => null);
        if (st && st.connected) {
          a = st.a;
          b = st.b;
          lb = st.lb;
          rb = st.rb;
          start = st.start;
          dUp = st.dpad_up;
          dDown = st.dpad_down;
          dLeft = st.dpad_left;
          dRight = st.dpad_right;
          lx = st.lx;
          ly = st.ly;
        } else if (typeof navigator !== 'undefined' && navigator.getGamepads) {
          const gp = Array.from(navigator.getGamepads() || []).find(Boolean);
          if (gp) {
            a = Boolean(gp.buttons[0]?.pressed);
            b = Boolean(gp.buttons[1]?.pressed);
            lb = Boolean(gp.buttons[4]?.pressed);
            rb = Boolean(gp.buttons[5]?.pressed);
            start = Boolean(gp.buttons[9]?.pressed);
            dUp = Boolean(gp.buttons[12]?.pressed);
            dDown = Boolean(gp.buttons[13]?.pressed);
            dLeft = Boolean(gp.buttons[14]?.pressed);
            dRight = Boolean(gp.buttons[15]?.pressed);
            lx = gp.axes[0] ?? 0;
            ly = -(gp.axes[1] ?? 0);
          }
        }

        const now = Date.now();
        const len = actionsRef.current.length;
        if (len > 0 && now - lastNavTime.current > 180) {
          if (dDown || dRight || ly < -0.55 || lx > 0.55) {
            lastNavTime.current = now;
            setFocusIdx((i) => (i + 1) % len);
          } else if (dUp || dLeft || ly > 0.55 || lx < -0.55) {
            lastNavTime.current = now;
            setFocusIdx((i) => (i - 1 + len) % len);
          }
        }

        if (lb && !prevBtn.current.lb) {
          setTab((t) => TABS[(TABS.indexOf(t) - 1 + TABS.length) % TABS.length]);
        }
        if (rb && !prevBtn.current.rb) {
          setTab((t) => TABS[(TABS.indexOf(t) + 1) % TABS.length]);
        }
        if (a && !prevBtn.current.a) {
          actionsRef.current[focusRef.current]?.run();
        }
        if (b && !prevBtn.current.b) {
          onExitGamePicture();
        }
        if (start && !prevBtn.current.start) {
          handlePlayOrStop();
        }
        prevBtn.current = { a, b, lb, rb, start, y: false };
      } catch {
        // ignora erros transitórios
      }
    }, 85);
    return () => clearInterval(timer);
  }, [handlePlayOrStop, onExitGamePicture]);

  const tabMeta: { id: GpTabId; label: string; badge?: string }[] = [
    { id: 'play', label: tr('Jogar', 'Play') },
    { id: 'mods', label: tr('Perfis & Mods', 'Profiles & Mods') },
    { id: 'projects', label: tr('Engines', 'Engines'), badge: projects.length > 0 ? String(projects.length) : undefined },
    { id: 'display', label: tr('Monitores & Tela', 'Displays & Screen') },
    {
      id: 'updates',
      label: tr('Atualizações', 'Updates'),
      badge: updateState.availableUpdate || launcherUpdate?.update_available ? '!' : undefined,
    },
  ];

  return (
    <div className="h-screen w-screen flex flex-col bg-[radial-gradient(ellipse_at_top_right,rgba(139,92,246,0.28),transparent_55%),#06060B] text-white select-none overflow-hidden">
      {/* Barra superior Big Picture */}
      <header className="px-8 py-4 border-b border-white/10 bg-black/40 backdrop-blur-md flex items-center justify-between gap-4 shrink-0">
        <div className="flex items-center gap-3">
          <div className="w-9 h-9 rounded-xl bg-gradient-to-br from-[#8B5CF6] to-[#6366F1] flex items-center justify-center shadow-[0_0_20px_rgba(139,92,246,0.6)]">
            <Gamepad2 className="w-5 h-5 text-white" />
          </div>
          <div>
            <div className="text-sm font-black tracking-[0.16em] text-white">
              NEXUS GAME PICTURE
            </div>
            <div className="text-[11px] text-[#A1A1AA]">
              {activeGpMonitor?.friendly_name ?? tr('Monitor Padrão', 'Primary Display')} ·{' '}
              {activeProfile?.name ?? 'Series S'}
            </div>
          </div>
        </div>

        <nav className="flex items-center gap-1.5 bg-[#0F0F19] border border-white/10 rounded-2xl p-1">
          <span className="px-2 py-1 text-[10px] font-bold rounded-lg bg-white/10 text-[#D4D4D8]">
            LB
          </span>
          {tabMeta.map((t) => {
            const selected = tab === t.id;
            return (
              <button
                key={t.id}
                type="button"
                onClick={() => setTab(t.id)}
                className={`px-3.5 py-1.5 rounded-xl text-xs font-bold transition-all flex items-center gap-1.5 ${
                  selected
                    ? 'bg-gradient-to-r from-[#8B5CF6] to-[#6366F1] text-white shadow-[0_0_16px_rgba(139,92,246,0.45)]'
                    : 'text-[#A1A1AA] hover:text-white'
                }`}
              >
                <span>{t.label}</span>
                {t.badge && (
                  <span className="px-1.5 py-0.2 rounded-full text-[10px] bg-amber-400 text-slate-950 font-black">
                    {t.badge}
                  </span>
                )}
              </button>
            );
          })}
          <span className="px-2 py-1 text-[10px] font-bold rounded-lg bg-white/10 text-[#D4D4D8]">
            RB
          </span>
        </nav>

        <div className="flex items-center gap-3 text-xs">
          <StatusBadge tone={controllers?.any_connected ? 'success' : 'neutral'}>
            {controllers?.any_connected
              ? controllers.controllers[0]?.display_name ?? tr('Controle Conectado', 'Controller Active')
              : tr('Teclado / Mouse', 'Keyboard / Mouse')}
          </StatusBadge>
          <span className="font-mono text-[#A1A1AA]">
            {liveTime.toLocaleTimeString(lang === 'en-US' ? 'en-US' : 'pt-BR', {
              hour: '2-digit',
              minute: '2-digit',
            })}
          </span>
          <button
            type="button"
            onClick={() => setLang(lang === 'en-US' ? 'pt-BR' : 'en-US')}
            className="px-2.5 py-1 rounded-lg bg-white/5 border border-white/10 hover:border-[#8B5CF6] flex items-center gap-1 font-semibold"
          >
            <Globe className="w-3.5 h-3.5 text-[#A78BFA]" />
            {lang === 'en-US' ? 'EN' : 'PT'}
          </button>
          <button
            type="button"
            onClick={() => onExitGamePicture()}
            className="px-3 py-1.5 rounded-xl bg-white/10 hover:bg-white/20 text-xs font-bold flex items-center gap-1.5"
          >
            <ArrowLeft className="w-3.5 h-3.5" />
            {tr('Desktop', 'Desktop')}
          </button>
        </div>
      </header>

      {/* Área Principal 2 Colunas */}
      <div className="flex-1 min-h-0 px-8 py-6 grid grid-cols-1 lg:grid-cols-12 gap-8 overflow-hidden">
        {/* Esquerda: Hero do Jogo + Cartões de Estado */}
        <div className="lg:col-span-5 flex flex-col justify-between gap-4 min-h-0">
          <div className="w-full aspect-[4/3] rounded-3xl overflow-hidden border-2 border-[#8B5CF6]/45 shadow-[0_0_50px_rgba(139,92,246,0.28)] bg-[#09090F] flex items-center justify-center">
            <img src={heroSrc} alt="Grand Theft Auto VI" className="w-full h-full object-contain" />
          </div>

          <div className="grid grid-cols-2 gap-3 text-xs">
            <div className="rounded-2xl bg-[#11111B]/90 border border-white/10 p-3.5 space-y-1">
              <div className="text-[#A1A1AA] flex items-center gap-1.5">
                <Cpu className="w-3.5 h-3.5 text-[#A78BFA]" />
                {tr('Engine / Edição', 'Engine / Edition')}
              </div>
              <div className="font-bold text-white truncate">
                {config.active_project_id
                  ? `${config.active_project_id} (${config.active_project_version})`
                  : `LARP ${larp_validation.build_info?.version ?? '—'}`}
              </div>
              <div className="text-[11px] text-[#A78BFA]">
                {activeEdition.toUpperCase()} · {config.execution_mode}
              </div>
            </div>

            <div className="rounded-2xl bg-[#11111B]/90 border border-white/10 p-3.5 space-y-1">
              <div className="text-[#A1A1AA] flex items-center gap-1.5">
                <Save className="w-3.5 h-3.5 text-[#34D399]" />
                {tr('Save Principal', 'Primary Save')}
              </div>
              <div className="font-bold text-white truncate">
                {primarySave?.mission_title ?? primarySave?.container_name ?? tr('Nenhum slot', 'No slot')}
              </div>
              <div className="text-[11px] text-[#34D399]">
                {primarySave?.progress_percent !== null && primarySave?.progress_percent !== undefined
                  ? `${primarySave.progress_percent.toFixed(2)}%`
                  : tr('Protegido', 'Protected')}
              </div>
            </div>

            <div className="rounded-2xl bg-[#11111B]/90 border border-white/10 p-3.5 space-y-1">
              <div className="text-[#A1A1AA] flex items-center gap-1.5">
                <Monitor className="w-3.5 h-3.5 text-[#38BDF8]" />
                {tr('Monitor do Jogo', 'Game Display')}
              </div>
              <div className="font-bold text-white truncate">
                {activeGameMonitor?.friendly_name ?? tr('Padrão', 'Primary')}
              </div>
            </div>

            <div className="rounded-2xl bg-[#11111B]/90 border border-white/10 p-3.5 space-y-1">
              <div className="text-[#A1A1AA] flex items-center gap-1.5">
                <HardDrive className="w-3.5 h-3.5 text-amber-300" />
                {tr('GPU & VRAM', 'GPU & VRAM')}
              </div>
              <div className="font-bold text-white truncate">{hardware.gpu.name}</div>
              <div className="text-[11px] text-[#A1A1AA]">
                {(hardware.gpu.vram_mb / 1024).toFixed(1)} GB VRAM
              </div>
            </div>
          </div>
        </div>

        {/* Direita: Lista de Ações Focáveis 100% via Controle */}
        <div className="lg:col-span-7 flex flex-col min-h-0">
          <div className="flex items-center justify-between mb-3 shrink-0">
            <h2 className="text-2xl font-black tracking-tight text-white flex items-center gap-2">
              {tab === 'play' && <Play className="w-6 h-6 text-[#A78BFA]" />}
              {tab === 'mods' && <Sliders className="w-6 h-6 text-[#34D399]" />}
              {tab === 'projects' && <Layers className="w-6 h-6 text-cyan-300" />}
              {tab === 'display' && <Monitor className="w-6 h-6 text-[#38BDF8]" />}
              {tab === 'updates' && <Download className="w-6 h-6 text-amber-300" />}
              <span>{tabMeta.find((t) => t.id === tab)?.label}</span>
            </h2>
            <span className="text-xs text-[#A1A1AA]">
              {focusIdx + 1} / {Math.max(1, actions.length)}
            </span>
          </div>

          <div className="flex-1 overflow-y-auto pr-2 space-y-3">
            {actions.map((item, idx) => {
              const focused = focusIdx === idx;
              return (
                <button
                  key={item.id}
                  ref={(el) => {
                    itemRefs.current[idx] = el;
                  }}
                  type="button"
                  disabled={busy}
                  onMouseEnter={() => setFocusIdx(idx)}
                  onClick={() => item.run()}
                  className={`w-full text-left px-5 py-4 rounded-2xl border transition-all flex items-center justify-between gap-4 ${
                    item.tone === 'primary'
                      ? 'bg-gradient-to-r from-[#8B5CF6]/40 to-[#6366F1]/30 border-[#8B5CF6]'
                      : item.tone === 'danger'
                      ? 'bg-rose-600/30 border-rose-400'
                      : item.active
                      ? 'bg-[#8B5CF6]/20 border-[#8B5CF6]/60'
                      : 'bg-[#11111B]/95 border-white/10 hover:border-white/25'
                  } ${
                    focused
                      ? 'ring-2 ring-white shadow-[0_0_26px_rgba(139,92,246,0.55)] translate-x-1'
                      : 'opacity-90'
                  }`}
                >
                  <div className="min-w-0 flex-1 space-y-0.5">
                    <div className="text-base font-extrabold text-white truncate flex items-center gap-2">
                      {item.id === 'play-stop' &&
                        (running_status.running ? (
                          <Square className="w-4 h-4 fill-current text-rose-200" />
                        ) : (
                          <Play className="w-5 h-5 fill-current text-white" />
                        ))}
                      {item.id === 'toggle-booster' && <Zap className="w-4 h-4 text-[#FBBF24]" />}
                      {item.id === 'mod-shaders' && <Sparkles className="w-4 h-4 text-[#A78BFA]" />}
                      {item.id === 'upd-check' && <RefreshCw className="w-4 h-4 text-[#38BDF8]" />}
                      <span className="truncate">{item.label}</span>
                    </div>
                    {item.sublabel && (
                      <div className="text-xs text-[#D4D4D8] truncate">{item.sublabel}</div>
                    )}
                  </div>

                  <div className="flex items-center gap-2 shrink-0">
                    {item.active && item.id !== 'play-stop' && (
                      <CheckCircle2 className="w-5 h-5 text-[#34D399]" />
                    )}
                    {focused && (
                      <span className="px-2.5 py-1 rounded-lg bg-white text-slate-950 text-xs font-black">
                        A
                      </span>
                    )}
                  </div>
                </button>
              );
            })}
          </div>
        </div>
      </div>

      {/* Legenda inferior de botões do Controle */}
      <footer className="px-8 py-3 border-t border-white/10 bg-black/50 backdrop-blur-md flex flex-wrap items-center justify-between gap-4 text-xs text-[#D4D4D8] shrink-0">
        <div className="flex flex-wrap items-center gap-4">
          <span>
            <strong className="px-1.5 py-0.5 rounded bg-white/15 text-white mr-1">D-Pad / LS</strong>
            {tr('Navegar', 'Navigate')}
          </span>
          <span>
            <strong className="px-1.5 py-0.5 rounded bg-[#34D399]/25 text-[#34D399] mr-1">A / Enter</strong>
            {tr('Confirmar', 'Select')}
          </span>
          <span>
            <strong className="px-1.5 py-0.5 rounded bg-rose-500/25 text-rose-200 mr-1">B / Esc</strong>
            {tr('Voltar ao Desktop', 'Desktop Mode')}
          </span>
          <span>
            <strong className="px-1.5 py-0.5 rounded bg-white/15 text-white mr-1">LB / RB</strong>
            {tr('Trocar Aba', 'Switch Tab')}
          </span>
          <span>
            <strong className="px-1.5 py-0.5 rounded bg-[#8B5CF6]/35 text-[#E9D5FF] mr-1">Start</strong>
            {running_status.running ? tr('Encerrar Jogo', 'Stop Game') : tr('Jogar Agora', 'Play Now')}
          </span>
        </div>
        <span className="text-[#A1A1AA]">
          {tr('Dica: F11 alterna Game Picture ↔ Desktop a qualquer momento', 'Tip: F11 toggles Game Picture ↔ Desktop anytime')}
        </span>
      </footer>
    </div>
  );
}
