export interface Translations {
  appName: string;
  subtitle: string;
  nav: {
    home: string;
    graphics: string;
    controls: string;
    mods: string;
    profiles: string;
    projects: string;
    saves: string;
    cache: string;
    updates: string;
    diagnostics: string;
    settings: string;
  };
  common: {
    save: string;
    cancel: string;
    confirm: string;
    close: string;
    refresh: string;
    browse: string;
    restoreDefault: string;
    loading: string;
    configured: string;
    notConfigured: string;
    valid: string;
    invalid: string;
    running: string;
    stopped: string;
  };
}

export const ptBR: Translations = {
  appName: 'NEXUS LARP LAUNCHER',
  subtitle: 'Gerenciador Integrado do LARP',
  nav: {
    home: 'Início',
    graphics: 'Gráficos',
    controls: 'Controles',
    mods: 'Mods & Boost',
    profiles: 'Perfis',
    projects: 'Projetos & Engines',
    saves: 'Saves',
    cache: 'Cache e shaders',
    updates: 'Atualizações',
    diagnostics: 'Diagnóstico',
    settings: 'Configurações',
  },
  common: {
    save: 'Salvar alterações',
    cancel: 'Cancelar',
    confirm: 'Confirmar',
    close: 'Fechar',
    refresh: 'Atualizar',
    browse: 'Selecionar pasta',
    restoreDefault: 'Restaurar padrão',
    loading: 'Carregando...',
    configured: 'Configurado',
    notConfigured: 'Não configurado',
    valid: 'Válido',
    invalid: 'Inválido',
    running: 'Em execução',
    stopped: 'Pronto para iniciar',
  },
};

export function t(path: string): string {
  const parts = path.split('.');
  let cur: unknown = ptBR;
  for (const p of parts) {
    if (cur && typeof cur === 'object' && p in cur) {
      cur = (cur as Record<string, unknown>)[p];
    } else {
      return path;
    }
  }
  return typeof cur === 'string' ? cur : path;
}
