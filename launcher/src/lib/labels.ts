export const VALUE_LABELS_PT: Record<string, string> = {
  default: 'Padrão do jogo',
  'series-s': 'Xbox Series S',
  'series-x': 'Xbox Series X',
  windowed: 'Janela',
  borderless: 'Tela cheia sem bordas',
  off: 'Desativado',
  on: 'Ativado',
  boost: 'Boost',
  auto: 'Automático',
  pad: 'Controle',
  kb: 'Teclado e Mouse',
  xbox: 'Xbox',
  ps: 'PlayStation',
  dlss: 'NVIDIA DLSS',
  fsr: 'AMD FSR',
  fsr3: 'AMD FSR 3',
  dittosr: 'DittoSR',
  xess: 'Intel XeSS',
  taau: 'TAAU Nativo',
  native: 'Nativo (sem upscaling)',
  quality: 'Qualidade',
  balanced: 'Equilibrado',
  performance: 'Desempenho',
  ultra_performance: 'Ultra desempenho',
  '2x': '2× (Gerar 1 quadro)',
  '3x': '3× (Gerar 2 quadros)',
  '4x': '4× (Gerar 3 quadros)',
  low: 'Baixo',
  medium: 'Médio',
  high: 'Alto',
  ultra: 'Ultra',
  full: 'Completa (máxima)',
  '1 level down': '1 nível abaixo (economia VRAM)',
  '2 levels down': '2 níveis abaixo (máx. economia)',
  mini: 'Compacto (FPS + VRAM)',
  small: 'Compacto (FPS + VRAM)',
  '0': 'Desativado',
  '1': 'Completo (gráficos e tempos)',
  '30': '30 FPS',
  '40': '40 FPS',
  '60': '60 FPS',
};

export const VALUE_LABELS_EN: Record<string, string> = {
  default: 'Game Default',
  'series-s': 'Xbox Series S',
  'series-x': 'Xbox Series X',
  windowed: 'Windowed',
  borderless: 'Borderless Fullscreen',
  off: 'Off',
  on: 'On',
  boost: 'Boost',
  auto: 'Auto',
  pad: 'Controller',
  kb: 'Keyboard & Mouse',
  xbox: 'Xbox',
  ps: 'PlayStation',
  dlss: 'NVIDIA DLSS',
  fsr: 'AMD FSR',
  fsr3: 'AMD FSR 3',
  dittosr: 'DittoSR',
  xess: 'Intel XeSS',
  taau: 'Native TAAU',
  native: 'Native (no upscaling)',
  quality: 'Quality',
  balanced: 'Balanced',
  performance: 'Performance',
  ultra_performance: 'Ultra Performance',
  '2x': '2× (1 generated frame)',
  '3x': '3× (2 generated frames)',
  '4x': '4× (3 generated frames)',
  low: 'Low',
  medium: 'Medium',
  high: 'High',
  ultra: 'Ultra',
  full: 'Full (maximum)',
  '1 level down': '1 level down (VRAM saver)',
  '2 levels down': '2 levels down (max VRAM saver)',
  mini: 'Compact (FPS + VRAM)',
  small: 'Compact (FPS + VRAM)',
  '0': 'Off',
  '1': 'Full (charts & timings)',
  '30': '30 FPS',
  '40': '40 FPS',
  '60': '60 FPS',
};

export function translateValue(key: string, value: string, lang: 'pt-BR' | 'en-US' = 'pt-BR'): string {
  const isEn = lang === 'en-US';
  const v = value.trim();
  if (!v) {
    if (key === 'card_budget') return isEn ? 'Auto (GPU reported)' : 'Automático da GPU';
    return isEn ? 'Unset' : 'Não definido';
  }
  if (key === 'perf_overlay') {
    if (v === '0' || v === 'off') return isEn ? 'Off' : 'Desativado';
    if (v === 'mini' || v === 'small') return isEn ? 'Compact (FPS)' : 'Compacto (FPS)';
    return isEn ? 'Full (F9 / telemetry)' : 'Completo (F9 / telemetria)';
  }
  if (key === 'frame_rate') {
    if (v === '30' || v === '40' || v === '60') return `${v} FPS`;
  }
  if ((key === 'stream_budget' || key === 'card_budget') && /^\d+$/.test(v)) {
    return `${v} MB`;
  }
  if (key === 'resolution' && v !== 'default') {
    return v.replace('x', ' × ');
  }
  const dict = isEn ? VALUE_LABELS_EN : VALUE_LABELS_PT;
  return dict[v.toLowerCase()] ?? dict[v] ?? v;
}

export function translateValuePt(key: string, value: string): string {
  return translateValue(key, value, 'pt-BR');
}

export const DIAGNOSTIC_STATUS_STYLE: Record<
  string,
  { label: string; labelEn: string; badgeClass: string }
> = {
  active_confirmed: {
    label: 'Ativo confirmado',
    labelEn: 'Confirmed active',
    badgeClass: 'bg-rose-500/15 text-rose-300 border-rose-500/35',
  },
  awaiting_validation: {
    label: 'Aguardando validação',
    labelEn: 'Awaiting validation',
    badgeClass: 'bg-amber-500/15 text-amber-300 border-amber-500/35',
  },
  mitigation_applied: {
    label: 'Mitigação aplicada (histórico)',
    labelEn: 'Mitigation applied (historical)',
    badgeClass: 'bg-emerald-500/15 text-emerald-300 border-emerald-500/35',
  },
  historical: {
    label: 'Registro histórico',
    labelEn: 'Historical record',
    badgeClass: 'bg-slate-500/15 text-slate-300 border-slate-500/30',
  },
  info: {
    label: 'Informação técnica',
    labelEn: 'Technical info',
    badgeClass: 'bg-indigo-500/15 text-indigo-300 border-indigo-500/30',
  },
};

export function formatSource(source: string, lang: 'pt-BR' | 'en-US' = 'pt-BR'): string {
  const isEn = lang === 'en-US';
  switch (source) {
    case 'cli':
      return isEn ? 'CLI Argument' : 'Argumento CLI';
    case 'env':
      return isEn ? 'Environment Variable' : 'Variável de ambiente';
    case 'ini':
      return isEn ? 'INI File' : 'Arquivo INI';
    case 'default':
      return isEn ? 'LARP / Series S Default' : 'Padrão LARP / Series S';
    default:
      return source;
  }
}

export function formatSourcePt(source: string): string {
  return formatSource(source, 'pt-BR');
}
