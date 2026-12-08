import { useEffect, useRef, useState } from 'react';
import {
  ArrowLeft,
  Gamepad2,
  Layers,
  Play,
  Save,
  Sliders,
  Square,
} from 'lucide-react';
import heroAssetUrl from '../assets/game/gta-vi-hero.jpg';
import { StatusBadge } from '../components/ui/StatusBadge';
import { useI18n } from '../i18n';
import { translateValue } from '../lib/labels';
import { api, formatError } from '../lib/tauri';
import type {
  AppSnapshot,
  ControllersStatusReport,
  NavRoute,
  SaveScanResult,
} from '../types/api';

interface RoomModeProps {
  snapshot: AppSnapshot;
  controllers: ControllersStatusReport | null;
  saves: SaveScanResult | null;
  onExitRoomMode: (goRoute?: NavRoute) => void;
  onRefresh: () => Promise<void>;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
}

export function RoomMode({
  snapshot,
  controllers,
  saves,
  onExitRoomMode,
  onRefresh,
  onToast,
}: RoomModeProps) {
  const { lang, tr } = useI18n();
  const { config, profiles, larp_validation, running_status, effective_settings: eff } = snapshot;
  const [focusIdx, setFocusIdx] = useState(0); // 0 = JOGAR, 1 = Perfil anterior/próximo, 2 = Gráficos, 3 = Sair Modo Sala
  const [busy, setBusy] = useState(false);
  const lastNavTime = useRef(0);
  const prevButtons = useRef({ a: false, b: false, lb: false, rb: false });

  const activeProfileIndex = Math.max(
    0,
    profiles.findIndex((p) => p.id === config.active_profile_id),
  );
  const activeProfile = profiles[activeProfileIndex] ?? profiles[0];
  const primarySave =
    saves?.containers.find((c) => c.valid && c.is_manual_slot) ??
    saves?.containers.find((c) => c.valid) ??
    null;

  async function cycleProfile(delta: number) {
    if (running_status.running || profiles.length === 0) return;
    const nextIdx = (activeProfileIndex + delta + profiles.length) % profiles.length;
    const target = profiles[nextIdx];
    try {
      setBusy(true);
      await api.activateProfile(target.id);
      await onRefresh();
      onToast('success', `Perfil "${target.name}" ativado.`);
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function handlePlayOrStop() {
    if (running_status.running) {
      try {
        await api.terminateRunningGame();
        await onRefresh();
      } catch (e) {
        onToast('error', formatError(e));
      }
      return;
    }
    try {
      setBusy(true);
      await api.launchGame();
      await onRefresh();
      onToast('info', 'Jogo iniciado a partir do Modo Sala.');
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function activateFocused(idx: number) {
    if (idx === 0) await handlePlayOrStop();
    else if (idx === 1) await cycleProfile(1);
    else if (idx === 2) onExitRoomMode('graphics');
    else if (idx === 3) onExitRoomMode();
  }

  // Navegação por teclado (setas / Enter / Esc)
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'ArrowRight' || e.key === 'ArrowDown') {
        e.preventDefault();
        setFocusIdx((i) => (i + 1) % 4);
      } else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') {
        e.preventDefault();
        setFocusIdx((i) => (i + 3) % 4);
      } else if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        activateFocused(focusIdx);
      } else if (e.key === 'Escape') {
        e.preventDefault();
        onExitRoomMode();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });

  // Navegação real pelo controle XInput (D-Pad / Analógico Esquerdo / A / B / LB / RB)
  useEffect(() => {
    const slot = controllers?.controllers[0]?.slot ?? 0;
    const id = window.setInterval(async () => {
      try {
        const s = await api.pollControllerLive(slot);
        if (!s.connected) return;
        const now = Date.now();
        if (now - lastNavTime.current > 210) {
          if (s.dpad_right || s.dpad_down || s.lx > 0.55 || s.ly < -0.55) {
            setFocusIdx((i) => (i + 1) % 4);
            lastNavTime.current = now;
          } else if (s.dpad_left || s.dpad_up || s.lx < -0.55 || s.ly > 0.55) {
            setFocusIdx((i) => (i + 3) % 4);
            lastNavTime.current = now;
          }
        }
        if (s.a && !prevButtons.current.a) {
          activateFocused(focusIdx);
        }
        if (s.b && !prevButtons.current.b) {
          onExitRoomMode();
        }
        if (s.rb && !prevButtons.current.rb) {
          cycleProfile(1);
        }
        if (s.lb && !prevButtons.current.lb) {
          cycleProfile(-1);
        }
        prevButtons.current = { a: s.a, b: s.b, lb: s.lb, rb: s.rb };
      } catch {
        // Ignora erro transitório de polling
      }
    }, 65);
    return () => clearInterval(id);
  });

  return (
    <div className="relative flex-1 min-h-0 overflow-hidden bg-[#09090F] flex flex-col justify-between">
      <img
        src={heroAssetUrl}
        alt="Grand Theft Auto VI"
        className="absolute inset-0 w-full h-full object-cover object-[center_26%] opacity-75"
      />
      <div className="absolute inset-0 bg-gradient-to-r from-[#09090F]/95 via-[#09090F]/70 to-[#09090F]/30" />
      <div className="absolute inset-0 bg-gradient-to-t from-[#09090F] via-transparent to-[#09090F]/70" />

      {/* Barra Superior Modo TV / Controle */}
      <div className="relative z-10 px-8 pt-6 flex flex-wrap items-center justify-between gap-4">
        <div className="flex flex-wrap items-center gap-3">
          <StatusBadge tone="purple">{tr('MODO TV · CONTROLE', 'TV · COUCH MODE')}</StatusBadge>
          <StatusBadge tone={controllers?.any_connected ? 'success' : 'warning'}>
            <Gamepad2 className="w-4 h-4" />
            {controllers?.controllers[0]?.display_name ?? tr('Use teclado ou ligue o controle', 'Use keyboard or turn on controller')}
          </StatusBadge>
          {primarySave && (
            <StatusBadge tone="info">
              <Save className="w-4 h-4" />
              {primarySave.mission_title ?? primarySave.container_name}
              {primarySave.progress_percent !== null && primarySave.progress_percent !== undefined
                ? ` · ${primarySave.progress_percent.toFixed(2)}%`
                : ''}
            </StatusBadge>
          )}
        </div>

        <button
          type="button"
          onClick={() => onExitRoomMode()}
          className={`px-5 py-2.5 rounded-2xl text-sm font-semibold border transition-all flex items-center gap-2 ${
            focusIdx === 3
              ? 'bg-[#8B5CF6] border-white text-white scale-105 shadow-[0_0_24px_rgba(139,92,246,0.65)]'
              : 'bg-[#11111B]/85 border-white/20 text-[#F4F4F5] hover:border-white/40'
          }`}
        >
          <ArrowLeft className="w-4 h-4" />
          {tr('Voltar ao modo desktop (B / Esc)', 'Back to Desktop Mode (B / Esc)')}
        </button>
      </div>

      {/* Centro / Rodapé de Ação Grande */}
      <div className="relative z-10 px-8 pb-8 space-y-6 max-w-5xl">
        <div className="space-y-2">
          <div className="text-sm font-semibold uppercase tracking-[0.2em] text-[#A78BFA]">
            LARP {larp_validation.build_info?.version ?? '—'} · {translateValue('console', eff.console.value, lang)}
          </div>
          <h1 className="text-4xl md:text-5xl font-black tracking-tight text-white">
            Grand Theft Auto VI
          </h1>
          <p className="text-base text-[#D4D4D8]">
            {translateValue('resolution', eff.resolution.value, lang)} ·{' '}
            {translateValue('frame_rate', eff.frame_rate.value, lang)} ·{' '}
            {translateValue('upscaler', eff.upscaler.value, lang)} (
            {translateValue('upscaler_mode', eff.upscaler_mode.value, lang)}) ·{' '}
            {translateValue('display_mode', eff.display_mode.value, lang)}
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-4">
          <button
            type="button"
            disabled={busy}
            onClick={handlePlayOrStop}
            className={`px-12 py-5 rounded-2xl text-2xl font-black tracking-wider text-white flex items-center gap-3 transition-all ${
              running_status.running
                ? 'bg-rose-600 hover:bg-rose-500'
                : 'nexus-play-glow'
            } ${focusIdx === 0 ? 'ring-4 ring-white scale-105' : ''}`}
          >
            {running_status.running ? (
              <>
                <Square className="w-7 h-7 fill-current" />
                {tr('ENCERRAR', 'STOP')}
              </>
            ) : (
              <>
                <Play className="w-7 h-7 fill-current" />
                {tr('JOGAR (A)', 'PLAY (A)')}
              </>
            )}
          </button>

          <button
            type="button"
            disabled={busy || running_status.running}
            onClick={() => cycleProfile(1)}
            className={`px-6 py-5 rounded-2xl text-base font-bold bg-[#11111B]/90 border backdrop-blur-md text-white flex items-center gap-3 transition-all ${
              focusIdx === 1
                ? 'border-[#8B5CF6] ring-2 ring-[#A78BFA] scale-105'
                : 'border-white/20 hover:border-white/40'
            }`}
          >
            <Layers className="w-5 h-5 text-[#A78BFA]" />
            <span>Perfil: {activeProfile?.name ?? config.active_profile_id}</span>
            <span className="text-xs px-2 py-0.5 rounded bg-white/10">LB / RB</span>
          </button>

          <button
            type="button"
            onClick={() => onExitRoomMode('graphics')}
            className={`px-6 py-5 rounded-2xl text-base font-bold bg-[#11111B]/90 border backdrop-blur-md text-[#D4D4D8] hover:text-white flex items-center gap-2.5 transition-all ${
              focusIdx === 2
                ? 'border-[#8B5CF6] ring-2 ring-[#A78BFA] scale-105'
                : 'border-white/20 hover:border-white/40'
            }`}
          >
            <Sliders className="w-5 h-5 text-[#A78BFA]" />
            <span>Gráficos</span>
          </button>
        </div>

        <div className="text-xs text-[#A1A1AA]">
          Navegação: Direcional / Setas para mover · A / Enter para confirmar · LB/RB para trocar perfil · B / Esc para sair do Modo Sala.
        </div>
      </div>
    </div>
  );
}
