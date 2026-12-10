import { useEffect, useMemo, useState } from 'react';
import {
  AlertTriangle,
  Cpu,
  Gauge,
  HardDrive,
  Info,
  RotateCcw,
  Save,
  Search,
  Sparkles,
} from 'lucide-react';
import { OptiScalerPanel } from '../components/OptiScalerPanel';
import { ChoiceButtons } from '../components/ui/ChoiceButtons';
import { RangeSlider } from '../components/ui/RangeSlider';
import { SegmentedControl } from '../components/ui/SegmentedControl';
import { StatusBadge } from '../components/ui/StatusBadge';
import { ToggleSwitch } from '../components/ui/ToggleSwitch';
import { useI18n } from '../i18n';
import { GRAPHICS_CATEGORY_LABELS_EN, translateGraphicsItem } from '../lib/graphicsI18n';
import { formatSource, translateValue } from '../lib/labels';
import { api, formatError } from '../lib/tauri';
import type {
  AllIniSettings,
  AppSnapshot,
  DiagnosticsReport,
  SettingOptionMeta,
} from '../types/api';

interface GraphicsPageProps {
  snapshot: AppSnapshot;
  ini: AllIniSettings | null;
  diagnostics: DiagnosticsReport | null;
  running: boolean;
  onRefresh: () => Promise<void>;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
  onAskModal: (opts: { title: string; body: string; onConfirm?: () => Promise<void> }) => void;
}

type CategoryId =
  | 'tela'
  | 'desempenho'
  | 'upscaling'
  | 'geracao_quadros'
  | 'qualidade'
  | 'memoria'
  | 'hud'
  | 'avancadas'
  | 'experimentais';

const CATEGORIES: { id: CategoryId; label: string; labelEn: string }[] = [
  { id: 'tela', label: 'Tela e resolução', labelEn: 'Display & resolution' },
  { id: 'desempenho', label: 'Desempenho', labelEn: 'Performance' },
  { id: 'upscaling', label: 'Upscaling', labelEn: 'Upscaling' },
  { id: 'geracao_quadros', label: 'Geração de quadros', labelEn: 'Frame Generation' },
  { id: 'qualidade', label: 'Qualidade gráfica', labelEn: 'Graphics quality' },
  { id: 'memoria', label: 'Memória e streaming', labelEn: 'Memory & streaming' },
  { id: 'hud', label: 'HUD e câmera', labelEn: 'HUD & camera' },
  { id: 'avancadas', label: 'Configurações avançadas', labelEn: 'Advanced settings' },
  { id: 'experimentais', label: 'Experimentais', labelEn: 'Experimental' },
];

function mapItemToCategory(item: SettingOptionMeta): CategoryId {
  if (item.category === 'experimentais' || item.is_experimental) return 'experimentais';
  if (item.category === 'hud') return 'hud';
  if (item.category === 'memoria') return 'memoria';
  if (item.key === 'resolution' || item.key === 'display_mode' || item.key === 'console') {
    return 'tela';
  }
  if (item.key === 'frame_rate' || item.key === 'reflex' || item.key === 'perf_overlay') {
    return 'desempenho';
  }
  if (item.key.startsWith('upscaler')) return 'upscaling';
  if (item.key.startsWith('frame_generat')) return 'geracao_quadros';
  if (item.category === 'essenciais' || item.key === 'texture_detail') return 'qualidade';
  if (item.category === 'runtime_only') return 'avancadas';
  return 'avancadas';
}

interface DynamicImpactResult {
  gpu: number;
  cpu: number;
  vram: number;
  latency: number;
  vramWarning: boolean;
  gpuWarning: boolean;
  cpuWarning: boolean;
  crossNote: string | null;
}

function computeDynamicImpact(
  item: SettingOptionMeta,
  rawSelected: string,
  snapshot: AppSnapshot,
  diagnostics: DiagnosticsReport | null,
  lang: string,
): DynamicImpactResult {
  const txt = `${item.key} ${item.perf_impact_pt}`.toLowerCase();
  const val = (rawSelected || item.default_value || 'default').trim().toLowerCase();
  let gpu = txt.includes('muito alto') ? 5 : txt.includes('gpu') || txt.includes('alto') ? 4 : txt.includes('médio') ? 3 : 1; // i18n-internal
  let cpu = txt.includes('cpu') ? 4 : txt.includes('frame_rate') ? 3 : 1; // i18n-internal
  let vram = txt.includes('vram') || txt.includes('texture') || txt.includes('budget') ? 5 : txt.includes('muito alto') ? 4 : 2; // i18n-internal
  let latency = txt.includes('frame_generat') || txt.includes('reflex') || txt.includes('latência') ? 4 : 1; // i18n-internal

  // Ajuste dinâmico pelo valor atualmente selecionado
  if (item.key === 'console') {
    if (val === 'series-x') {
      gpu = 5;
      vram = 5;
    } else {
      gpu = 2;
      vram = 2;
    }
  } else if (item.key === 'resolution') {
    if (val.includes('2560') || val.includes('3840')) {
      gpu = 5;
      vram = 5;
    } else if (val.includes('1920')) {
      gpu = 4;
      vram = 4;
    } else if (val.includes('1664')) {
      gpu = 3;
      vram = 3;
    } else if (val.includes('1280')) {
      gpu = 2;
      vram = 2;
    }
  } else if (item.key === 'upscaler_mode') {
    if (val === 'native' || val === 'ultra quality') {
      gpu = 5;
      vram = 4;
    } else if (val === 'quality') {
      gpu = 4;
      vram = 3;
    } else if (val === 'balanced') {
      gpu = 3;
      vram = 2;
    } else if (val.includes('performance')) {
      gpu = 2;
      vram = 2;
    }
  } else if (item.key === 'frame_generation') {
    if (val === 'off') {
      gpu = 1;
      vram = 1;
      latency = 1;
    } else if (val === '2x') {
      gpu = 2;
      vram = 3;
      latency = 3;
    } else if (val === '3x') {
      gpu = 3;
      vram = 4;
      latency = 4;
    } else if (val === '4x' || val === '5x' || val === '6x') {
      gpu = 4;
      vram = 5;
      latency = 5;
    }
  } else if (item.key === 'texture_detail') {
    vram = val === 'full' ? 5 : val === '1 level down' ? 3 : 2;
  } else if (item.key === 'object_detail_distance' || item.key === 'lod_scale' || item.key === 'grass_lod') {
    const n = parseFloat(val);
    if (!Number.isNaN(n)) {
      cpu = n >= 1.5 ? 5 : n >= 1 ? 4 : n <= 0.5 ? 2 : 3;
      gpu = n >= 1.5 ? 5 : n >= 1 ? 4 : 2;
    }
  } else if (val === 'off' || val === '0' || val === 'low' || val === 'false') {
    gpu = Math.max(1, gpu - 2);
    vram = Math.max(1, vram - 2);
  } else if (val === 'high' || val === 'ultra' || val === 'veryhigh' || val === 'on') {
    gpu = Math.min(5, gpu + 1);
    vram = Math.min(5, vram + 1);
  }

  // Cruzamento real com hardware e último play.log
  const agg = diagnostics?.telemetry.aggregates;
  const peakVram = agg?.peak_vram_mb ?? 0;
  const budgetVram = diagnostics?.telemetry.vram_budget_mb ?? snapshot.hardware.gpu.vram_mb;
  const peakShared = agg?.peak_shared_ram_mb ?? 0;
  const avgGpuBusy = agg?.avg_gpu_busy_pct ?? 0;
  const vramPressure = budgetVram > 0 ? peakVram / budgetVram : 0;

  const isEn = lang === 'en-US';
  const vramTight = snapshot.hardware.gpu.vram_mb <= 8500 && (vramPressure >= 0.85 || peakShared >= 800 || peakVram === 0);
  const vramWarning = vram >= 4 && vramTight;
  const gpuWarning = gpu >= 4 && avgGpuBusy >= 90;
  const cpuWarning = cpu >= 4 && (agg?.avg_fps ?? 0) > 0 && avgGpuBusy < 85;

  let crossNote: string | null = null;
  if (vramWarning && agg?.peak_vram_mb) {
    crossNote = isEn
      ? `Cross-check with last session (${peakVram}/${budgetVram} MB VRAM, ${peakShared} MB PCIe shared): high VRAM setting on your ${Math.round(snapshot.hardware.gpu.vram_mb / 1024)} GB GPU — raising this risks stutters or 2 FPS stalls.`
      : `Cruzamento com seu último log (${peakVram}/${budgetVram} MB VRAM, ${peakShared} MB PCIe compartilhado): opção sensível em VRAM na sua GPU de ${Math.round(snapshot.hardware.gpu.vram_mb / 1024)} GB — manter baixa evita quedas bruscas.`;
  } else if (gpuWarning) {
    crossNote = isEn
      ? `Cross-check with last session (GPU ${avgGpuBusy}% busy at ${agg?.avg_fps?.toFixed(1) ?? '?'} FPS): reducing this option directly improves base FPS.`
      : `Cruzamento com seu último log (GPU a ${avgGpuBusy}% de carga com ${agg?.avg_fps?.toFixed(1) ?? '?'} FPS): reduzir esta opção dá ganho direto no FPS base.`;
  } else if (cpuWarning) {
    crossNote = isEn
      ? `Cross-check with last session (GPU at ${avgGpuBusy}% < 85%): lowering this helps relieve CPU draw/preparation bottleneck.`
      : `Cruzamento com seu último log (GPU com folga em ${avgGpuBusy}%): aliviar esta opção reduz draws e gargalo de CPU.`;
  } else if (vramWarning) {
    crossNote = isEn
      ? `Hardware check: ${Math.round(snapshot.hardware.gpu.vram_mb / 1024)} GB VRAM detected — prefer conservative values here to avoid WDDM spillover.`
      : `Cruzamento com seu hardware (${Math.round(snapshot.hardware.gpu.vram_mb / 1024)} GB VRAM): prefira valores conservadores aqui para evitar estouro de VRAM.`;
  }

  return { gpu, cpu, vram, latency, vramWarning, gpuWarning, cpuWarning, crossNote };
}

export function GraphicsPage({
  snapshot,
  ini,
  diagnostics,
  running,
  onRefresh,
  onToast,
  onAskModal,
}: GraphicsPageProps) {
  const { lang, tr } = useI18n();
  const [schema, setSchema] = useState<SettingOptionMeta[]>([]);
  const [activeCategory, setActiveCategory] = useState<CategoryId>('tela');
  const [search, setSearch] = useState('');
  const [onlyModified, setOnlyModified] = useState(false);
  const [draft, setDraft] = useState<Record<string, string>>({});
  const [inspectedKey, setInspectedKey] = useState<string>('console');
  const [saving, setSaving] = useState(false);

  const { effective_settings: eff, config, profiles } = snapshot;
  const activeProfile = profiles.find((p) => p.id === config.active_profile_id);

  useEffect(() => {
    api.getGraphicsSchema().then(setSchema).catch((e) => onToast('error', formatError(e)));
  }, [onToast]);

  const initialValues = useMemo(() => {
    const map: Record<string, string> = {};
    for (const item of schema) {
      let val: string | undefined;
      if (item.file === 'settings.ini' && ini) {
        val =
          ini.settings_ini[item.section]?.[item.key] ??
          (item.legacy_key ? ini.settings_ini[item.section]?.[item.legacy_key] : undefined);
      } else if (item.file === 'options.ini' && ini) {
        val = ini.options_ini[item.key];
      } else if (item.file === 'menu_style.ini' && ini) {
        val = ini.menu_style_ini[item.key];
      }

      // Garante sincronia exata com a Fonte Única de Verdade (`effective_settings`) para chaves principais
      if (!val || val.trim() === '') {
        if (item.key === 'console') val = eff.console.value;
        else if (item.key === 'frame_rate') val = eff.frame_rate.value;
        else if (item.key === 'stream_budget') val = eff.stream_budget.value;
        else if (item.key === 'display_mode') val = eff.display_mode.value;
        else if (item.key === 'perf_overlay') val = eff.perf_overlay.value;
      }
      map[item.key] = val ?? item.default_value;
    }
    return map;
  }, [ini, schema, eff]);

  useEffect(() => {
    setDraft(initialValues);
  }, [initialValues]);

  const dirtyKeys = useMemo(
    () => Object.keys(draft).filter((k) => draft[k] !== initialValues[k]),
    [draft, initialValues],
  );

  const visibleItems = useMemo(() => {
    const q = search.trim().toLowerCase();
    return schema.filter((item) => {
      if (!q && mapItemToCategory(item) !== activeCategory) return false;
      if (q) {
        const hit =
          item.label_pt.toLowerCase().includes(q) ||
          item.key.toLowerCase().includes(q) ||
          item.description_pt.toLowerCase().includes(q);
        if (!hit) return false;
      }
      if (onlyModified) {
        const cur = draft[item.key] ?? item.default_value;
        if (cur === item.default_value || cur === 'default' || cur === '') return false;
      }
      return true;
    });
  }, [schema, activeCategory, search, onlyModified, draft]);

  const inspectedItem = useMemo(
    () =>
      schema.find((s) => s.key === inspectedKey) ??
      visibleItems[0] ??
      schema[0] ??
      null,
    [schema, inspectedKey, visibleItems],
  );

  async function handleSave() {
    try {
      setSaving(true);
      const settings_picture: Record<string, string> = {};
      const settings_untested: Record<string, string> = {};
      const settings_layer: Record<string, string> = {};
      const options_ini: Record<string, string> = {};
      const menu_style_ini: Record<string, string> = {};

      for (const item of schema) {
        if (item.runtime_only) continue;
        const val = draft[item.key];
        if (val === undefined) continue;
        if (item.file === 'settings.ini') {
          if (item.section === 'picture') settings_picture[item.key] = val;
          else if (item.section === 'untested') settings_untested[item.key] = val;
          else if (item.section === 'layer') settings_layer[item.key] = val;
        } else if (item.file === 'options.ini') {
          options_ini[item.key] = val;
          if (item.key === 'stream_budget') menu_style_ini.stream_budget = val;
          if (item.key === 'frame_rate') settings_picture.frame_rate = val;
        } else if (item.file === 'menu_style.ini') {
          menu_style_ini[item.key] = val;
        }
      }

      await api.saveGraphicsSettings({
        settings_picture,
        settings_untested,
        settings_layer,
        options_ini,
        menu_style_ini,
      });
      await onRefresh();
      onToast('success', tr('Configurações gráficas gravadas com sucesso.', 'Graphics settings saved successfully.'));
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setSaving(false);
    }
  }

  function renderControl(item: SettingOptionMeta) {
    const val = draft[item.key] ?? item.default_value;
    const setVal = (next: string) => {
      setInspectedKey(item.key);
      setDraft((d) => ({ ...d, [item.key]: next }));
    };

    if (item.runtime_only) {
      return (
        <span className="text-xs px-2.5 py-1 rounded-lg bg-white/5 text-[#A1A1AA] border border-white/10">
          {tr('Ajuste apenas dentro do jogo (F9 / F12)', 'Adjust inside the game only (F9 / F12)')}
        </span>
      );
    }

    if (item.key === 'upscaler_sharpening' && val !== 'default' && !Number.isNaN(Number(val))) {
      return (
        <div className="space-y-2">
          <RangeSlider
            value={Number(val)}
            min={0}
            max={1}
            step={0.05}
            onChange={(n) => setVal(n.toFixed(2))}
            disabled={running}
          />
          <button
            type="button"
            onClick={() => setVal('default')}
            className="text-xs text-[#A78BFA] hover:underline"
          >
            {tr('Voltar para Padrão do jogo', 'Reset to Game Default')}
          </button>
        </div>
      );
    }

    if (item.value_type === 'enum' && item.choices.length > 0 && item.choices.length <= 4) {
      return (
        <SegmentedControl
          size="sm"
          value={val}
          disabled={running}
          onChange={setVal}
          options={item.choices.map((c) => ({
            value: c,
            label: translateValue(item.key, c, lang),
          }))}
        />
      );
    }

    if (item.value_type === 'enum' && item.choices.length > 4) {
      return (
        <ChoiceButtons
          compact
          value={val}
          disabled={running}
          onChange={setVal}
          options={item.choices.map((c) => ({
            value: c,
            label: translateValue(item.key, c, lang),
          }))}
        />
      );
    }

    if (item.value_type === 'bool') {
      const isOn = val === '1' || val === 'on' || val === 'true';
      return (
        <div className="w-56">
            <ToggleSwitch
            checked={isOn}
            disabled={running}
            onChange={(next) => setVal(next ? 'on' : 'off')}
            label={isOn ? tr('Ativado', 'On') : tr('Desativado', 'Off')}
          />
        </div>
      );
    }

    return (
      <div className="flex items-center gap-2">
        <input
          type="text"
          value={val}
          disabled={running}
          onFocus={() => setInspectedKey(item.key)}
          onChange={(e) => setVal(e.target.value)}
          placeholder={item.default_value || tr('Padrão', 'Default')}
          className="w-52 bg-[#09090F] border border-white/15 focus:border-[#8B5CF6] rounded-xl px-3 py-2 text-sm text-[#F4F4F5] outline-none"
        />
        {val !== item.default_value && (
          <button
            type="button"
            onClick={() => setVal(item.default_value)}
            className="text-xs text-[#A1A1AA] hover:text-white"
          >
            {tr('Padrão', 'Default')}
          </button>
        )}
      </div>
    );
  }

  return (
    <div className="space-y-5 w-full">
      {activeCategory === 'geracao_quadros' && <OptiScalerPanel key={config.larp_dir} running={running} />}
      {/* Barra superior AAA com Perfil Efetivo, Busca e Ações */}
      <div className="nexus-panel rounded-2xl p-4 flex flex-wrap items-center justify-between gap-4">
        <div className="space-y-1">
          <div className="flex flex-wrap items-center gap-2.5">
            <h2 className="text-xl font-bold text-[#F4F4F5]">{tr('Configurações Gráficas', 'Graphics Settings')}</h2>
            <StatusBadge tone={eff.profile_in_sync ? 'success' : 'warning'}>
              {eff.profile_in_sync
                ? `${tr('Sincronizado com', 'Synced with')} "${activeProfile?.name ?? config.active_profile_id}"`
                : tr('Personalizado / divergente do perfil', 'Custom / diverged from profile')}
            </StatusBadge>
            {dirtyKeys.length > 0 && (
              <StatusBadge tone="purple">{dirtyKeys.length} {tr('alteração(ões) pendente(s)', 'pending change(s)')}</StatusBadge>
            )}
          </div>
          <p className="text-xs text-[#A1A1AA]">
            {tr('Efetivo atual', 'Current effective')}: <strong>{translateValue('console', draft.console ?? eff.console.value, lang)}</strong> ·{' '}
            <strong>{translateValue('resolution', draft.resolution ?? eff.resolution.value, lang)}</strong> ·{' '}
            <strong>{translateValue('frame_rate', draft.frame_rate ?? eff.frame_rate.value, lang)}</strong> ·{' '}
            <strong>{translateValue('upscaler', draft.upscaler ?? eff.upscaler.value, lang)}</strong>
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2.5">
          {!eff.profile_in_sync && activeProfile && (
            <button
              type="button"
              disabled={running || saving}
              onClick={async () => {
                await api.activateProfile(activeProfile.id);
                await onRefresh();
                onToast(
                  'success',
                  tr(`Perfil "${activeProfile.name}" aplicado aos INIs.`, `Profile "${activeProfile.name}" applied to INIs.`),
                );
              }}
              className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#FBBF24]/15 border border-[#FBBF24]/35 text-[#FBBF24] hover:bg-[#FBBF24]/25"
            >
              {tr(`Reaplicar "${activeProfile.name}"`, `Reapply "${activeProfile.name}"`)}
            </button>
          )}
          <button
            type="button"
            disabled={running || saving}
            onClick={() =>
              onAskModal({
                title: tr('Restaurar todas as opções gráficas para o padrão?', 'Restore all graphics options to default?'),
                body: tr(
                  'Redefine settings.ini e options.ini para os padrões do LARP preservando comentários e chaves extras.',
                  'Resets settings.ini and options.ini back to LARP defaults while preserving comments and extra keys.',
                ),
                onConfirm: async () => {
                  await api.resetAllGraphicsDefaults();
                  await onRefresh();
                  onToast('info', tr('Configurações gráficas restauradas para o padrão.', 'Graphics settings restored to defaults.'));
                },
              })
            }
            className="px-3.5 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 hover:border-white/25 text-[#D4D4D8] flex items-center gap-1.5"
          >
            <RotateCcw className="w-3.5 h-3.5" />
            {tr('Restaurar padrão', 'Restore default')}
          </button>
          <button
            type="button"
            disabled={running || saving || dirtyKeys.length === 0}
            onClick={handleSave}
            className="nexus-play-glow px-5 py-2 rounded-xl text-sm font-semibold text-white flex items-center gap-2 disabled:opacity-40"
          >
            <Save className="w-4 h-4" />
            {saving ? tr('Salvando...', 'Saving...') : tr('Aplicar alterações', 'Apply changes')}
          </button>
        </div>
      </div>

      {/* Painel Rápido de Recursos Essenciais: Ray Tracing Master, Motion Blur, AMD Anti-Lag 2 e XeSS */}
      {(() => {
        const rtOff =
          draft.rt_directional_shadows === 'low' &&
          draft.rt_local_shadows === 'low' &&
          draft.rt_lod_light_shadows === 'off' &&
          draft.rt_dynamic_shadows === 'off';
        const rtHigh =
          draft.rt_lod_light_shadows === 'on' &&
          draft.rt_dynamic_shadows === 'on';
        const rtMode = rtOff ? 'low' : rtHigh ? 'on' : 'default';
        return (
          <div className="nexus-surface rounded-2xl p-3.5 grid grid-cols-1 md:grid-cols-3 gap-3 text-xs">
            <div className="bg-[#09090F] border border-white/10 rounded-xl p-2.5 flex items-center justify-between gap-2">
              <div>
                <div className="font-semibold text-white">Ray Tracing (RT Shadows / BVH)</div>
                <div className="text-[11px] text-[#A1A1AA]">
                  {tr('Controla sombras RT + BVH em lote', 'Batch controls RT shadows + BVH')}
                </div>
              </div>
              <SegmentedControl
                size="sm"
                value={rtMode}
                disabled={running}
                onChange={(v) => {
                  if (v === 'low') {
                    setDraft((d) => ({
                      ...d,
                      rt_directional_shadows: 'low',
                      rt_local_shadows: 'low',
                      rt_lod_light_shadows: 'off',
                      rt_dynamic_shadows: 'off',
                      bvh_quality: 'low',
                    }));
                  } else if (v === 'on') {
                    setDraft((d) => ({
                      ...d,
                      rt_directional_shadows: 'high',
                      rt_local_shadows: 'high',
                      rt_lod_light_shadows: 'on',
                      rt_dynamic_shadows: 'on',
                      bvh_quality: 'high',
                    }));
                  } else {
                    setDraft((d) => ({
                      ...d,
                      rt_directional_shadows: 'default',
                      rt_local_shadows: 'default',
                      rt_lod_light_shadows: 'default',
                      rt_dynamic_shadows: 'default',
                      bvh_quality: 'default',
                    }));
                  }
                }}
                options={[
                  { value: 'low', label: tr('Mínimo/Off', 'Low/Off') },
                  { value: 'default', label: tr('Padrão', 'Default') },
                  { value: 'on', label: tr('Ativo', 'On') },
                ]}
              />
            </div>

            <div className="bg-[#09090F] border border-white/10 rounded-xl p-2.5 flex items-center justify-between gap-2">
              <div>
                <div className="font-semibold text-white">Motion Blur</div>
                <div className="text-[11px] text-[#A1A1AA]">
                  {tr('Desfoque de movimento da câmera', 'Camera & object motion blur')}
                </div>
              </div>
              <SegmentedControl
                size="sm"
                value={draft.motion_blur ?? 'default'}
                disabled={running}
                onChange={(v) => setDraft((d) => ({ ...d, motion_blur: v }))}
                options={[
                  { value: 'off', label: tr('Desligado', 'Off') },
                  { value: 'default', label: tr('Padrão', 'Default') },
                  { value: 'on', label: tr('Ligado', 'On') },
                ]}
              />
            </div>

            <div className="bg-[#09090F] border border-white/10 rounded-xl p-2.5 flex items-center justify-between gap-2">
              <ToggleSwitch
                checked={config.amd_antilag2}
                disabled={running}
                onChange={async (v) => {
                  try {
                    await api.saveLauncherConfig({ ...config, amd_antilag2: v });
                    await onRefresh();
                    onToast(
                      'success',
                      v
                        ? tr('AMD Anti-Lag 2 ativado (`LARP_ANTILAG2=1` quando FG Off).', 'AMD Anti-Lag 2 enabled (`LARP_ANTILAG2=1`).')
                        : tr('AMD Anti-Lag 2 desativado.', 'AMD Anti-Lag 2 disabled.'),
                    );
                  } catch (e) {
                    onToast('error', formatError(e));
                  }
                }}
                label="AMD Anti-Lag 2 (`LARP_ANTILAG2`)"
                description={tr('Baixa latência Radeon (quando FG está em Off)', 'Radeon low-latency driver pacing (when FG Off)')}
              />
            </div>
          </div>
        );
      })()}

      {/* Explicação clara de FPS Base vs Frame Generation vs Contador F9 */}
      {activeCategory === 'desempenho' || activeCategory === 'geracao_quadros' ? (
        <div className="rounded-2xl bg-indigo-500/10 border border-indigo-400/25 px-4 py-3 text-xs text-indigo-200 flex items-start gap-2.5">
          <Info className="w-4 h-4 shrink-0 mt-0.5 text-indigo-300" />
          <div>
            {tr(
              'Diferença importante: Limite de FPS define o teto da simulação; Monitor de desempenho (F9) alterna contador/telemetria; Geração de quadros (DLSS, FSR ou Intel XeSS na edição AMD) multiplica quadros apresentados, mas aumenta latência se Reflex / Anti-Lag 2 não estiver ativo.',
              'Key distinction: Frame Rate Cap sets the simulation cap; F9 Overlay toggles telemetry; Frame Generation (DLSS, FSR, or Intel XeSS on AMD edition) inserts generated frames, increasing latency unless NVIDIA Reflex / AMD Anti-Lag 2 is active.',
            )}
          </div>
        </div>
      ) : null}

      {/* Layout Split-Pane AAA: Esquerda Categorias + Opções / Direita Inspetor Sticky */}
      <div className="grid grid-cols-1 lg:grid-cols-12 gap-5 items-start">
        {/* Coluna Esquerda (8/12) */}
        <div className="lg:col-span-8 space-y-4">
          {/* Busca + Categorias */}
          <div className="nexus-surface rounded-2xl p-3 space-y-3">
            <div className="flex flex-wrap items-center gap-3">
              <div className="relative flex-1 min-w-[220px]">
                <Search className="w-4 h-4 text-[#A1A1AA] absolute left-3 top-1/2 -translate-y-1/2" />
                <input
                  type="text"
                  value={search}
                  onChange={(e) => setSearch(e.target.value)}
                  placeholder={tr(
                    'Buscar configuração gráfica (ex.: resolução, DLSS, XeSS, motion blur, ray tracing)...',
                    'Search graphics option (e.g. resolution, DLSS, XeSS, motion blur, ray tracing)...',
                  )}
                  className="w-full bg-[#09090F] border border-white/10 focus:border-[#8B5CF6] rounded-xl pl-9 pr-3 py-2 text-sm text-[#F4F4F5] outline-none"
                />
              </div>
              <label className="flex items-center gap-2 text-xs text-[#D4D4D8] cursor-pointer px-2">
                <input
                  type="checkbox"
                  checked={onlyModified}
                  onChange={(e) => setOnlyModified(e.target.checked)}
                  className="accent-[#8B5CF6]"
                />
                {tr('Apenas modificadas', 'Modified only')}
              </label>
            </div>

            {!search.trim() && (
              <div className="flex flex-wrap gap-1.5">
                {CATEGORIES.map((c) => {
                  const active = activeCategory === c.id;
                  return (
                    <button
                      key={c.id}
                      type="button"
                      onClick={() => setActiveCategory(c.id)}
                      className={`px-3 py-1.5 rounded-xl text-xs font-semibold transition-all ${
                        active
                          ? 'bg-[#8B5CF6] text-white shadow-[0_0_12px_rgba(139,92,246,0.4)]'
                          : 'bg-[#09090F] text-[#A1A1AA] hover:text-white border border-white/10'
                      }`}
                    >
                      {lang === 'en-US' ? GRAPHICS_CATEGORY_LABELS_EN[c.id] ?? c.label : c.label}
                    </button>
                  );
                })}
              </div>
            )}
          </div>

          {/* Lista limpa estilo menu de jogo */}
          <div className="nexus-surface rounded-2xl divide-y divide-white/[0.06] overflow-hidden">
            {visibleItems.length === 0 ? (
              <div className="p-8 text-center text-sm text-[#A1A1AA]">
                {tr('Nenhuma configuração encontrada nesta categoria/filtro.', 'No settings found in this category/filter.')}
              </div>
            ) : (
              visibleItems.map((item) => {
                const isSelected = inspectedItem?.key === item.key;
                const isDirty = draft[item.key] !== initialValues[item.key];
                const trItem = translateGraphicsItem(item, lang);
                return (
                  <div
                    key={item.key}
                    onMouseEnter={() => setInspectedKey(item.key)}
                    onFocus={() => setInspectedKey(item.key)}
                    onClick={() => setInspectedKey(item.key)}
                    className={`p-4 flex flex-col xl:flex-row xl:items-center justify-between gap-4 transition-colors ${
                      isSelected ? 'bg-[#8B5CF6]/[0.09]' : 'hover:bg-white/[0.025]'
                    }`}
                  >
                    <div className="space-y-1 min-w-0">
                      <div className="flex flex-wrap items-center gap-2">
                        <span className="text-sm font-semibold text-[#F4F4F5]">{trItem.label}</span>
                        {isDirty && (
                          <span className="text-[11px] font-semibold px-2 py-0.5 rounded bg-[#8B5CF6]/25 text-[#A78BFA]">
                            {tr('Alterado', 'Modified')}
                          </span>
                        )}
                        {item.requires_restart && (
                          <span className="text-[11px] px-2 py-0.5 rounded bg-amber-500/15 text-amber-300">
                            {tr('Reinício', 'Restart')}
                          </span>
                        )}
                        {item.is_experimental && (
                          <span className="text-[11px] px-2 py-0.5 rounded bg-rose-500/15 text-rose-300">
                            Experimental
                          </span>
                        )}
                      </div>
                      <div className="text-xs text-[#A1A1AA] line-clamp-2">{trItem.description}</div>
                    </div>

                    <div className="shrink-0">{renderControl(item)}</div>
                  </div>
                );
              })
            )}
          </div>
        </div>

        {/* Coluna Direita Sticky (4/12): Inspetor Contextual + Telemetria Real da Última Sessão */}
        <aside className="lg:col-span-4 lg:sticky lg:top-4 space-y-4">
          {inspectedItem && (() => {
            const trInspected = translateGraphicsItem(inspectedItem, lang);
            return (
              <div className="nexus-panel rounded-2xl p-5 space-y-4">
                <div className="flex items-start justify-between gap-2">
                  <div>
                    <div className="text-xs font-semibold uppercase tracking-wider text-[#A78BFA] flex items-center gap-1.5">
                      <Sparkles className="w-3.5 h-3.5" /> {tr('Inspetor de Opção', 'Option Inspector')}
                    </div>
                    <h3 className="text-lg font-bold text-white mt-1">{trInspected.label}</h3>
                  </div>
                  <StatusBadge tone="neutral">{inspectedItem.min_version}+</StatusBadge>
                </div>

                <p className="text-sm text-[#D4D4D8] leading-relaxed">
                  {trInspected.description}
                </p>

                {trInspected.riskNote && (
                  <div className="rounded-xl bg-rose-500/10 border border-rose-500/30 p-3 text-xs text-rose-200 flex items-start gap-2">
                    <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5" />
                    <span>{trInspected.riskNote}</span>
                  </div>
                )}

                {/* Barras dinâmicas de impacto (cruzadas com valor escolhido, GPU e play.log) */}
                <div className="space-y-2.5 pt-1">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-xs font-semibold uppercase tracking-wider text-[#A1A1AA]">
                      {tr('Impacto real estimado (seu PC + log)', 'Dynamic impact (PC + logs)')}
                    </span>
                    <StatusBadge tone="purple">
                      {Math.round(snapshot.hardware.gpu.vram_mb / 1024) || '?'} GB VRAM
                    </StatusBadge>
                  </div>
                  {(() => {
                    const selectedVal = draft[inspectedItem.key] ?? inspectedItem.default_value;
                    const s = computeDynamicImpact(inspectedItem, selectedVal, snapshot, diagnostics, lang);
                    return (
                      <>
                        <div className="grid grid-cols-2 gap-2.5 text-xs">
                          {[
                            { label: 'GPU', score: s.gpu, warn: s.gpuWarning, color: s.gpuWarning ? 'bg-amber-400' : 'bg-[#8B5CF6]' },
                            { label: 'VRAM', score: s.vram, warn: s.vramWarning, color: s.vramWarning ? 'bg-rose-400' : 'bg-[#6366F1]' },
                            { label: 'CPU', score: s.cpu, warn: s.cpuWarning, color: s.cpuWarning ? 'bg-amber-400' : 'bg-[#34D399]' },
                            { label: tr('Latência', 'Latency'), score: s.latency, warn: false, color: 'bg-[#FBBF24]' },
                          ].map((bar) => (
                            <div
                              key={bar.label}
                              className={`bg-[#09090F] rounded-xl p-2.5 border ${
                                bar.warn ? 'border-amber-400/45' : 'border-white/10'
                              }`}
                            >
                              <div className="flex justify-between text-[#D4D4D8] mb-1.5">
                                <span>{bar.label}</span>
                                <span className={bar.warn ? 'text-amber-300 font-semibold' : 'text-[#A1A1AA]'}>
                                  {bar.score}/5
                                </span>
                              </div>
                              <div className="h-1.5 rounded-full bg-white/10 overflow-hidden">
                                <div className={`h-full transition-all duration-200 ${bar.color}`} style={{ width: `${bar.score * 20}%` }} />
                              </div>
                            </div>
                          ))}
                        </div>
                        {s.crossNote && (
                          <div className="rounded-xl bg-amber-500/10 border border-amber-400/35 px-3 py-2 text-[11px] text-amber-200 leading-relaxed">
                            {s.crossNote}
                          </div>
                        )}
                      </>
                    );
                  })()}
                </div>

                <div className="rounded-xl bg-[#09090F] border border-white/10 p-3 space-y-1.5 text-xs">
                  <div className="flex justify-between">
                    <span className="text-[#A1A1AA]">{tr('Valor selecionado:', 'Selected value:')}</span>
                    <span className="font-semibold text-white">
                      {translateValue(inspectedItem.key, draft[inspectedItem.key] ?? inspectedItem.default_value, lang)}
                    </span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-[#A1A1AA]">{tr('Chave técnica / INI:', 'Technical key / INI:')}</span>
                    <code className="text-[#A78BFA]">
                      {inspectedItem.file} → {inspectedItem.key}
                    </code>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-[#A1A1AA]">{tr('Aplicação:', 'Apply mode:')}</span>
                    <span className="text-[#D4D4D8]">{trInspected.applyMode}</span>
                  </div>
                  {inspectedItem.key === 'console' && (
                    <div className="flex justify-between">
                      <span className="text-[#A1A1AA]">{tr('Origem efetiva:', 'Effective source:')}</span>
                      <span className="text-[#D4D4D8]">{formatSource(eff.console.source, lang)}</span>
                    </div>
                  )}
                </div>
              </div>
            );
          })()}

          {/* Medições reais observadas na última sessão (nunca estimativas fictícias!) */}
          <div className="nexus-surface rounded-2xl p-4 space-y-3">
            <div className="text-xs font-semibold uppercase tracking-wider text-[#A1A1AA] flex items-center gap-1.5">
              <Gauge className="w-4 h-4 text-[#A78BFA]" /> {tr('Medido nos logs da última sessão', 'Measured in last session logs')}
            </div>
            {diagnostics?.telemetry.aggregates.sample_count ? (
              <div className="grid grid-cols-2 gap-2.5 text-xs">
                <div className="p-2.5 rounded-xl bg-[#09090F] border border-white/10">
                  <div className="text-[#A1A1AA]">{tr('FPS médio / último', 'Avg / Last FPS')}</div>
                  <div className="text-sm font-bold text-[#F4F4F5] mt-0.5">
                    {diagnostics.telemetry.aggregates.avg_fps?.toFixed(1) ?? '—'} /{' '}
                    {diagnostics.telemetry.last_fps?.toFixed(1) ?? '—'} fps
                  </div>
                </div>
                <div className="p-2.5 rounded-xl bg-[#09090F] border border-white/10">
                  <div className="text-[#A1A1AA]">{tr('Pico VRAM / Orçamento', 'Peak VRAM / Budget')}</div>
                  <div className="text-sm font-bold text-[#F4F4F5] mt-0.5">
                    {diagnostics.telemetry.aggregates.peak_vram_mb ?? '—'} /{' '}
                    {diagnostics.telemetry.vram_budget_mb ?? '—'} MB
                  </div>
                </div>
                <div className="p-2.5 rounded-xl bg-[#09090F] border border-white/10">
                  <div className="text-[#A1A1AA]">{tr('Uso GPU médio', 'Avg GPU Load')}</div>
                  <div className="text-sm font-bold text-[#F4F4F5] mt-0.5 flex items-center gap-1">
                    <Cpu className="w-3.5 h-3.5 text-[#34D399]" />
                    {diagnostics.telemetry.aggregates.avg_gpu_busy_pct ?? '—'}%
                  </div>
                </div>
                <div className="p-2.5 rounded-xl bg-[#09090F] border border-white/10">
                  <div className="text-[#A1A1AA]">{tr('RAM compartilhada pico', 'Peak Shared RAM')}</div>
                  <div className="text-sm font-bold text-[#F4F4F5] mt-0.5 flex items-center gap-1">
                    <HardDrive className="w-3.5 h-3.5 text-[#6366F1]" />
                    {diagnostics.telemetry.aggregates.peak_shared_ram_mb ?? '—'} MB
                  </div>
                </div>
              </div>
            ) : (
              <div className="text-xs text-[#A1A1AA]">
                {tr('Indisponível — nenhuma sessão com telemetria foi executada ainda.', 'Unavailable — no session with telemetry logs has been run yet.')}
              </div>
            )}
          </div>
        </aside>
      </div>
    </div>
  );
}
