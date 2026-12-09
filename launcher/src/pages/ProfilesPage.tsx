import { useState } from 'react';
import {
  Check,
  Columns2,
  Copy,
  Download,
  Edit3,
  Flame,
  Gauge,
  MonitorPlay,
  Plus,
  RotateCcw,
  ShieldCheck,
  Sliders,
  Sparkles,
  Trash2,
  Upload,
} from 'lucide-react';
import { Modal } from '../components/Modal';
import { ChoiceButtons } from '../components/ui/ChoiceButtons';
import { StatusBadge } from '../components/ui/StatusBadge';
import { useI18n } from '../i18n';
import { translateValue } from '../lib/labels';
import { api, formatError } from '../lib/tauri';
import type { EffectiveSettings, LaunchProfile } from '../types/api';

interface ProfilesPageProps {
  profiles: LaunchProfile[];
  activeProfileId: string;
  effective: EffectiveSettings;
  gpuVramMb?: number;
  running: boolean;
  onRefresh: () => Promise<void>;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
  onAskModal: (opts: { title: string; body: string; onConfirm?: () => Promise<void> }) => void;
}

function getProfileVisual(id: string, isEn: boolean) {
  switch (id) {
    case 'series-s-padrao':
      return {
        icon: MonitorPlay,
        tag: 'Series S',
        accent: 'from-[#8B5CF6]/25 to-[#6366F1]/10 border-[#8B5CF6]/45',
      };
    case 'series-x-padrao':
      return {
        icon: MonitorPlay,
        tag: 'Series X',
        accent: 'from-[#8B5CF6]/25 to-[#6366F1]/10 border-[#8B5CF6]/45',
      };
    case 'estabilidade':
    case 'series-x-estabilidade':
      return {
        icon: ShieldCheck,
        tag: id === 'series-x-estabilidade'
          ? isEn ? 'Stability · Series X' : 'Estabilidade · Series X'
          : isEn ? 'Stability · Series S' : 'Estabilidade · Series S',
        accent: 'from-emerald-500/20 to-teal-500/5 border-emerald-500/35',
      };
    case 'desempenho-maximo':
    case 'series-x-desempenho':
      return {
        icon: Flame,
        tag: id === 'series-x-desempenho' ? 'FPS Max · Series X' : 'FPS Max · Series S',
        accent: 'from-amber-500/20 to-orange-500/5 border-amber-500/35',
      };
    case 'equilibrado':
      return {
        icon: Gauge,
        tag: isEn ? 'Balanced' : 'Equilibrado',
        accent: 'from-sky-500/20 to-indigo-500/5 border-sky-500/35',
      };
    case 'qualidade-grafica':
      return {
        icon: Sparkles,
        tag: 'Series X · 12 GB+ VRAM',
        accent: 'from-fuchsia-500/20 to-violet-500/5 border-fuchsia-500/35',
      };
    case 'qualidade-series-s':
      return {
        icon: Sparkles,
        tag: isEn ? 'Quality · Series S' : 'Qualidade · Series S',
        accent: 'from-fuchsia-500/20 to-violet-500/5 border-fuchsia-500/35',
      };
    default:
      return {
        icon: Sliders,
        tag: isEn ? 'Custom' : 'Personalizado',
        accent: 'from-white/10 to-white/[0.02] border-white/15',
      };
  }
}

export function ProfilesPage({
  profiles,
  activeProfileId,
  effective,
  gpuVramMb = 0,
  running,
  onRefresh,
  onToast,
  onAskModal,
}: ProfilesPageProps) {
  const { lang, tr } = useI18n();
  const [editing, setEditing] = useState<LaunchProfile | null>(null);
  const [compareOpen, setCompareOpen] = useState(false);
  const [cmpA, setCmpA] = useState<string>(activeProfileId || profiles[0]?.id || '');
  const [cmpB, setCmpB] = useState<string>(
    profiles.find((p) => p.id !== activeProfileId)?.id ?? profiles[0]?.id ?? '',
  );
  const [consoleFilter, setConsoleFilter] = useState<'all' | 'series-s' | 'series-x'>('all');
  const [busy, setBusy] = useState(false);

  const PROFILE_NAME_EN: Record<string, string> = {
    'series-s-padrao': 'Series S Default',
    'desempenho-maximo': 'Max Performance (Series S)',
    equilibrado: 'Balanced (Series S)',
    'qualidade-series-s': 'Graphics Quality (Series S)',
    estabilidade: 'Stability (Series S)',
    'series-x-padrao': 'Series X Default',
    'qualidade-grafica': 'Graphics Quality (Series X)',
    'series-x-desempenho': 'Max Performance (Series X)',
    'series-x-estabilidade': 'Stability (Series X)',
    personalizado: 'Custom',
  };
  const PROFILE_DESC_EN: Record<string, string> = {
    'series-s-padrao': 'Recommended default: Xbox Series S, borderless fullscreen, balanced upscaling & low-latency pacing.',
    'desempenho-maximo': 'Maximum FPS and lowest VRAM usage (Series S, 720p, Performance upscaling, 1 level down textures).',
    equilibrado: 'Sharpness & safety balance for 8 GB GPUs (Series S, 1080p, Balanced upscaling).',
    'qualidade-series-s': 'High visual clarity for Series S (1080p, Quality upscaling, Full textures).',
    estabilidade: 'Conservative preset for maximum frame-pacing stability (Series S, 720p, 30 FPS, FG Off).',
    'series-x-padrao': 'Default Xbox Series X preset in borderless fullscreen at 1080p/1440p with Quality visuals.',
    'qualidade-grafica': 'Xbox Series X at 1440p with Quality upscaling & 2x Frame Generation (recommended for 12 GB+ VRAM).',
    'series-x-desempenho': 'Xbox Series X fidelity at 1080p with Balanced upscaling + 2x Frame Generation.',
    'series-x-estabilidade': 'Conservative Xbox Series X preset prioritizing steady frametime.',
    personalizado: 'Free editable profile without overwriting built-in defaults.',
  };
  const localizedName = (p: LaunchProfile) =>
    lang === 'en-US' ? PROFILE_NAME_EN[p.id] ?? p.name : p.name;
  const localizedDesc = (p: LaunchProfile) =>
    lang === 'en-US' ? PROFILE_DESC_EN[p.id] ?? p.description : p.description;

  async function handleActivate(id: string) {
    try {
      setBusy(true);
      await api.activateProfile(id);
      await onRefresh();
      onToast('success', tr('Perfil aplicado aos arquivos do LARP.', 'Profile applied to LARP files.'));
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleDuplicate(p: LaunchProfile) {
    const copy: LaunchProfile = {
      ...p,
      id: `custom-${Date.now()}`,
      name: `${p.name} (${tr('Cópia', 'Copy')})`,
      builtin: false,
    };
    try {
      await api.saveProfile(copy);
      await onRefresh();
      onToast('success', tr('Perfil duplicado.', 'Profile duplicated.'));
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  async function handleSaveEdit() {
    if (!editing) return;
    try {
      await api.saveProfile(editing);
      setEditing(null);
      await onRefresh();
      onToast('success', tr('Perfil salvo.', 'Profile saved.'));
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  async function handleExport(p: LaunchProfile) {
    const dest = await api.saveFile(tr('Exportar perfil JSON', 'Export profile JSON'), `${p.id}.json`, [
      { name: 'JSON', extensions: ['json'] },
    ]);
    if (!dest) return;
    try {
      await api.exportProfile(p, dest);
      onToast('success', tr('Perfil exportado.', 'Profile exported.'));
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  async function handleImport() {
    const src = await api.pickFile('Importar perfil JSON', [{ name: 'JSON', extensions: ['json'] }]);
    if (!src) return;
    try {
      await api.importProfile(src);
      await onRefresh();
      onToast('success', 'Perfil importado com sucesso.');
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  const profA = profiles.find((p) => p.id === cmpA) ?? profiles[0];
  const profB = profiles.find((p) => p.id === cmpB) ?? profiles[1] ?? profiles[0];

  return (
    <div className="space-y-6 w-full">
      <div className="nexus-panel rounded-2xl p-4 flex flex-wrap items-center justify-between gap-4">
        <div>
          <h2 className="text-xl font-bold text-[#F4F4F5]">{tr('Perfis de Execução', 'Launch Profiles')}</h2>
          <p className="text-xs text-[#A1A1AA]">
            {tr(
              'Presets especializados com identidade própria, comparação lado a lado e sincronização garantida nos arquivos INI.',
              'Tailored presets with side-by-side comparison and guaranteed INI synchronization.',
            )}
          </p>
        </div>

        <div className="flex flex-wrap gap-2">
          <button
            type="button"
            onClick={() => setCompareOpen((v) => !v)}
            className={`px-3.5 py-2 rounded-xl text-xs font-semibold border flex items-center gap-1.5 ${
              compareOpen
                ? 'bg-[#8B5CF6]/20 border-[#8B5CF6] text-white'
                : 'bg-[#191927] border-white/10 hover:border-white/25 text-[#F4F4F5]'
            }`}
          >
            <Columns2 className="w-3.5 h-3.5" />
            {compareOpen
              ? tr('Ocultar comparador', 'Hide comparison')
              : tr('Comparar perfis', 'Compare profiles')}
          </button>
          <button
            type="button"
            onClick={handleImport}
            className="px-3.5 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 hover:border-white/25 text-[#F4F4F5] flex items-center gap-1.5"
          >
            <Upload className="w-3.5 h-3.5" /> {tr('Importar JSON', 'Import JSON')}
          </button>
          <button
            type="button"
            onClick={() =>
              setEditing({
                id: `custom-${Date.now()}`,
                name: tr('Novo Perfil', 'New Profile'),
                description: tr('Configuração personalizada criada pelo usuário.', 'User-created custom configuration.'),
                builtin: false,
                console: consoleFilter === 'series-x' ? 'series-x' : 'series-s',
                resolution: '1280x720',
                frame_rate: '60',
                upscaler: 'dlss',
                upscaler_mode: 'balanced',
                upscaler_sharpening: 'default',
                frame_generation: 'off',
                frame_generator: 'dlss',
                reflex: 'on',
                texture_detail: 'full',
                display_mode: 'borderless',
                perf_overlay: '0',
                stream_budget: '2500',
                card_budget: '',
                nvapi_cvv: 'default',
                extra_picture: {},
              })
            }
            className="nexus-play-glow px-4 py-2 rounded-xl text-xs font-semibold text-white flex items-center gap-1.5"
          >
            <Plus className="w-4 h-4" /> {tr('Novo perfil', 'New profile')}
          </button>
        </div>
      </div>

      {/* Filtro de Console: Todos | Series S | Series X */}
      <div className="flex flex-wrap items-center gap-2">
        {(
          [
            { id: 'all', label: tr('Todos os Perfis', 'All Profiles') },
            { id: 'series-s', label: 'Xbox Series S' },
            { id: 'series-x', label: 'Xbox Series X' },
          ] as const
        ).map((tab) => (
          <button
            key={tab.id}
            type="button"
            onClick={() => setConsoleFilter(tab.id)}
            className={`px-3.5 py-1.5 rounded-xl text-xs font-semibold border transition-colors ${
              consoleFilter === tab.id
                ? 'bg-[#8B5CF6]/25 border-[#8B5CF6] text-white'
                : 'bg-[#11111B] border-white/10 text-[#A1A1AA] hover:text-white'
            }`}
          >
            {tab.label}
          </button>
        ))}
      </div>

      {/* Comparador Lado a Lado */}
      {compareOpen && profA && profB && (
        <div className="nexus-panel rounded-2xl p-5 space-y-4">
          <div className="grid grid-cols-1 sm:grid-cols-3 gap-3 items-center">
            <div className="text-sm font-bold text-[#F4F4F5]">{tr('Comparação Lado a Lado', 'Side-by-Side Comparison')}</div>
            <ChoiceButtons
              compact
              value={profA.id}
              onChange={setCmpA}
              options={profiles.map((p) => ({ value: p.id, label: localizedName(p) }))}
            />
            <ChoiceButtons
              compact
              value={profB.id}
              onChange={setCmpB}
              options={profiles.map((p) => ({ value: p.id, label: localizedName(p) }))}
            />
          </div>

          <div className="overflow-x-auto">
            <table className="w-full text-xs">
              <thead>
                <tr className="border-b border-white/10 text-[#A1A1AA]">
                  <th className="py-2 text-left">{tr('Parâmetro', 'Parameter')}</th>
                  <th className="py-2 text-left text-[#A78BFA]">{localizedName(profA)}</th>
                  <th className="py-2 text-left text-indigo-300">{localizedName(profB)}</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-white/[0.06]">
                {(
                  [
                    ['Console', 'console', profA.console, profB.console],
                    [tr('Resolução', 'Resolution'), 'resolution', profA.resolution, profB.resolution],
                    [tr('Limite FPS', 'FPS Cap'), 'frame_rate', profA.frame_rate, profB.frame_rate],
                    ['Upscaler', 'upscaler', profA.upscaler, profB.upscaler],
                    [tr('Modo Upscaler', 'Upscaler Mode'), 'upscaler_mode', profA.upscaler_mode, profB.upscaler_mode],
                    ['Frame Gen', 'frame_generation', profA.frame_generation, profB.frame_generation],
                    [tr('Texturas', 'Textures'), 'texture_detail', profA.texture_detail, profB.texture_detail],
                    ['Streaming', 'stream_budget', profA.stream_budget, profB.stream_budget],
                    [tr('Tela', 'Display'), 'display_mode', profA.display_mode, profB.display_mode],
                  ] as const
                ).map(([label, key, va, vb]) => {
                  const diff = va !== vb;
                  return (
                    <tr key={key} className={diff ? 'bg-[#8B5CF6]/[0.06]' : ''}>
                      <td className="py-2 text-[#A1A1AA]">{label}</td>
                      <td className="py-2 text-[#F4F4F5] font-medium">{translateValue(key, va, lang)}</td>
                      <td className="py-2 text-[#F4F4F5] font-medium">{translateValue(key, vb, lang)}</td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {/* Grid de Perfis com identidade individual */}
      <div className="grid grid-cols-1 lg:grid-cols-2 2xl:grid-cols-3 gap-4">
        {profiles
          .filter((p) => consoleFilter === 'all' || p.console === consoleFilter || p.id === 'personalizado')
          .map((p) => {
          const isSelected = p.id === activeProfileId;
          const isSynced = isSelected && effective.profile_in_sync;
          const vis = getProfileVisual(p.id, lang === 'en-US');
          const Icon = vis.icon;

          return (
            <div
              key={p.id}
              className={`rounded-2xl border p-5 flex flex-col justify-between gap-4 bg-gradient-to-br transition-all ${
                isSelected ? `${vis.accent} shadow-[0_0_24px_rgba(139,92,246,0.18)]` : 'from-[#191927]/75 to-[#11111B]/95 border-white/10'
              }`}
            >
              <div className="space-y-3">
                <div className="flex items-start justify-between gap-3">
                  <div className="flex items-center gap-3">
                    <div className="w-10 h-10 rounded-xl bg-[#09090F]/80 border border-white/15 flex items-center justify-center">
                      <Icon className="w-5 h-5 text-[#A78BFA]" />
                    </div>
                    <div>
                      <h3 className="text-base font-bold text-white">{localizedName(p)}</h3>
                      <div className="text-xs text-[#A1A1AA]">{vis.tag}</div>
                    </div>
                  </div>
                  {isSelected && (
                    <StatusBadge tone={isSynced ? 'success' : 'warning'}>
                      {isSynced ? tr('Ativo & sincronizado', 'Active & synced') : tr('Ativo (divergente)', 'Active (diverged)')}
                    </StatusBadge>
                  )}
                </div>

                <p className="text-xs text-[#D4D4D8] leading-relaxed">{localizedDesc(p)}</p>

                {p.console === 'series-x' && gpuVramMb > 0 && gpuVramMb <= 8500 && (
                  <div className="rounded-lg border border-amber-400/40 bg-amber-500/10 px-2.5 py-1.5 text-[11px] text-amber-200">
                    {tr(
                      'Aviso GPU <= 8 GB: Series X consome 9–12+ GB de VRAM e pode cair para 2–6 FPS. Prefira Series S neste hardware.',
                      '<= 8 GB GPU Warning: Series X requires 9–12+ GB VRAM and can drop to 2–6 FPS. Prefer Series S on this GPU.',
                    )}
                  </div>
                )}

                <div className="grid grid-cols-2 gap-2 text-xs bg-[#09090F]/80 border border-white/10 rounded-xl p-3">
                  <div>
                    <span className="text-[#A1A1AA]">Console:</span>{' '}
                    <strong className="text-white">{translateValue('console', p.console, lang)}</strong>
                  </div>
                  <div>
                    <span className="text-[#A1A1AA]">FPS:</span>{' '}
                    <strong className="text-white">{translateValue('frame_rate', p.frame_rate, lang)}</strong>
                  </div>
                  <div>
                    <span className="text-[#A1A1AA]">{tr('Resolução:', 'Resolution:')}</span>{' '}
                    <strong className="text-white">{translateValue('resolution', p.resolution, lang)}</strong>
                  </div>
                  <div>
                    <span className="text-[#A1A1AA]">Upscaler:</span>{' '}
                    <strong className="text-white">
                      {p.upscaler.toUpperCase()} ({translateValue('upscaler_mode', p.upscaler_mode, lang)})
                    </strong>
                  </div>
                  <div>
                    <span className="text-[#A1A1AA]">Frame Gen:</span>{' '}
                    <strong className="text-white">{translateValue('frame_generation', p.frame_generation, lang)}</strong>
                  </div>
                  <div>
                    <span className="text-[#A1A1AA]">Streaming:</span>{' '}
                    <strong className="text-white">{translateValue('stream_budget', p.stream_budget, lang)}</strong>
                  </div>
                </div>
              </div>

              <div className="flex flex-wrap items-center justify-between gap-2 pt-2 border-t border-white/10">
                <button
                  type="button"
                  disabled={busy || running}
                  onClick={() => handleActivate(p.id)}
                  className={`px-4 py-2 rounded-xl text-xs font-semibold flex items-center gap-1.5 transition-all disabled:opacity-40 ${
                    isSynced
                      ? 'bg-[#34D399]/15 text-[#34D399] border border-[#34D399]/35'
                      : 'bg-[#8B5CF6] hover:bg-[#7c4dff] text-white'
                  }`}
                >
                  <Check className="w-3.5 h-3.5" />
                  {isSynced
                    ? tr('Sincronizado', 'Synced')
                    : isSelected
                    ? tr('Reaplicar nos INIs', 'Reapply to INIs')
                    : tr('Ativar perfil', 'Activate profile')}
                </button>

                <div className="flex items-center gap-1">
                  <button
                    type="button"
                    onClick={() => setEditing({ ...p })}
                    title={tr('Editar', 'Edit')}
                    className="p-2 rounded-lg text-[#A1A1AA] hover:text-white hover:bg-white/10"
                  >
                    <Edit3 className="w-4 h-4" />
                  </button>
                  <button
                    type="button"
                    onClick={() => handleDuplicate(p)}
                    title={tr('Duplicar', 'Duplicate')}
                    className="p-2 rounded-lg text-[#A1A1AA] hover:text-white hover:bg-white/10"
                  >
                    <Copy className="w-4 h-4" />
                  </button>
                  <button
                    type="button"
                    onClick={() => handleExport(p)}
                    title={tr('Exportar JSON', 'Export JSON')}
                    className="p-2 rounded-lg text-[#A1A1AA] hover:text-white hover:bg-white/10"
                  >
                    <Download className="w-4 h-4" />
                  </button>
                  {p.builtin ? (
                    <button
                      type="button"
                      onClick={() =>
                        onAskModal({
                          title: tr(`Restaurar "${localizedName(p)}"?`, `Reset "${localizedName(p)}"?`),
                          body: tr('Restaura os valores recomendados originais deste perfil.', 'Restores original recommended values for this preset.'),
                          onConfirm: async () => {
                            await api.resetBuiltinProfile(p.id);
                            await onRefresh();
                            onToast('info', tr('Predefinição restaurada.', 'Preset restored.'));
                          },
                        })
                      }
                      title={tr('Restaurar original', 'Restore default')}
                      className="p-2 rounded-lg text-[#A1A1AA] hover:text-amber-300 hover:bg-white/10"
                    >
                      <RotateCcw className="w-4 h-4" />
                    </button>
                  ) : (
                    <button
                      type="button"
                      onClick={() =>
                        onAskModal({
                          title: tr(`Excluir "${p.name}"?`, `Delete "${p.name}"?`),
                          body: tr('Remove este perfil personalizado da lista.', 'Removes this custom profile from the list.'),
                          onConfirm: async () => {
                            await api.deleteProfile(p.id);
                            await onRefresh();
                            onToast('info', tr('Perfil excluído.', 'Profile deleted.'));
                          },
                        })
                      }
                      title={tr('Excluir', 'Delete')}
                      className="p-2 rounded-lg text-[#A1A1AA] hover:text-rose-400 hover:bg-white/10"
                    >
                      <Trash2 className="w-4 h-4" />
                    </button>
                  )}
                </div>
              </div>
            </div>
          );
        })}
      </div>

      {/* Modal de edição */}
      <Modal
        open={Boolean(editing)}
        title={editing ? `${tr('Editar Perfil:', 'Edit Profile:')} ${editing.name}` : ''}
        onClose={() => setEditing(null)}
        maxWidthClass="max-w-2xl"
        footer={
          <>
            <button
              type="button"
              onClick={() => setEditing(null)}
              className="px-4 py-2 rounded-xl text-sm text-[#A1A1AA]"
            >
              {tr('Cancelar', 'Cancel')}
            </button>
            <button
              type="button"
              onClick={handleSaveEdit}
              className="nexus-play-glow px-5 py-2 rounded-xl text-sm font-semibold text-white"
            >
              {tr('Salvar perfil', 'Save profile')}
            </button>
          </>
        }
      >
        {editing && (
          <div className="space-y-4 text-xs">
            <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
              <label className="space-y-1">
                <span className="text-[#A1A1AA]">{tr('Nome', 'Name')}</span>
                <input
                  value={editing.name}
                  onChange={(e) => setEditing({ ...editing, name: e.target.value })}
                  className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-white"
                />
              </label>
              <label className="space-y-1">
                <span className="text-[#A1A1AA]">Console</span>
                <select
                  value={editing.console}
                  onChange={(e) => setEditing({ ...editing, console: e.target.value })}
                  className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-white"
                >
                  <option value="series-s">Xbox Series S</option>
                  <option value="series-x">Xbox Series X</option>
                </select>
              </label>
              <label className="space-y-1">
                <span className="text-[#A1A1AA]">{tr('Resolução', 'Resolution')}</span>
                <select
                  value={editing.resolution}
                  onChange={(e) => setEditing({ ...editing, resolution: e.target.value })}
                  className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-white"
                >
                  {['default', '1280x720', '1664x936', '1920x1080', '2560x1440', '3440x1440', '3840x2160'].map((r) => (
                    <option key={r} value={r}>
                      {translateValue('resolution', r, lang)}
                    </option>
                  ))}
                </select>
              </label>
              <label className="space-y-1">
                <span className="text-[#A1A1AA]">{tr('Limite de FPS', 'FPS Cap')}</span>
                <select
                  value={editing.frame_rate}
                  onChange={(e) => setEditing({ ...editing, frame_rate: e.target.value })}
                  className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-white"
                >
                  <option value="30">30 FPS</option>
                  <option value="40">40 FPS</option>
                  <option value="60">60 FPS</option>
                </select>
              </label>
              <label className="space-y-1">
                <span className="text-[#A1A1AA]">Upscaler</span>
                <select
                  value={editing.upscaler}
                  onChange={(e) => setEditing({ ...editing, upscaler: e.target.value })}
                  className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-white"
                >
                  <option value="dlss">NVIDIA DLSS</option>
                  <option value="fsr3">AMD FSR 3</option>
                  <option value="xess">Intel XeSS</option>
                  <option value="taau">{tr('TAAU Nativo', 'Native TAAU')}</option>
                </select>
              </label>
              <label className="space-y-1">
                <span className="text-[#A1A1AA]">{tr('Modo Upscaler', 'Upscaler Mode')}</span>
                <select
                  value={editing.upscaler_mode}
                  onChange={(e) => setEditing({ ...editing, upscaler_mode: e.target.value })}
                  className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-white"
                >
                  <option value="quality">{tr('Qualidade', 'Quality')}</option>
                  <option value="balanced">{tr('Equilibrado', 'Balanced')}</option>
                  <option value="performance">{tr('Desempenho', 'Performance')}</option>
                </select>
              </label>
              <label className="space-y-1">
                <span className="text-[#A1A1AA]">{tr('Geração de quadros', 'Frame Generation')}</span>
                <select
                  value={editing.frame_generation}
                  onChange={(e) => setEditing({ ...editing, frame_generation: e.target.value })}
                  className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-white"
                >
                  <option value="off">{tr('Desativado', 'Off')}</option>
                  <option value="2x">2× (DLSS FG / FSR 3 FG)</option>
                </select>
              </label>
              <label className="space-y-1">
                <span className="text-[#A1A1AA]">Stream Budget (MB / default)</span>
                <input
                  value={editing.stream_budget}
                  onChange={(e) => setEditing({ ...editing, stream_budget: e.target.value })}
                  className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-white"
                />
              </label>
            </div>
            <label className="block space-y-1">
              <span className="text-[#A1A1AA]">{tr('Descrição', 'Description')}</span>
              <textarea
                rows={2}
                value={editing.description}
                onChange={(e) => setEditing({ ...editing, description: e.target.value })}
                className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-white"
              />
            </label>
          </div>
        )}
      </Modal>
    </div>
  );
}
