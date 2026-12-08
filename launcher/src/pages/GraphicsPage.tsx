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
import { ChoiceButtons } from '../components/ui/ChoiceButtons';
import { RangeSlider } from '../components/ui/RangeSlider';
import { SegmentedControl } from '../components/ui/SegmentedControl';
import { StatusBadge } from '../components/ui/StatusBadge';
import { ToggleSwitch } from '../components/ui/ToggleSwitch';
import { useI18n } from '../i18n';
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

const CATEGORIES: { id: CategoryId; label: string }[] = [
  { id: 'tela', label: 'Tela e resolução' },
  { id: 'desempenho', label: 'Desempenho' },
  { id: 'upscaling', label: 'Upscaling' },
  { id: 'geracao_quadros', label: 'Geração de quadros' },
  { id: 'qualidade', label: 'Qualidade gráfica' },
  { id: 'memoria', label: 'Memória e streaming' },
  { id: 'hud', label: 'HUD e câmera' },
  { id: 'avancadas', label: 'Configurações avançadas' },
  { id: 'experimentais', label: 'Experimentais' },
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

function estimateImpactScores(item: SettingOptionMeta): { gpu: number; cpu: number; vram: number; latency: number } {
  const txt = `${item.key} ${item.perf_impact_pt}`.toLowerCase();
  return {
    gpu: txt.includes('muito alto') ? 5 : txt.includes('gpu') || txt.includes('alto') ? 4 : txt.includes('médio') ? 3 : 1,
    cpu: txt.includes('cpu') ? 4 : txt.includes('frame_rate') ? 3 : 1,
    vram: txt.includes('vram') || txt.includes('texture') || txt.includes('budget') ? 5 : txt.includes('muito alto') ? 4 : 2,
    latency: txt.includes('frame_generat') || txt.includes('reflex') || txt.includes('latência') ? 4 : 1,
  };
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
      onToast('success', 'Configurações gráficas gravadas com sucesso.');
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
          Ajuste apenas dentro do jogo (F9 / F12)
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
            Voltar para Padrão do jogo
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
            label={isOn ? 'Ativado' : 'Desativado'}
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
          placeholder={item.default_value || 'Padrão'}
          className="w-52 bg-[#09090F] border border-white/15 focus:border-[#8B5CF6] rounded-xl px-3 py-2 text-sm text-[#F4F4F5] outline-none"
        />
        {val !== item.default_value && (
          <button
            type="button"
            onClick={() => setVal(item.default_value)}
            className="text-xs text-[#A1A1AA] hover:text-white"
          >
            Padrão
          </button>
        )}
      </div>
    );
  }

  return (
    <div className="space-y-5 w-full">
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
                onToast('success', `Perfil "${activeProfile.name}" aplicado aos INIs.`);
              }}
              className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#FBBF24]/15 border border-[#FBBF24]/35 text-[#FBBF24] hover:bg-[#FBBF24]/25"
            >
              Reaplicar "{activeProfile.name}"
            </button>
          )}
          <button
            type="button"
            disabled={running || saving}
            onClick={() =>
              onAskModal({
                title: 'Restaurar todas as opções gráficas para o padrão?',
                body: 'Redefine settings.ini e options.ini para os padrões do LARP preservando comentários e chaves extras.',
                onConfirm: async () => {
                  await api.resetAllGraphicsDefaults();
                  await onRefresh();
                  onToast('info', 'Configurações gráficas restauradas para o padrão.');
                },
              })
            }
            className="px-3.5 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 hover:border-white/25 text-[#D4D4D8] flex items-center gap-1.5"
          >
            <RotateCcw className="w-3.5 h-3.5" />
            Restaurar padrão
          </button>
          <button
            type="button"
            disabled={running || saving || dirtyKeys.length === 0}
            onClick={handleSave}
            className="nexus-play-glow px-5 py-2 rounded-xl text-sm font-semibold text-white flex items-center gap-2 disabled:opacity-40"
          >
            <Save className="w-4 h-4" />
            {saving ? 'Salvando...' : 'Aplicar alterações'}
          </button>
        </div>
      </div>

      {/* Explicação clara de FPS Base vs Frame Generation vs Contador F9 */}
      {activeCategory === 'desempenho' || activeCategory === 'geracao_quadros' ? (
        <div className="rounded-2xl bg-indigo-500/10 border border-indigo-400/25 px-4 py-3 text-xs text-indigo-200 flex items-start gap-2.5">
          <Info className="w-4 h-4 shrink-0 mt-0.5 text-indigo-300" />
          <div>
            <strong>Diferença importante:</strong> <em>Limite de FPS</em> define o teto da simulação; <em>Monitor de desempenho (F9)</em> alterna entre desativado, contador compacto ou gráfico completo de tempos/VRAM; já a <em>Geração de quadros</em> multiplica quadros apresentados (ex.: 30 FPS base → 60 FPS exibidos), mas aumenta uso de VRAM e latência se Reflex não estiver ativo.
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
                  placeholder="Buscar configuração gráfica (ex.: resolução, DLSS, sombras, streaming)..."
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
                Apenas modificadas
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
                      {c.label}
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
                Nenhuma configuração encontrada nesta categoria/filtro.
              </div>
            ) : (
              visibleItems.map((item) => {
                const isSelected = inspectedItem?.key === item.key;
                const isDirty = draft[item.key] !== initialValues[item.key];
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
                        <span className="text-sm font-semibold text-[#F4F4F5]">{item.label_pt}</span>
                        {isDirty && (
                          <span className="text-[11px] font-semibold px-2 py-0.5 rounded bg-[#8B5CF6]/25 text-[#A78BFA]">
                            Alterado
                          </span>
                        )}
                        {item.requires_restart && (
                          <span className="text-[11px] px-2 py-0.5 rounded bg-amber-500/15 text-amber-300">
                            Reinício
                          </span>
                        )}
                        {item.is_experimental && (
                          <span className="text-[11px] px-2 py-0.5 rounded bg-rose-500/15 text-rose-300">
                            Experimental
                          </span>
                        )}
                      </div>
                      <div className="text-xs text-[#A1A1AA] line-clamp-2">{item.description_pt}</div>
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
          {inspectedItem && (
            <div className="nexus-panel rounded-2xl p-5 space-y-4">
              <div className="flex items-start justify-between gap-2">
                <div>
                  <div className="text-xs font-semibold uppercase tracking-wider text-[#A78BFA] flex items-center gap-1.5">
                    <Sparkles className="w-3.5 h-3.5" /> Inspetor de Opção
                  </div>
                  <h3 className="text-lg font-bold text-white mt-1">{inspectedItem.label_pt}</h3>
                </div>
                <StatusBadge tone="neutral">{inspectedItem.min_version}+</StatusBadge>
              </div>

              <p className="text-sm text-[#D4D4D8] leading-relaxed">
                {inspectedItem.description_pt}
              </p>

              {inspectedItem.risk_note_pt && (
                <div className="rounded-xl bg-rose-500/10 border border-rose-500/30 p-3 text-xs text-rose-200 flex items-start gap-2">
                  <AlertTriangle className="w-4 h-4 shrink-0 mt-0.5" />
                  <span>{inspectedItem.risk_note_pt}</span>
                </div>
              )}

              {/* Barras qualitativas de impacto (GPU / CPU / VRAM / Latência) */}
              <div className="space-y-2.5 pt-1">
                <div className="text-xs font-semibold uppercase tracking-wider text-[#A1A1AA]">
                  Impacto relativo esperado
                </div>
                {(() => {
                  const s = estimateImpactScores(inspectedItem);
                  return (
                    <div className="grid grid-cols-2 gap-2.5 text-xs">
                      {[
                        { label: 'GPU', score: s.gpu, color: 'bg-[#8B5CF6]' },
                        { label: 'VRAM', score: s.vram, color: 'bg-[#6366F1]' },
                        { label: 'CPU', score: s.cpu, color: 'bg-[#34D399]' },
                        { label: 'Latência', score: s.latency, color: 'bg-[#FBBF24]' },
                      ].map((bar) => (
                        <div key={bar.label} className="bg-[#09090F] rounded-xl p-2.5 border border-white/10">
                          <div className="flex justify-between text-[#D4D4D8] mb-1.5">
                            <span>{bar.label}</span>
                            <span className="text-[#A1A1AA]">{bar.score}/5</span>
                          </div>
                          <div className="h-1.5 rounded-full bg-white/10 overflow-hidden">
                            <div className={`h-full ${bar.color}`} style={{ width: `${bar.score * 20}%` }} />
                          </div>
                        </div>
                      ))}
                    </div>
                  );
                })()}
              </div>

              <div className="rounded-xl bg-[#09090F] border border-white/10 p-3 space-y-1.5 text-xs">
                <div className="flex justify-between">
                  <span className="text-[#A1A1AA]">Valor selecionado:</span>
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
                  <span className="text-[#D4D4D8]">{inspectedItem.apply_mode_pt}</span>
                </div>
                {inspectedItem.key === 'console' && (
                  <div className="flex justify-between">
                    <span className="text-[#A1A1AA]">{tr('Origem efetiva:', 'Effective source:')}</span>
                    <span className="text-[#D4D4D8]">{formatSource(eff.console.source, lang)}</span>
                  </div>
                )}
              </div>
            </div>
          )}

          {/* Medições reais observadas na última sessão (nunca estimativas fictícias!) */}
          <div className="nexus-surface rounded-2xl p-4 space-y-3">
            <div className="text-xs font-semibold uppercase tracking-wider text-[#A1A1AA] flex items-center gap-1.5">
              <Gauge className="w-4 h-4 text-[#A78BFA]" /> Medido nos logs da última sessão
            </div>
            {diagnostics?.telemetry.aggregates.sample_count ? (
              <div className="grid grid-cols-2 gap-2.5 text-xs">
                <div className="p-2.5 rounded-xl bg-[#09090F] border border-white/10">
                  <div className="text-[#A1A1AA]">FPS médio / último</div>
                  <div className="text-sm font-bold text-[#F4F4F5] mt-0.5">
                    {diagnostics.telemetry.aggregates.avg_fps?.toFixed(1) ?? '—'} /{' '}
                    {diagnostics.telemetry.last_fps?.toFixed(1) ?? '—'} fps
                  </div>
                </div>
                <div className="p-2.5 rounded-xl bg-[#09090F] border border-white/10">
                  <div className="text-[#A1A1AA]">Pico VRAM / Orçamento</div>
                  <div className="text-sm font-bold text-[#F4F4F5] mt-0.5">
                    {diagnostics.telemetry.aggregates.peak_vram_mb ?? '—'} /{' '}
                    {diagnostics.telemetry.vram_budget_mb ?? '—'} MB
                  </div>
                </div>
                <div className="p-2.5 rounded-xl bg-[#09090F] border border-white/10">
                  <div className="text-[#A1A1AA]">Uso GPU médio</div>
                  <div className="text-sm font-bold text-[#F4F4F5] mt-0.5 flex items-center gap-1">
                    <Cpu className="w-3.5 h-3.5 text-[#34D399]" />
                    {diagnostics.telemetry.aggregates.avg_gpu_busy_pct ?? '—'}%
                  </div>
                </div>
                <div className="p-2.5 rounded-xl bg-[#09090F] border border-white/10">
                  <div className="text-[#A1A1AA]">RAM compartilhada pico</div>
                  <div className="text-sm font-bold text-[#F4F4F5] mt-0.5 flex items-center gap-1">
                    <HardDrive className="w-3.5 h-3.5 text-[#6366F1]" />
                    {diagnostics.telemetry.aggregates.peak_shared_ram_mb ?? '—'} MB
                  </div>
                </div>
              </div>
            ) : (
              <div className="text-xs text-[#A1A1AA]">
                Indisponível — nenhuma sessão com telemetria foi executada ainda.
              </div>
            )}
          </div>
        </aside>
      </div>
    </div>
  );
}
