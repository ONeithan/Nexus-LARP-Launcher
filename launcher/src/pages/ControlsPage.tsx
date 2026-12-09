import { useEffect, useMemo, useRef, useState } from 'react';
import {
  Activity,
  AlertTriangle,
  BatteryCharging,
  Gamepad2,
  Info,
  Keyboard,
  RefreshCw,
  Save,
  Vibrate,
} from 'lucide-react';
import eightBitDoPurpleImg from '../assets/controllers/8bitdo-ultimate-24g-purple.png';
import dualShock4Ps4Img from '../assets/controllers/dualshock4-ps4.png';
import dualSensePs5Img from '../assets/controllers/dualsense-ps5.png';
import xboxSeriesImg from '../assets/controllers/xbox-series.png';
import { ChoiceButtons } from '../components/ui/ChoiceButtons';
import { SegmentedControl } from '../components/ui/SegmentedControl';
import { StatusBadge } from '../components/ui/StatusBadge';
import { ToggleSwitch } from '../components/ui/ToggleSwitch';
import { useI18n } from '../i18n';
import { api, formatError } from '../lib/tauri';
import type {
  AllIniSettings,
  AppSnapshot,
  ControllerLiveState,
  ControllersStatusReport,
  LarpValidation,
} from '../types/api';

interface ControlsPageProps {
  snapshot: AppSnapshot;
  ini: AllIniSettings | null;
  larpValidation: LarpValidation;
  controllers: ControllersStatusReport | null;
  running: boolean;
  onRefresh: () => Promise<void>;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
}

interface HotspotMeta {
  id: string;
  label: string;
  labelEn?: string;
  actionPt: string;
  actionEn: string;
  xPct: number;
  yPct: number;
  isPressed?: (s: ControllerLiveState) => boolean;
}

const ASYMMETRIC_HOTSPOTS: HotspotMeta[] = [
  { id: 'lb', label: 'LB', actionPt: 'Roda de armas / Atalho esquerdo', actionEn: 'Weapon wheel / Left bumper', xPct: 24, yPct: 14, isPressed: (s) => s.lb },
  { id: 'rb', label: 'RB', actionPt: 'Cobertura / Atalho direito', actionEn: 'Cover / Right bumper', xPct: 76, yPct: 14, isPressed: (s) => s.rb },
  { id: 'lt', label: 'LT', actionPt: 'Mirar / Frear / Ré', actionEn: 'Aim / Brake / Reverse', xPct: 22, yPct: 6, isPressed: (s) => s.lt > 0.12 },
  { id: 'rt', label: 'RT', actionPt: 'Atirar / Acelerar', actionEn: 'Shoot / Accelerate', xPct: 78, yPct: 6, isPressed: (s) => s.rt > 0.12 },
  {
    id: 'ls',
    label: 'Analógico Esquerdo / L3',
    labelEn: 'Left Stick / L3',
    actionPt: 'Movimento / Direção / Agachar (L3)',
    actionEn: 'Move / Steer / Crouch (L3)',
    xPct: 27,
    yPct: 35,
    isPressed: (s) => s.ls || Math.hypot(s.lx, s.ly) > 0.18,
  },
  {
    id: 'dpad',
    label: 'Direcional (D-Pad)',
    labelEn: 'D-Pad',
    actionPt: 'Rádio / Celular / Habilidades',
    actionEn: 'Radio / Phone / Abilities',
    xPct: 38,
    yPct: 54,
    isPressed: (s) => s.dpad_up || s.dpad_down || s.dpad_left || s.dpad_right,
  },
  { id: 'view', label: 'View', actionPt: 'Alterar modo de câmera', actionEn: 'Cycle camera mode', xPct: 43, yPct: 33, isPressed: (s) => s.back },
  { id: 'menu', label: 'Menu', actionPt: 'Menu de pausa e mapa', actionEn: 'Pause menu & map', xPct: 57, yPct: 33, isPressed: (s) => s.start },
  {
    id: 'rs',
    label: 'Analógico Direito / R3',
    labelEn: 'Right Stick / R3',
    actionPt: 'Câmera livre / Olhar para trás (R3)',
    actionEn: 'Free camera / Look behind (R3)',
    xPct: 61,
    yPct: 54,
    isPressed: (s) => s.rs || Math.hypot(s.rx, s.ry) > 0.18,
  },
  { id: 'y', label: 'Y', actionPt: 'Entrar / Sair de veículo', actionEn: 'Enter / Exit vehicle', xPct: 74, yPct: 24, isPressed: (s) => s.y },
  { id: 'x', label: 'X', actionPt: 'Pular / Escalar / Trocar arma', actionEn: 'Jump / Climb / Swap weapon', xPct: 67.5, yPct: 34, isPressed: (s) => s.x },
  { id: 'b', label: 'B', actionPt: 'Recarregar / Cancelar', actionEn: 'Reload / Cancel', xPct: 80.5, yPct: 34, isPressed: (s) => s.b },
  { id: 'a', label: 'A', actionPt: 'Correr / Confirmar', actionEn: 'Sprint / Confirm', xPct: 74, yPct: 43, isPressed: (s) => s.a },
];

const SYMMETRIC_PS_HOTSPOTS: HotspotMeta[] = [
  { id: 'lb', label: 'L1', actionPt: 'Roda de armas / Atalho esquerdo', actionEn: 'Weapon wheel / L1', xPct: 25, yPct: 12, isPressed: (s) => s.lb },
  { id: 'rb', label: 'R1', actionPt: 'Cobertura / Atalho direito', actionEn: 'Cover / R1', xPct: 75, yPct: 12, isPressed: (s) => s.rb },
  {
    id: 'dpad',
    label: 'Direcional (D-Pad)',
    labelEn: 'D-Pad',
    actionPt: 'Rádio / Celular / Habilidades',
    actionEn: 'Radio / Phone / Abilities',
    xPct: 26,
    yPct: 35,
    isPressed: (s) => s.dpad_up || s.dpad_down || s.dpad_left || s.dpad_right,
  },
  {
    id: 'ls',
    label: 'Analógico Esquerdo / L3',
    labelEn: 'Left Stick / L3',
    actionPt: 'Movimento / Direção / Agachar (L3)',
    actionEn: 'Move / Steer / Crouch (L3)',
    xPct: 37,
    yPct: 54,
    isPressed: (s) => s.ls || Math.hypot(s.lx, s.ly) > 0.18,
  },
  {
    id: 'rs',
    label: 'Analógico Direito / R3',
    labelEn: 'Right Stick / R3',
    actionPt: 'Câmera livre / Olhar para trás (R3)',
    actionEn: 'Free camera / Look behind (R3)',
    xPct: 63,
    yPct: 54,
    isPressed: (s) => s.rs || Math.hypot(s.rx, s.ry) > 0.18,
  },
  { id: 'view', label: 'Create / Share', actionPt: 'Alterar câmera', actionEn: 'Cycle camera', xPct: 32, yPct: 19, isPressed: (s) => s.back },
  { id: 'menu', label: 'Options', actionPt: 'Menu de pausa e mapa', actionEn: 'Pause menu & map', xPct: 68, yPct: 19, isPressed: (s) => s.start },
  { id: 'y', label: 'Triângulo', labelEn: 'Triangle', actionPt: 'Entrar / Sair de veículo', actionEn: 'Enter / Exit vehicle', xPct: 74, yPct: 25, isPressed: (s) => s.y },
  { id: 'x', label: 'Quadrado', labelEn: 'Square', actionPt: 'Pular / Escalar', actionEn: 'Jump / Climb', xPct: 67.5, yPct: 35, isPressed: (s) => s.x },
  { id: 'b', label: 'Bola', labelEn: 'Circle', actionPt: 'Recarregar / Cancelar', actionEn: 'Reload / Cancel', xPct: 80.5, yPct: 35, isPressed: (s) => s.b },
  { id: 'a', label: 'X (Cross)', actionPt: 'Correr / Confirmar', actionEn: 'Sprint / Confirm', xPct: 74, yPct: 45, isPressed: (s) => s.a },
];

const KB_BINDINGS: { key: string; label: string; labelEn: string }[] = [
  { key: 'move_up', label: 'Mover para frente', labelEn: 'Move forward' },
  { key: 'move_down', label: 'Mover para trás', labelEn: 'Move backward' },
  { key: 'move_left', label: 'Mover para esquerda', labelEn: 'Move left' },
  { key: 'move_right', label: 'Mover para direita', labelEn: 'Move right' },
  { key: 'sprint', label: 'Correr (A)', labelEn: 'Sprint (A)' },
  { key: 'jump', label: 'Pular / Escalar (X)', labelEn: 'Jump / Climb (X)' },
  { key: 'reload', label: 'Recarregar (B)', labelEn: 'Reload (B)' },
  { key: 'enter_vehicle', label: 'Entrar / Sair veículo (Y)', labelEn: 'Enter / Exit vehicle (Y)' },
  { key: 'interact', label: 'Interagir', labelEn: 'Interact' },
  { key: 'weapon_wheel', label: 'Roda de armas (LB)', labelEn: 'Weapon wheel (LB)' },
  { key: 'cover', label: 'Cobertura (RB)', labelEn: 'Cover (RB)' },
  { key: 'crouch', label: 'Agachar (L3)', labelEn: 'Crouch (L3)' },
  { key: 'look_behind', label: 'Olhar para trás (R3)', labelEn: 'Look behind (R3)' },
  { key: 'focus', label: 'Habilidade especial (L3+R3)', labelEn: 'Special ability (L3+R3)' },
  { key: 'view', label: 'Câmera (View)', labelEn: 'Camera (View)' },
  { key: 'pause', label: 'Pausa (Menu)', labelEn: 'Pause (Menu)' },
  { key: 'map', label: 'Mapa', labelEn: 'Map' },
  { key: 'aim_key', label: 'Mirar (tecla aux. LT)', labelEn: 'Aim (aux LT key)' },
  { key: 'shoot_key', label: 'Atirar (tecla aux. RT)', labelEn: 'Shoot (aux RT key)' },
];

function StickPad({ label, x, y, pressed }: { label: string; x: number; y: number; pressed: boolean }) {
  return (
    <div className="bg-[#09090F] border border-white/10 rounded-xl p-3 flex flex-col items-center gap-2">
      <div className="text-xs font-semibold text-[#D4D4D8]">{label}</div>
      <div className="relative w-20 h-20 rounded-full bg-[#11111B] border border-white/15 flex items-center justify-center">
        <div className="absolute inset-x-0 top-1/2 h-px bg-white/10" />
        <div className="absolute inset-y-0 left-1/2 w-px bg-white/10" />
        <div
          className={`w-4 h-4 rounded-full transition-transform duration-75 ${
            pressed ? 'bg-[#34D399] shadow-[0_0_12px_#34D399]' : 'bg-[#8B5CF6] shadow-[0_0_10px_#8B5CF6]'
          }`}
          style={{
            transform: `translate(${(x * 28).toFixed(1)}px, ${(-y * 28).toFixed(1)}px)`,
          }}
        />
      </div>
      <div className="text-[11px] font-mono text-[#A1A1AA]">
        X:{x.toFixed(2)} Y:{y.toFixed(2)} {pressed ? '· CLICK' : ''}
      </div>
    </div>
  );
}

export function ControlsPage({
  snapshot,
  ini,
  larpValidation,
  controllers,
  running,
  onRefresh,
  onToast,
}: ControlsPageProps) {
  const { lang, tr } = useI18n();
  const isEn = lang === 'en-US';
  const { config } = snapshot;
  const [subTab, setSubTab] = useState<'gamepad' | 'kbm'>('gamepad');
  const [visualModel, setVisualModel] = useState(
    config.controller_visual_profile || '8bitdo-ultimate-24g-purple',
  );
  const [testMode, setTestMode] = useState(false);
  const [selectedSlot, setSelectedSlot] = useState(0);
  const [liveState, setLiveState] = useState<ControllerLiveState | null>(null);
  const [hoveredHotspot, setHoveredHotspot] = useState<HotspotMeta>(ASYMMETRIC_HOTSPOTS[0]);

  const [ctrl, setCtrl] = useState<Record<string, string>>({});
  const [menu, setMenu] = useState<Record<string, string>>({});
  const [saving, setSaving] = useState(false);
  const pollRef = useRef<number | null>(null);

  useEffect(() => {
    if (!ini) return;
    setCtrl({ ...ini.controls_ini });
    setMenu({
      controls: ini.menu_style_ini.controls ?? 'auto',
      prompts: ini.menu_style_ini.prompts ?? 'auto',
      ds_triggers: ini.menu_style_ini.ds_triggers ?? '1',
      ds_lightbar: ini.menu_style_ini.ds_lightbar ?? '1',
      ds_haptics: ini.menu_style_ini.ds_haptics ?? '1',
      haptics_gain: ini.menu_style_ini.haptics_gain ?? '8.0',
    });
  }, [ini]);

  useEffect(() => {
    if (controllers?.controllers[0]) {
      setSelectedSlot(controllers.controllers[0].slot);
    }
  }, [controllers]);

  useEffect(() => {
    if (!testMode) {
      setLiveState(null);
      if (pollRef.current) clearInterval(pollRef.current);
      return;
    }
    const tick = () => {
      api.pollControllerLive(selectedSlot).then(setLiveState).catch(() => {});
    };
    tick();
    pollRef.current = window.setInterval(tick, 45);
    return () => {
      if (pollRef.current) clearInterval(pollRef.current);
    };
  }, [testMode, selectedSlot]);

  const duplicateKeys = useMemo(() => {
    const used = new Map<string, string[]>();
    for (const b of KB_BINDINGS) {
      const val = (ctrl[b.key] ?? '').trim().toUpperCase();
      if (!val || val === 'NONE') continue;
      const arr = used.get(val) ?? [];
      arr.push(isEn ? b.labelEn : b.label);
      used.set(val, arr);
    }
    return Array.from(used.entries()).filter(([, labels]) => labels.length > 1);
  }, [ctrl, isEn]);

  async function handleSaveAll() {
    try {
      setSaving(true);
      await api.saveControlsSettings(ctrl, menu);
      if (visualModel !== config.controller_visual_profile) {
        await api.saveLauncherConfig({ ...config, controller_visual_profile: visualModel });
      }
      await onRefresh();
      onToast('success', tr('Preferências de controles e mapa KB+M gravados.', 'Controller preferences & KB+M bindings saved.'));
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setSaving(false);
    }
  }

  async function runVibration(left: number, right: number) {
    try {
      await api.testControllerVibration(selectedSlot, left, right, 380);
      onToast('info', tr('Pulso de vibração enviado ao controle ativo.', 'Vibration pulse sent to active controller.'));
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  const activeCtrl =
    controllers?.controllers.find((c) => c.slot === selectedSlot) ??
    controllers?.controllers[0] ??
    null;

  const currentControllerAsset =
    visualModel === 'xbox'
      ? { src: xboxSeriesImg, alt: 'Controle Xbox Series', hotspots: ASYMMETRIC_HOTSPOTS }
      : visualModel === 'dualsense'
      ? { src: dualSensePs5Img, alt: 'Controle PlayStation DualSense', hotspots: SYMMETRIC_PS_HOTSPOTS }
      : visualModel === 'ds4'
      ? { src: dualShock4Ps4Img, alt: 'Controle PlayStation DualShock 4', hotspots: SYMMETRIC_PS_HOTSPOTS }
      : { src: eightBitDoPurpleImg, alt: 'Controle 8BitDo Ultimate 2.4G Roxo', hotspots: ASYMMETRIC_HOTSPOTS };

  return (
    <div className="space-y-5 w-full min-w-0">
      {/* Header sem corte horizontal */}
      <div className="nexus-panel rounded-2xl p-4 flex flex-wrap items-center justify-between gap-3 min-w-0">
        <div className="min-w-0">
          <h2 className="text-xl font-bold text-[#F4F4F5]">{tr('Central de Controles e Entrada', 'Controls & Input Hub')}</h2>
          <p className="text-xs text-[#A1A1AA] truncate">
            {tr('XInput nativo ativo · Hotplug compatível · Fonte KB+M:', 'Native XInput active · Hotplug ready · KB+M source:')}{' '}
            <code className="text-[#A78BFA]">{ini?.controls_source ?? 'controls.ini'}</code>
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2.5 shrink-0">
          <SegmentedControl
            size="sm"
            value={subTab}
            onChange={(v) => setSubTab(v as 'gamepad' | 'kbm')}
            options={[
              { value: 'gamepad', label: tr('Controle Visual & Teste', 'Visual Controller & Live Test') },
              { value: 'kbm', label: tr('Teclado e Mouse (controls.ini)', 'Keyboard & Mouse (controls.ini)') },
            ]}
          />
          <button
            type="button"
            disabled={running || saving}
            onClick={handleSaveAll}
            className="nexus-play-glow px-4 py-2 rounded-xl text-xs font-semibold text-white flex items-center gap-1.5 disabled:opacity-40"
          >
            <Save className="w-4 h-4" />
            {saving ? tr('Salvando...', 'Saving...') : tr('Salvar configurações', 'Save settings')}
          </button>
        </div>
      </div>

      {subTab === 'gamepad' && (
        <div className="grid grid-cols-1 xl:grid-cols-12 gap-5 items-start min-w-0">
          {/* Palco Esquerdo */}
          <div className="xl:col-span-7 nexus-panel rounded-3xl p-4 sm:p-5 space-y-4 min-w-0">
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div className="flex flex-wrap items-center gap-2 min-w-0">
                <span className="text-xs font-semibold uppercase tracking-wider text-[#A1A1AA]">
                  {tr('Modelo visual:', 'Visual model:')}
                </span>
                <ChoiceButtons
                  compact
                  value={visualModel}
                  onChange={setVisualModel}
                  options={[
                    { value: '8bitdo-ultimate-24g-purple', label: tr('8BitDo Roxo', '8BitDo Purple') },
                    { value: 'xbox', label: 'Xbox Series' },
                    { value: 'dualsense', label: 'DualSense' },
                    { value: 'ds4', label: 'DualShock 4' },
                  ]}
                />
              </div>
              <button
                type="button"
                onClick={() => setTestMode((v) => !v)}
                className={`px-3 py-1.5 rounded-xl text-xs font-semibold border flex items-center gap-1.5 transition-all shrink-0 ${
                  testMode
                    ? 'bg-[#34D399]/20 border-[#34D399]/50 text-[#34D399] shadow-[0_0_16px_rgba(52,211,153,0.25)]'
                    : 'bg-[#09090F] border-white/15 text-[#F4F4F5] hover:border-[#8B5CF6]'
                }`}
              >
                <Activity className="w-3.5 h-3.5" />
                {testMode ? tr('Modo de Teste: ATIVO', 'Live Test: ACTIVE') : tr('Testar em Tempo Real', 'Live Input Test')}
              </button>
            </div>

            {/* Palco central com imagem real transparente oficial */}
            <div className="relative rounded-2xl bg-[radial-gradient(circle_at_50%_45%,rgba(139,92,246,0.22),rgba(9,9,15,0.96)_72%)] border border-white/10 p-6 flex items-center justify-center min-h-[320px]">
              <div className="relative w-full max-w-[520px]">
                <img
                  src={currentControllerAsset.src}
                  alt={currentControllerAsset.alt}
                  className="w-full h-auto drop-shadow-[0_24px_38px_rgba(0,0,0,0.75)] select-none"
                />
                {currentControllerAsset.hotspots.map((hs) => {
                  const pressed = liveState?.connected && hs.isPressed?.(liveState);
                  const hovered = hoveredHotspot?.id === hs.id;
                  return (
                    <button
                      key={hs.id}
                      type="button"
                      onMouseEnter={() => setHoveredHotspot(hs)}
                      onFocus={() => setHoveredHotspot(hs)}
                      title={`${isEn && hs.labelEn ? hs.labelEn : hs.label}: ${isEn ? hs.actionEn : hs.actionPt}`}
                      style={{ left: `${hs.xPct}%`, top: `${hs.yPct}%` }}
                      className={`absolute -translate-x-1/2 -translate-y-1/2 rounded-full transition-all duration-100 ${
                        pressed
                          ? 'w-8 h-8 bg-[#34D399]/55 border-2 border-[#34D399] shadow-[0_0_20px_#34D399] scale-110'
                          : hovered
                          ? 'w-7 h-7 bg-[#8B5CF6]/45 border-2 border-[#A78BFA] shadow-[0_0_16px_#8B5CF6]'
                          : 'w-5 h-5 bg-white/10 border border-white/25 opacity-60 hover:opacity-100'
                      }`}
                    />
                  );
                })}
              </div>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
              <div className="bg-[#09090F] border border-white/10 rounded-xl p-3.5">
                <div className="text-xs text-[#A78BFA] font-semibold">
                  {tr('Botão selecionado no palco', 'Selected stage button')}
                </div>
                <div className="text-sm font-bold text-white mt-0.5">
                  {isEn && hoveredHotspot.labelEn ? hoveredHotspot.labelEn : hoveredHotspot.label}
                </div>
                <div className="text-xs text-[#A1A1AA] mt-0.5">
                  {isEn ? hoveredHotspot.actionEn : hoveredHotspot.actionPt}
                </div>
              </div>
              <div className="bg-[#09090F] border border-white/10 rounded-xl p-3.5 flex items-center justify-between gap-2">
                <div className="min-w-0">
                  <div className="text-xs text-[#A78BFA] font-semibold flex items-center gap-1.5">
                    <Vibrate className="w-3.5 h-3.5 shrink-0" /> {tr('Vibração XInput', 'XInput Rumble')}
                  </div>
                  <div className="text-xs text-[#A1A1AA] mt-0.5">
                    {tr(`Pulso ao slot ${selectedSlot + 1}`, `Pulse slot ${selectedSlot + 1}`)}
                  </div>
                </div>
                <div className="flex gap-1.5 shrink-0">
                  <button
                    type="button"
                    disabled={!activeCtrl}
                    onClick={() => runVibration(52000, 0)}
                    className="px-2.5 py-1.5 rounded-lg text-xs bg-[#191927] border border-white/15 hover:border-[#8B5CF6] disabled:opacity-40"
                  >
                    Esq.
                  </button>
                  <button
                    type="button"
                    disabled={!activeCtrl}
                    onClick={() => runVibration(0, 52000)}
                    className="px-2.5 py-1.5 rounded-lg text-xs bg-[#191927] border border-white/15 hover:border-[#8B5CF6] disabled:opacity-40"
                  >
                    Dir.
                  </button>
                </div>
              </div>
            </div>

            {testMode && (
              <div className="rounded-2xl bg-[#09090F] border border-[#8B5CF6]/35 p-4 space-y-3">
                <div className="flex items-center justify-between">
                  <span className="text-xs font-semibold text-[#F4F4F5]">
                    Leitura ao vivo via XInput (Slot {selectedSlot + 1})
                  </span>
                  <StatusBadge tone={liveState?.connected ? 'success' : 'warning'}>
                    {liveState?.connected ? tr('Sinal XInput ativo', 'XInput signal active') : tr('Aguardando entrada...', 'Waiting for input...')}
                  </StatusBadge>
                </div>

                <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 items-center">
                  <StickPad
                    label={tr('Analógico Esq.', 'Left Stick')}
                    x={liveState?.lx ?? 0}
                    y={liveState?.ly ?? 0}
                    pressed={Boolean(liveState?.ls)}
                  />
                  <StickPad
                    label={tr('Analógico Dir.', 'Right Stick')}
                    x={liveState?.rx ?? 0}
                    y={liveState?.ry ?? 0}
                    pressed={Boolean(liveState?.rs)}
                  />
                  <div className="bg-[#11111B] border border-white/10 rounded-xl p-3 space-y-2">
                    <div className="flex justify-between text-xs">
                      <span>LT</span>
                      <span className="font-mono">{Math.round((liveState?.lt ?? 0) * 100)}%</span>
                    </div>
                    <div className="h-2.5 rounded-full bg-white/10 overflow-hidden">
                      <div
                        className="h-full bg-[#8B5CF6]"
                        style={{ width: `${Math.round((liveState?.lt ?? 0) * 100)}%` }}
                      />
                    </div>
                    <div className="flex justify-between text-xs pt-1">
                      <span>RT</span>
                      <span className="font-mono">{Math.round((liveState?.rt ?? 0) * 100)}%</span>
                    </div>
                    <div className="h-2.5 rounded-full bg-white/10 overflow-hidden">
                      <div
                        className="h-full bg-[#6366F1]"
                        style={{ width: `${Math.round((liveState?.rt ?? 0) * 100)}%` }}
                      />
                    </div>
                  </div>
                  <div className="bg-[#11111B] border border-white/10 rounded-xl p-3 text-xs space-y-1">
                    <div className="text-[#A1A1AA] font-semibold">{tr('Botões ativos', 'Active buttons')}</div>
                    <div className="font-mono text-[#34D399] min-h-[42px] break-words">
                      {liveState
                        ? [
                            liveState.a && 'A',
                            liveState.b && 'B',
                            liveState.x && 'X',
                            liveState.y && 'Y',
                            liveState.lb && 'LB',
                            liveState.rb && 'RB',
                            liveState.back && 'View',
                            liveState.start && 'Menu',
                            liveState.dpad_up && '↑',
                            liveState.dpad_down && '↓',
                            liveState.dpad_left && '←',
                            liveState.dpad_right && '→',
                          ]
                            .filter(Boolean)
                            .join(' ') || tr('Nenhum', 'None')
                        : '—'}
                    </div>
                  </div>
                </div>
              </div>
            )}
          </div>

          {/* Coluna Direita protegida contra overflow */}
          <div className="xl:col-span-5 space-y-4 min-w-0">
            <div className="nexus-panel rounded-2xl p-4 sm:p-5 space-y-4 min-w-0">
              <div className="flex items-center justify-between gap-2">
                <div className="text-sm font-bold text-[#F4F4F5] flex items-center gap-2 min-w-0">
                  <Gamepad2 className="w-4 h-4 text-[#A78BFA] shrink-0" />
                  <span className="truncate">{tr('Dispositivos Detectados no Windows', 'Detected Windows Devices')}</span>
                </div>
                <button
                  type="button"
                  onClick={onRefresh}
                  className="p-1.5 rounded-lg bg-[#09090F] border border-white/10 text-[#A1A1AA] hover:text-white shrink-0"
                  title={tr('Reescanear XInput', 'Rescan XInput')}
                >
                  <RefreshCw className="w-4 h-4" />
                </button>
              </div>

              {activeCtrl ? (
                <div className="rounded-xl bg-[#09090F] border border-[#34D399]/35 p-3.5 space-y-2">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <span className="text-sm font-bold text-white break-words">
                      {activeCtrl.display_name}
                    </span>
                    <StatusBadge tone="success">{tr('XInput Ativo', 'XInput Active')}</StatusBadge>
                  </div>
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-2 text-xs text-[#A1A1AA]">
                    <div>{tr('Conexão:', 'Connection:')} <strong className="text-[#F4F4F5]">{activeCtrl.connection_type}</strong></div>
                    <div className="flex items-center gap-1">
                      <BatteryCharging className="w-3.5 h-3.5 text-[#34D399]" />
                      {tr('Bateria:', 'Battery:')} <strong className="text-[#F4F4F5]">{activeCtrl.battery_level}</strong>
                    </div>
                  </div>
                </div>
              ) : (
                <div className="rounded-xl bg-[#09090F] border border-white/10 p-4 text-sm text-[#A1A1AA]">
                  Nenhum controle XInput ativo nos slots 1–4 neste momento.
                </div>
              )}

              <div className="rounded-xl bg-indigo-500/10 border border-indigo-400/25 p-3 text-xs text-indigo-200 flex items-start gap-2">
                <Info className="w-4 h-4 shrink-0 mt-0.5 text-indigo-300" />
                <div className="min-w-0 break-words">
                  <strong>XInput vs SDL3.dll:</strong>{' '}
                  {controllers?.sdl3_note ??
                    (larpValidation.sdl3_exists
                      ? 'bin\\SDL3.dll presente.'
                      : 'XInput nativo ativo para Xbox e 8BitDo sem precisar de SDL3.dll.')}
                </div>
              </div>
            </div>

            <div className="nexus-panel rounded-2xl p-4 sm:p-5 space-y-4 min-w-0">
              <div className="text-sm font-bold text-[#F4F4F5]">
                {tr('Modo de Entrada e Ícones (LARP)', 'Input Mode & Button Prompts (LARP)')}
              </div>

              <div className="space-y-2">
                <div className="text-xs font-semibold text-[#D4D4D8]">
                  {tr('Modo de entrada (`LARP_CONTROLS`)', 'Input mode (`LARP_CONTROLS`)')}
                </div>
                <SegmentedControl
                  size="sm"
                  value={menu.controls ?? 'auto'}
                  onChange={(v) => setMenu((m) => ({ ...m, controls: v }))}
                  options={[
                    { value: 'auto', label: tr('Automático', 'Automatic') },
                    { value: 'pad', label: tr('Somente Controle', 'Controller Only') },
                    { value: 'kb', label: tr('Teclado', 'Keyboard') },
                  ]}
                />
              </div>

              <div className="space-y-2">
                <div className="text-xs font-semibold text-[#D4D4D8]">
                  {tr('Ícones na tela (`LARP_PROMPTS`)', 'On-screen button prompts (`LARP_PROMPTS`)')}
                </div>
                <SegmentedControl
                  size="sm"
                  value={menu.prompts ?? 'auto'}
                  onChange={(v) => setMenu((m) => ({ ...m, prompts: v }))}
                  options={[
                    { value: 'auto', label: tr('Auto (boot)', 'Auto (boot)') },
                    { value: 'xbox', label: 'Xbox' },
                    { value: 'ps', label: 'PlayStation' },
                    { value: 'kb', label: tr('Teclado', 'Keyboard') },
                  ]}
                />
                <div className="text-xs text-[#FBBF24] bg-[#FBBF24]/10 border border-[#FBBF24]/25 rounded-xl p-2.5 break-words">
                  {isEn ? (
                    <>
                      Hotplug works in-game, but <code>Auto</code> locks prompts at boot. Choose <strong>Xbox</strong> to keep controller prompts visible permanently.
                    </>
                  ) : (
                    <>
                      Hotplug funciona em jogo, porém <code>Auto</code> fixa os ícones ao iniciar. Escolha <strong>Xbox</strong> para sempre manter botões de controle visíveis.
                    </>
                  )}
                </div>
              </div>

              <ToggleSwitch
                checked={config.warn_no_controller}
                onChange={async (checked) => {
                  await api.saveLauncherConfig({ ...config, warn_no_controller: checked });
                  await onRefresh();
                }}
                label={tr('Avisar ao clicar em JOGAR sem controle conectado', 'Warn on PLAY when no controller is connected')}
              />

              <div className="pt-2 border-t border-white/10 space-y-1">
                <div className="text-xs font-semibold text-[#A1A1AA]">
                  {tr('DualSense HID nativo (somente controle PS5 via USB/BT)', 'Native DualSense HID (PS5 controller over USB/BT only)')}
                </div>
                <ToggleSwitch
                  checked={(menu.ds_triggers ?? '1') === '1'}
                  onChange={(checked) =>
                    setMenu((m) => ({ ...m, ds_triggers: checked ? '1' : '0' }))
                  }
                  label={tr('Gatilhos adaptativos e haptics DualSense', 'DualSense adaptive triggers & haptics')}
                />
              </div>
            </div>
          </div>
        </div>
      )}

      {subTab === 'kbm' && (
        <div className="nexus-panel rounded-2xl p-5 space-y-4">
          <div className="rounded-xl bg-amber-500/10 border border-amber-500/30 p-3.5 text-xs text-amber-200 flex items-start gap-2.5">
            <Info className="w-4 h-4 shrink-0 mt-0.5 text-amber-300" />
            <div>
              {isEn ? (
                <>
                  <strong>About remapping:</strong> <code>controls.ini</code> remaps <strong>keyboard &amp; mouse</strong> inputs to virtual Xbox buttons only. LARP does not physically remap XInput/8BitDo gamepad buttons.
                </>
              ) : (
                <>
                  <strong>Sobre remapeamento:</strong> o <code>controls.ini</code> remapeia apenas <strong>teclado e mouse</strong> para botões virtuais Xbox. O LARP não remapeia botões de gamepads XInput/8BitDo fisicamente.
                </>
              )}
            </div>
          </div>

          {duplicateKeys.length > 0 && (
            <div className="rounded-xl bg-rose-500/15 border border-rose-500/30 p-3 text-xs text-rose-200 flex items-center gap-2">
              <AlertTriangle className="w-4 h-4 shrink-0" />
              <span>
                {tr('Teclas duplicadas:', 'Duplicate keys:')}{' '}
                {duplicateKeys.map(([k, labels]) => `${k} (${labels.join(' + ')})`).join('; ')}
              </span>
            </div>
          )}

          <div className="flex items-center gap-2 text-sm font-bold text-[#F4F4F5]">
            <Keyboard className="w-4 h-4 text-[#A78BFA]" />
            {tr('Mapeamento Teclado e Mouse (`controls.ini`)', 'Keyboard & Mouse Mapping (`controls.ini`)')}
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3">
            {KB_BINDINGS.map((b) => (
              <label
                key={b.key}
                className="flex items-center justify-between gap-3 bg-[#09090F] border border-white/10 rounded-xl px-3.5 py-2.5"
              >
                <span className="text-xs text-[#D4D4D8] truncate">{isEn ? b.labelEn : b.label}</span>
                <input
                  type="text"
                  value={ctrl[b.key] ?? ''}
                  disabled={running}
                  onChange={(e) => setCtrl((prev) => ({ ...prev, [b.key]: e.target.value }))}
                  placeholder="NONE"
                  className="w-28 bg-[#11111B] border border-white/15 focus:border-[#8B5CF6] rounded-lg px-2.5 py-1 text-xs font-mono text-white text-right outline-none"
                />
              </label>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
