import { getCurrentWindow } from '@tauri-apps/api/window';
import { Download, Gamepad2, Globe, Minus, MonitorPlay, Square, X } from 'lucide-react';
import { useI18n } from '../i18n';
import { CURRENT_LAUNCHER_VERSION } from './WhatsNewModal';

interface TitleBarProps {
  larpVersion: string;
  runtimeName?: string;
  availableUpdateTag?: string | null;
  launcherUpdateVersion?: string | null;
  onApplyLauncherUpdate?: () => void;
  onOpenWhatsNew?: () => void;
  onGoUpdates?: () => void;
  running: boolean;
  controllerConnected: boolean;
  controllerName?: string;
  roomMode: boolean;
  onToggleRoomMode: () => void;
  onGoControls: () => void;
}

export function TitleBar({
  larpVersion,
  runtimeName = 'LARP',
  availableUpdateTag,
  launcherUpdateVersion,
  onApplyLauncherUpdate,
  onOpenWhatsNew,
  onGoUpdates,
  running,
  controllerConnected,
  controllerName,
  roomMode,
  onToggleRoomMode,
  onGoControls,
}: TitleBarProps) {
  const win = getCurrentWindow();
  const { lang, setLang, tr } = useI18n();
  const rawVer = (larpVersion || '').trim();
  const displayVer =
    !rawVer || /^(desconhecida|unknown)$/i.test(rawVer)
      ? tr('desconhecida', 'unknown')
      : rawVer;

  return (
    <header
      data-tauri-drag-region
      className="h-12 shrink-0 flex items-center justify-between px-4 bg-[#09090F] border-b border-white/10 select-none"
    >
      <div data-tauri-drag-region className="flex items-center gap-3 min-w-0">
        <div className="w-7 h-7 rounded-xl bg-gradient-to-br from-[#8B5CF6] to-[#6366F1] flex items-center justify-center shadow-[0_0_16px_rgba(139,92,246,0.5)] shrink-0">
          <svg viewBox="0 0 24 24" className="w-4 h-4 text-white" fill="none" stroke="currentColor" strokeWidth="2.2">
            <polygon points="12 2 20.5 7 20.5 17 12 22 3.5 17 3.5 7" />
          </svg>
        </div>
        <span data-tauri-drag-region className="text-sm font-bold tracking-[0.12em] text-[#F4F4F5] truncate">
          NEXUS LARP LAUNCHER
        </span>
        <button
          type="button"
          onClick={onOpenWhatsNew}
          title={tr(`O que há de novo na v${CURRENT_LAUNCHER_VERSION}`, `What's new in v${CURRENT_LAUNCHER_VERSION}`)}
          className="text-xs font-semibold px-2 py-0.5 rounded-md bg-white/5 hover:bg-[#8B5CF6]/20 hover:border-[#8B5CF6]/50 text-[#A1A1AA] hover:text-white border border-white/10 shrink-0 transition-colors cursor-pointer"
        >
          v{CURRENT_LAUNCHER_VERSION}
        </button>
        {launcherUpdateVersion && onApplyLauncherUpdate && (
          <button
            type="button"
            onClick={onApplyLauncherUpdate}
            title={tr(
              `Nova versão do Nexus LARP Launcher disponível: ${launcherUpdateVersion}. Clique para atualizar agora.`,
              `New Nexus LARP Launcher release available: ${launcherUpdateVersion}. Click to update now.`,
            )}
            className="flex items-center gap-1 text-[11px] font-semibold px-2 py-0.5 rounded-full bg-emerald-500/20 text-emerald-300 border border-emerald-400/40 hover:bg-emerald-500/30 transition-colors shrink-0"
          >
            <Download className="w-3 h-3" />
            <span>Launcher {launcherUpdateVersion}</span>
          </button>
        )}
        <span className="text-xs font-semibold px-2.5 py-0.5 rounded-full bg-[#8B5CF6]/15 text-[#A78BFA] border border-[#8B5CF6]/30 shrink-0">
          {runtimeName} {displayVer}
        </span>

        {availableUpdateTag && onGoUpdates && (
          <button
            type="button"
            onClick={onGoUpdates}
            title={tr(
              `Nova atualização do LARP disponível: ${availableUpdateTag}`,
              `New LARP update available: ${availableUpdateTag}`,
            )}
            className="flex items-center gap-1 text-[11px] font-semibold px-2 py-0.5 rounded-full bg-amber-500/20 text-amber-300 border border-amber-400/40 hover:bg-amber-500/30 transition-colors shrink-0"
          >
            <Download className="w-3 h-3" />
            <span>{availableUpdateTag}</span>
          </button>
        )}

        {running && (
          <span className="flex items-center gap-1.5 text-xs font-medium px-2.5 py-0.5 rounded-full bg-[#34D399]/15 text-[#34D399] border border-[#34D399]/35 shrink-0">
            <span className="w-2 h-2 rounded-full bg-[#34D399] animate-pulse" />
            {tr('Em execução', 'Running')}
          </span>
        )}
      </div>

      <div className="flex items-center gap-2">
        <button
          type="button"
          onClick={() => setLang(lang === 'pt-BR' ? 'en-US' : 'pt-BR')}
          title={tr('Mudar idioma para Inglês (English)', 'Switch language to Portuguese (PT-BR)')}
          className="flex items-center gap-1.5 px-2.5 py-1 rounded-lg text-xs font-semibold bg-white/[0.04] text-[#D4D4D8] border border-white/10 hover:border-[#8B5CF6]/50 hover:text-white transition-colors"
        >
          <Globe className="w-3.5 h-3.5 text-[#A78BFA]" />
          <span>{lang === 'en-US' ? 'EN' : 'PT'}</span>
        </button>

        <button
          type="button"
          onClick={onGoControls}
          title={
            controllerConnected
              ? controllerName
              : tr('Nenhum controle XInput conectado', 'No XInput controller connected')
          }
          className={`hidden sm:flex items-center gap-1.5 px-2.5 py-1 rounded-lg text-xs font-medium border transition-colors ${
            controllerConnected
              ? 'bg-[#34D399]/10 text-[#34D399] border-[#34D399]/30 hover:bg-[#34D399]/20'
              : 'bg-white/[0.03] text-[#A1A1AA] border-white/10 hover:text-white'
          }`}
        >
          <Gamepad2 className="w-3.5 h-3.5" />
          <span className="truncate max-w-[160px]">
            {controllerConnected
              ? tr('Controle ativo', 'Controller active')
              : tr('Sem controle', 'No controller')}
          </span>
        </button>

        <button
          type="button"
          onClick={onToggleRoomMode}
          title={tr('Alternar Modo Game Picture (tela cheia p/ controle · F11)', 'Toggle Game Picture Mode (fullscreen controller UI · F11)')}
          className={`flex items-center gap-1.5 px-3 py-1 rounded-lg text-xs font-semibold border transition-all ${
            roomMode
              ? 'bg-gradient-to-r from-[#8B5CF6] to-[#6366F1] text-white border-violet-400/50 shadow-[0_0_14px_rgba(139,92,246,0.45)]'
              : 'bg-[#191927] text-[#F4F4F5] border-white/10 hover:border-[#8B5CF6]/50'
          }`}
        >
          <MonitorPlay className="w-3.5 h-3.5" />
          <span className="hidden md:inline">
            {roomMode ? tr('Sair Game Picture', 'Exit Game Picture') : tr('Game Picture', 'Game Picture')}
          </span>
        </button>

        <div className="w-px h-5 bg-white/10 mx-1" />

        <button
          type="button"
          onClick={() => win.minimize()}
          title={tr('Minimizar', 'Minimize')}
          className="w-8 h-8 rounded-lg flex items-center justify-center text-[#A1A1AA] hover:text-white hover:bg-white/10 transition-colors"
        >
          <Minus className="w-4 h-4" />
        </button>
        <button
          type="button"
          onClick={() => win.toggleMaximize()}
          title={tr('Maximizar / Restaurar', 'Maximize / Restore')}
          className="w-8 h-8 rounded-lg flex items-center justify-center text-[#A1A1AA] hover:text-white hover:bg-white/10 transition-colors"
        >
          <Square className="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          onClick={() => win.close()}
          title={tr('Fechar', 'Close')}
          className="w-8 h-8 rounded-lg flex items-center justify-center text-[#A1A1AA] hover:text-rose-200 hover:bg-rose-500/25 transition-colors"
        >
          <X className="w-4 h-4" />
        </button>
      </div>
    </header>
  );
}
