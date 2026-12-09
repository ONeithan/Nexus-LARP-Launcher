import {
  Activity,
  Box,
  ChevronLeft,
  ChevronRight,
  Download,
  Gamepad2,
  HardDrive,
  Home,
  Layers,
  Save,
  Settings,
  Sliders,
  Sparkles,
} from 'lucide-react';
import type { NavRoute } from '../types/api';
import { useI18n } from '../i18n';
import { CURRENT_LAUNCHER_VERSION } from './WhatsNewModal';

interface SidebarProps {
  active: NavRoute;
  onSelect: (route: NavRoute) => void;
  activeIssueCount: number;
  hasSaveConflict: boolean;
  availableUpdateTag?: string | null;
  collapsed: boolean;
  onToggleCollapse: () => void;
}

export function Sidebar({
  active,
  onSelect,
  activeIssueCount,
  hasSaveConflict,
  availableUpdateTag,
  collapsed,
  onToggleCollapse,
}: SidebarProps) {
  const { t, tr } = useI18n();

  const items: { id: NavRoute; label: string; icon: typeof Home; shortcut: string }[] = [
    { id: 'home', label: t.nav.home, icon: Home, shortcut: 'Alt+1' },
    { id: 'graphics', label: t.nav.graphics, icon: Sliders, shortcut: 'Alt+2' },
    { id: 'controls', label: t.nav.controls, icon: Gamepad2, shortcut: 'Alt+3' },
    { id: 'mods', label: t.nav.mods, icon: Sparkles, shortcut: 'Alt+4' },
    { id: 'profiles', label: t.nav.profiles, icon: Layers, shortcut: 'Alt+5' },
    { id: 'projects', label: t.nav.projects, icon: Box, shortcut: 'Alt+P' },
    { id: 'saves', label: t.nav.saves, icon: Save, shortcut: 'Alt+6' },
    { id: 'cache', label: t.nav.cache, icon: HardDrive, shortcut: 'Alt+7' },
    { id: 'updates', label: t.nav.updates, icon: Download, shortcut: 'Alt+8' },
    { id: 'diagnostics', label: t.nav.diagnostics, icon: Activity, shortcut: 'Alt+9' },
    { id: 'settings', label: t.nav.settings, icon: Settings, shortcut: 'Alt+0' },
  ];

  return (
    <aside
      className={`${
        collapsed ? 'w-[74px]' : 'w-60'
      } shrink-0 bg-[#0c0c14] border-r border-white/10 flex flex-col justify-between p-3 transition-all duration-200`}
    >
      <div className="space-y-2">
        <div className={`flex items-center ${collapsed ? 'justify-center' : 'justify-end'} pb-1`}>
          <button
            type="button"
            onClick={onToggleCollapse}
            title={
              collapsed
                ? tr('Expandir barra lateral', 'Expand sidebar')
                : tr('Recolher barra lateral', 'Collapse sidebar')
            }
            className="p-1.5 rounded-lg text-[#A1A1AA] hover:text-white hover:bg-white/[0.06] transition-colors"
          >
            {collapsed ? <ChevronRight className="w-4 h-4" /> : <ChevronLeft className="w-4 h-4" />}
          </button>
        </div>

        <nav className="space-y-1">
          {items.map((item) => {
            const Icon = item.icon;
            const isActive = active === item.id;
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => onSelect(item.id)}
                title={`${item.label} (${item.shortcut})`}
                className={`relative w-full flex items-center ${
                  collapsed ? 'justify-center px-2' : 'justify-between px-3.5'
                } py-2.5 rounded-xl text-sm font-medium transition-all duration-150 ${
                  isActive
                    ? 'bg-gradient-to-r from-[#8B5CF6]/25 to-[#6366F1]/15 text-[#F4F4F5] border border-[#8B5CF6]/40 shadow-[0_0_20px_rgba(139,92,246,0.16)]'
                    : 'text-[#A1A1AA] hover:text-[#F4F4F5] hover:bg-white/[0.04] border border-transparent'
                }`}
              >
                {isActive && (
                  <span className="absolute left-0 top-2 bottom-2 w-1 rounded-r-full bg-[#8B5CF6] shadow-[0_0_10px_#8B5CF6]" />
                )}
                <span className="flex items-center gap-3 min-w-0">
                  <Icon className={`w-4 h-4 shrink-0 ${isActive ? 'text-[#A78BFA]' : 'text-[#A1A1AA]'}`} />
                  {!collapsed && <span className="truncate">{item.label}</span>}
                </span>
                {!collapsed && item.id === 'saves' && hasSaveConflict && (
                  <span
                    className="w-2.5 h-2.5 rounded-full bg-[#FBBF24] shrink-0"
                    title={tr('Conflito de slot detectado', 'Save slot conflict detected')}
                  />
                )}
                {!collapsed && item.id === 'updates' && availableUpdateTag && (
                  <span
                    className="text-[10px] px-1.5 py-0.5 rounded-md bg-amber-500/20 text-amber-300 border border-amber-400/40 font-semibold"
                    title={tr(
                      `Nova versão do LARP disponível: ${availableUpdateTag}`,
                      `New LARP version available: ${availableUpdateTag}`,
                    )}
                  >
                    {tr('Nova', 'New')}
                  </span>
                )}
                {!collapsed && item.id === 'diagnostics' && activeIssueCount > 0 && (
                  <span
                    className="text-xs px-1.5 py-0.5 rounded-md bg-[#F87171]/20 text-[#F87171] border border-[#F87171]/35 font-semibold"
                    title={tr('Problemas ativos que exigem atenção', 'Active issues requiring attention')}
                  >
                    {activeIssueCount}
                  </span>
                )}
                {collapsed && item.id === 'updates' && availableUpdateTag && (
                  <span className="absolute top-1.5 right-1.5 w-2 h-2 rounded-full bg-amber-400 animate-pulse" />
                )}
                {collapsed && item.id === 'diagnostics' && activeIssueCount > 0 && (
                  <span className="absolute top-1.5 right-1.5 w-2 h-2 rounded-full bg-[#F87171]" />
                )}
                {collapsed && item.id === 'saves' && hasSaveConflict && (
                  <span className="absolute top-1.5 right-1.5 w-2 h-2 rounded-full bg-[#FBBF24]" />
                )}
              </button>
            );
          })}
        </nav>
      </div>

      {!collapsed ? (
        <div className="pt-3 border-t border-white/10 px-2 text-xs text-[#A1A1AA]">
          <div className="font-semibold text-[#F4F4F5]">Nexus LARP</div>
          <div>Launcher v{CURRENT_LAUNCHER_VERSION} · Tauri 2</div>
        </div>
      ) : (
        <div className="pt-3 border-t border-white/10 text-center text-[11px] font-semibold text-[#A78BFA]">
          v{CURRENT_LAUNCHER_VERSION}
        </div>
      )}
    </aside>
  );
}
