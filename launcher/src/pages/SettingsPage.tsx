import { useEffect, useState } from 'react';
import {
  Download,
  FolderCog,
  FolderOpen,
  History,
  Monitor,
  Radio,
  RefreshCw,
  RotateCcw,
  Save,
  Settings,
  Terminal,
} from 'lucide-react';
import { CURRENT_LAUNCHER_VERSION } from '../components/WhatsNewModal';
import { SegmentedControl } from '../components/ui/SegmentedControl';
import { StatusBadge } from '../components/ui/StatusBadge';
import { ToggleSwitch } from '../components/ui/ToggleSwitch';
import { useI18n, type AppLang } from '../i18n';
import { api, formatError } from '../lib/tauri';
import type {
  AppSnapshot,
  DiscordRpcStatus,
  LauncherConfig,
  LauncherReleaseCheck,
  MonitorDisplayInfo,
  OnLaunchAction,
  OperationHistoryEntry,
} from '../types/api';

interface SettingsPageProps {
  snapshot: AppSnapshot;
  discordStatus: DiscordRpcStatus | null;
  launcherUpdate: LauncherReleaseCheck | null;
  onCheckLauncherUpdate: () => Promise<void>;
  onApplyLauncherUpdate: () => Promise<void>;
  onRefresh: () => Promise<void>;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
  onAskModal: (opts: { title: string; body: string; onConfirm?: () => Promise<void> }) => void;
  onOpenMigration: () => void;
  onOpenFirstRunWizard: () => void;
  onOpenWhatsNew: () => void;
}

type SettingsTab = 'geral' | 'instalacoes' | 'armazenamento' | 'backups' | 'avancado';

export function SettingsPage({
  snapshot,
  discordStatus,
  launcherUpdate,
  onCheckLauncherUpdate,
  onApplyLauncherUpdate,
  onRefresh,
  onToast,
  onAskModal,
  onOpenMigration,
  onOpenFirstRunWizard,
  onOpenWhatsNew,
}: SettingsPageProps) {
  const { setLang, tr } = useI18n();
  const [tab, setTab] = useState<SettingsTab>('geral');
  const [cfg, setCfg] = useState<LauncherConfig>(snapshot.config);
  const [logs, setLogs] = useState<string[]>([]);
  const [ops, setOps] = useState<OperationHistoryEntry[]>([]);
  const [monitors, setMonitors] = useState<MonitorDisplayInfo[]>(snapshot.hardware.monitors ?? []);

  useEffect(() => {
    setMonitors(snapshot.hardware.monitors ?? []);
  }, [snapshot.hardware.monitors]);

  useEffect(() => {
    setCfg(snapshot.config);
  }, [snapshot.config]);

  useEffect(() => {
    api.readLauncherLog().then(setLogs).catch(() => {});
    api.listOperationHistory().then(setOps).catch(() => {});
  }, [snapshot]);

  async function save(next: LauncherConfig) {
    try {
      await api.saveLauncherConfig(next);
      await onRefresh();
      onToast('success', tr('Preferências salvas.', 'Settings saved.'));
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  return (
    <div className="space-y-6 w-full">
      <div className="nexus-panel rounded-2xl p-5 flex flex-wrap items-center justify-between gap-4">
        <div>
          <h2 className="text-xl font-bold text-[#F4F4F5] flex items-center gap-2">
            <Settings className="w-5 h-5 text-[#A78BFA]" />
            {tr('Configurações do Nexus Launcher', 'Nexus Launcher Settings')}
          </h2>
          <p className="text-xs text-[#A1A1AA]">
            {tr(
              'Organizado por seções — preferências salvas dentro de Nexus-LARP\\launcher\\.',
              'Organized by sections — preferences stored inside Nexus-LARP\\launcher\\.',
            )}
          </p>
        </div>

        <button
          type="button"
          onClick={() => save(cfg)}
          className="nexus-play-glow px-5 py-2.5 rounded-xl text-sm font-semibold text-white flex items-center gap-2"
        >
          <Save className="w-4 h-4" />
          {tr('Salvar alterações', 'Save changes')}
        </button>
      </div>

      <SegmentedControl
        value={tab}
        onChange={(v) => setTab(v as SettingsTab)}
        options={[
          { value: 'geral', label: tr('Geral e Interface', 'General & UI') },
          { value: 'instalacoes', label: tr('Instalações (LARP & Jogo)', 'Installations (LARP & Game)') },
          { value: 'armazenamento', label: tr('Armazenamento Persistente', 'Persistent Storage') },
          { value: 'backups', label: tr('Política de Backups', 'Backup Policy') },
          { value: 'avancado', label: tr('Avançado e Logs', 'Advanced & Logs') },
        ]}
      />

      {tab === 'geral' && (
        <div className="nexus-panel rounded-2xl p-5 space-y-4">
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <label className="block space-y-1.5 text-xs">
              <span className="font-semibold text-[#A1A1AA]">
                {tr('Ação ao iniciar o jogo', 'Action when launching game')}
              </span>
              <select
                value={cfg.on_launch_action}
                onChange={(e) =>
                  setCfg({ ...cfg, on_launch_action: e.target.value as OnLaunchAction })
                }
                className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2.5 text-sm text-white"
              >
                <option value="minimize">{tr('Minimizar o Nexus Launcher', 'Minimize Nexus Launcher')}</option>
                <option value="keep_open">{tr('Manter janela aberta', 'Keep window open')}</option>
                <option value="close">{tr('Fechar o Nexus Launcher após iniciar', 'Close launcher after game starts')}</option>
              </select>
            </label>

            <label className="block space-y-1.5 text-xs">
              <span className="font-semibold text-[#A1A1AA]">
                {tr('Idioma da interface', 'Interface Language')}
              </span>
              <select
                value={cfg.language}
                onChange={(e) => {
                  const nextLang = (e.target.value === 'en-US' ? 'en-US' : 'pt-BR') as AppLang;
                  setCfg({ ...cfg, language: nextLang });
                  setLang(nextLang);
                }}
                className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2.5 text-sm text-white"
              >
                <option value="pt-BR">Português (Brasil)</option>
                <option value="en-US">English</option>
              </select>
            </label>
          </div>

          <ToggleSwitch
            checked={cfg.apply_game_taskbar_icon}
            onChange={(checked) => setCfg({ ...cfg, apply_game_taskbar_icon: checked })}
            label={tr(
              'Aplicar ícone GTA VI na barra de tarefas da janela do jogo',
              'Apply GTA VI icon to the game window taskbar button',
            )}
            description={tr(
              'Aplica em memória (via Win32 WM_SETICON) o emblema neon VI na janela aberta do jogo, sem modificar os binários do LARP.',
              'Applies the neon VI icon in-memory (via Win32 WM_SETICON) to the running game window without modifying LARP binaries.',
            )}
          />

          <ToggleSwitch
            checked={!cfg.play_intro_video}
            onChange={(checked) => setCfg({ ...cfg, play_intro_video: !checked })}
            label={tr('Pular vídeo inicial de boot (`-skipToIIS`)', 'Skip startup intro video (`-skipToIIS`)')}
            description={tr('Quando ativo, vai direto para a tela inicial / carregamento do jogo.', 'Jumps straight to the game loading/landing screen.')}
          />

          <ToggleSwitch
            checked={cfg.animations_enabled}
            onChange={(checked) => setCfg({ ...cfg, animations_enabled: checked })}
            label={tr('Animações e transições suaves da interface', 'Smooth UI animations and transitions')}
            description={tr('Desative para resposta instantânea sem transições.', 'Disable for instant transitions.')}
          />

          <ToggleSwitch
            checked={cfg.auto_check_updates}
            onChange={(checked) => setCfg({ ...cfg, auto_check_updates: checked })}
            label={tr(
              'Verificar automaticamente novas atualizações do LARP em segundo plano',
              'Automatically check for new LARP updates in the background',
            )}
            description={tr(
              'Consulta o repositório oficial ao abrir, ao focar na janela e a cada 5 minutos, exibindo aviso na Tela Inicial apenas quando existir versão mais nova.',
              'Checks the official repository on launch, on window focus, and every 5 minutes, showing a Home alert only when a newer version is available.',
            )}
          />

          <ToggleSwitch
            checked={cfg.warn_no_controller}
            onChange={(checked) => setCfg({ ...cfg, warn_no_controller: checked })}
            label={tr(
              'Avisar ao iniciar caso nenhum controle XInput esteja conectado',
              'Warn on launch if no XInput controller is connected',
            )}
          />

          {/* Seleção de Monitores & Game Picture / Tela Cheia */}
          <div className="rounded-xl bg-[#09090F] border border-[#8B5CF6]/30 p-4 space-y-3 text-xs">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="font-semibold text-white flex items-center gap-2">
                <Monitor className="w-4 h-4 text-[#A78BFA]" />
                {tr('Monitores, Tela Cheia e Modo Game Picture', 'Displays, Fullscreen & Game Picture Mode')}
              </div>
              <button
                type="button"
                onClick={() => api.listMonitors().then(setMonitors).catch(() => {})}
                className="px-2.5 py-1 rounded-lg bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1"
              >
                <RefreshCw className="w-3 h-3" /> {tr('Detectar telas', 'Detect displays')}
              </button>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
              {(
                [
                  {
                    field: 'game_monitor_id' as const,
                    label: tr('Monitor do Jogo (larp.exe)', 'Game Display (larp.exe)'),
                  },
                  {
                    field: 'launcher_monitor_id' as const,
                    label: tr('Monitor do Launcher', 'Launcher Display'),
                  },
                  {
                    field: 'game_picture_monitor_id' as const,
                    label: tr('Monitor do Game Picture', 'Game Picture Display'),
                  },
                ]
              ).map(({ field, label }) => {
                const cur = cfg[field] || 'primary';
                const missing =
                  cur !== 'primary' &&
                  monitors.length > 0 &&
                  !monitors.some((m) => m.id.toLowerCase() === cur.toLowerCase());
                return (
                  <label key={field} className="block space-y-1">
                    <span className="font-semibold text-[#A1A1AA]">{label}</span>
                    <select
                      value={cur}
                      onChange={(e) => setCfg({ ...cfg, [field]: e.target.value })}
                      className="w-full bg-[#11111B] border border-white/15 rounded-xl px-3 py-2 text-xs text-white"
                    >
                      <option value="primary">
                        {tr('Monitor padrão (primário do Windows)', 'Windows Default (Primary Display)')}
                      </option>
                      {monitors.map((m) => (
                        <option key={m.id} value={m.id}>
                          {m.friendly_name}
                          {m.is_primary ? tr(' [Padrão]', ' [Primary]') : ''}
                        </option>
                      ))}
                      {missing && (
                        <option value={cur}>
                          {cur} ({tr('Desconectado — fallback p/ padrão', 'Disconnected — fallback to primary')})
                        </option>
                      )}
                    </select>
                  </label>
                );
              })}
            </div>

            <div className="text-[11px] text-[#A1A1AA]">
              {tr(
                'Regra de segurança multi-tela: se um monitor/saída configurada estiver desconectada ao abrir o Launcher, Game Picture ou Jogo, a janela abre automaticamente no monitor padrão do Windows.',
                'Multi-display safety rule: if any saved display/output is disconnected at launch, the Launcher, Game Picture, and Game automatically fall back to the Windows primary display.',
              )}
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-2 pt-1">
              <ToggleSwitch
                checked={cfg.always_start_maximized}
                onChange={(checked) => setCfg({ ...cfg, always_start_maximized: checked })}
                label={tr('Abrir sempre maximizado / tela cheia', 'Always open maximized / fullscreen')}
                description={tr(
                  'Aplica na abertura normal e ao reiniciar após auto-atualizações.',
                  'Applies on normal startup and right after launcher self-updates.',
                )}
              />
              <ToggleSwitch
                checked={cfg.start_in_game_picture}
                onChange={(checked) => setCfg({ ...cfg, start_in_game_picture: checked })}
                label={tr('Iniciar direto no Modo Game Picture (Controle)', 'Start directly in Game Picture Mode')}
                description={tr(
                  'Abre em tela cheia navegável 100% pelo controle no monitor do Game Picture.',
                  'Opens directly in full-screen controller UI on the Game Picture display.',
                )}
              />
            </div>

            <div className="flex flex-wrap gap-2">
              <button
                type="button"
                onClick={async () => {
                  try {
                    await save(cfg);
                    const res = await api.applyWindowMonitor(
                      cfg.launcher_monitor_id || 'primary',
                      false,
                      cfg.always_start_maximized,
                    );
                    onToast(
                      res.fell_back_to_primary ? 'info' : 'success',
                      res.fell_back_to_primary
                        ? tr(
                            `Monitor salvo indisponível; janela movida para o padrão: ${res.target_monitor_label}.`,
                            `Saved monitor unavailable; moved window to primary: ${res.target_monitor_label}.`,
                          )
                        : tr(
                            `Launcher posicionado em: ${res.target_monitor_label}.`,
                            `Launcher moved to: ${res.target_monitor_label}.`,
                          ),
                    );
                  } catch (e) {
                    onToast('error', formatError(e));
                  }
                }}
                className="px-3 py-1.5 rounded-lg bg-[#8B5CF6]/20 border border-[#8B5CF6]/45 text-white hover:bg-[#8B5CF6]/35"
              >
                {tr('Salvar e aplicar monitor do Launcher agora', 'Save & move Launcher to selected monitor now')}
              </button>
            </div>
          </div>

          <ToggleSwitch
            checked={cfg.auto_update_launcher}
            onChange={(checked) => setCfg({ ...cfg, auto_update_launcher: checked })}
            label={tr(
              'Notificar atualizações do Nexus LARP Launcher e perguntar antes de atualizar',
              'Notify on Nexus LARP Launcher updates and ask before updating',
            )}
            description={tr(
              'Verifica novas releases do próprio launcher e exibe confirmação para baixar/reiniciar apenas se você aceitar (nunca atualiza nem fecha o launcher sozinho).',
              'Checks GitHub Releases and asks before downloading/restarting Nexus-LARP-Launcher.exe (never restarts automatically without your consent).',
            )}
          />

          <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl bg-[#09090F] border border-white/10 p-3.5 text-xs">
            <div>
              <div className="font-semibold text-white">
                {tr('Versão atual do Launcher', 'Current Launcher version')}: v{CURRENT_LAUNCHER_VERSION}
              </div>
              <div className="text-[#A1A1AA]">
                {launcherUpdate?.update_available
                  ? tr(
                      `Nova versão encontrada no GitHub: ${launcherUpdate.latest_version}`,
                      `New release found on GitHub: ${launcherUpdate.latest_version}`,
                    )
                  : tr(
                      'Conectado ao repositório ONeithan/Nexus-LARP-Launcher.',
                      'Connected to ONeithan/Nexus-LARP-Launcher.',
                    )}
              </div>
            </div>
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={onOpenWhatsNew}
                className="px-3 py-1.5 rounded-lg bg-[#8B5CF6]/20 border border-[#8B5CF6]/45 hover:bg-[#8B5CF6]/30 text-[#E9D5FF] flex items-center gap-1.5"
              >
                {tr(`O que há de novo (v${CURRENT_LAUNCHER_VERSION})`, `What's New (v${CURRENT_LAUNCHER_VERSION})`)}
              </button>
              <button
                type="button"
                onClick={onCheckLauncherUpdate}
                className="px-3 py-1.5 rounded-lg bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1.5"
              >
                <RefreshCw className="w-3.5 h-3.5" /> {tr('Verificar agora', 'Check now')}
              </button>
              {launcherUpdate?.update_available && (
                <button
                  type="button"
                  onClick={onApplyLauncherUpdate}
                  className="nexus-play-glow px-3.5 py-1.5 rounded-lg font-semibold text-white flex items-center gap-1.5"
                >
                  <Download className="w-3.5 h-3.5" /> {tr(`Atualizar p/ ${launcherUpdate.latest_version}`, `Update to ${launcherUpdate.latest_version}`)}
                </button>
              )}
            </div>
          </div>

          <div className="rounded-xl bg-[#09090F] border border-white/10 p-4 space-y-3 text-xs">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="font-semibold text-white flex items-center gap-2">
                <Radio className="w-4 h-4 text-[#818CF8]" />
                Discord Rich Presence (Jogando GTA VI via Nexus LARP Launcher)
              </div>
              <StatusBadge tone={discordStatus?.connected ? 'success' : cfg.discord_rpc_enabled ? 'info' : 'neutral'}>
                {discordStatus?.connected
                  ? tr('Conectado ao Discord', 'Connected')
                  : cfg.discord_rpc_enabled
                  ? discordStatus?.activity_summary ?? tr('Aguardando Discord / App ID', 'Waiting')
                  : tr('Desativado', 'Disabled')}
              </StatusBadge>
            </div>
            <ToggleSwitch
              checked={cfg.discord_rpc_enabled}
              onChange={(checked) => setCfg({ ...cfg, discord_rpc_enabled: checked })}
              label={tr('Exibir atividade "Jogando Grand Theft Auto VI" no Discord', 'Show Discord Rich Presence activity')}
              description={tr('Também pode ser ligado/desligado com 1 clique na Tela Inicial.', 'Can also be toggled directly on the Home screen.')}
            />
            <div className="flex flex-wrap gap-2 items-end">
              <label className="flex-1 min-w-[220px] space-y-1">
                <span className="text-[#A1A1AA]">
                  Discord Application ID ({tr('Opcional — vazio = GTA VI automático', 'Optional — blank = automatic GTA VI')})
                </span>
                <input
                  value={cfg.discord_app_id}
                  onChange={(e) => setCfg({ ...cfg, discord_app_id: e.target.value })}
                  placeholder={tr('Vazio = automático GTA VI (1445160676522856458)', 'Blank = automatic GTA VI (1445160676522856458)')}
                  className="w-full bg-[#11111B] border border-white/15 rounded-xl px-3 py-2 text-xs text-white font-mono"
                />
              </label>
              <button
                type="button"
                onClick={async () => {
                  try {
                    const [, st] = await api.saveDiscordRpcConfig(cfg.discord_rpc_enabled, cfg.discord_app_id);
                    await onRefresh();
                    onToast('success', st.activity_summary);
                  } catch (e) {
                    onToast('error', formatError(e));
                  }
                }}
                className="px-4 py-2 rounded-xl font-semibold bg-[#8B5CF6]/25 border border-[#8B5CF6] text-white hover:bg-[#8B5CF6]/40"
              >
                {tr('Aplicar / Conectar Discord', 'Apply & Connect Discord')}
              </button>
            </div>
          </div>

          <div className="rounded-xl bg-[#09090F] border border-white/10 p-4 space-y-2 text-xs">
            <div className="font-semibold text-[#A78BFA]">
              {tr('Recursos LARP v1.2.6+', 'LARP v1.2.6+ Flags')}
            </div>
            <ToggleSwitch
              checked={cfg.larp_trainer_enabled}
              onChange={(checked) => setCfg({ ...cfg, larp_trainer_enabled: checked })}
              label={tr('Ativar Menu Trainer integrado (`LARP_TRAINER=1`)', 'Enable built-in Trainer page (`LARP_TRAINER=1`)')}
            />
            <ToggleSwitch
              checked={cfg.larp_hdr_enabled}
              onChange={(checked) => setCfg({ ...cfg, larp_hdr_enabled: checked })}
              label={tr('Ativar saída HDR10 experimental (`LARP_HDR=1`)', 'Enable experimental HDR10 output (`LARP_HDR=1`)')}
            />
          </div>

          <div className="pt-3 border-t border-white/10 flex items-center justify-between">
            <div className="text-xs text-[#A1A1AA]">
              {tr(
                'Restaurar preferências visuais do Nexus (não altera saves, caches nem arquivos do LARP).',
                'Restore Nexus visual preferences (does not alter saves, caches, or LARP files).',
              )}
            </div>
            <button
              type="button"
              onClick={() =>
                onAskModal({
                  title: tr('Restaurar preferências visuais do launcher?', 'Restore launcher visual preferences?'),
                  body: tr(
                    'Redefine apenas preferências visuais (sidebar, animações, perfil visual de controle). Nenhum save, cache ou INI do LARP será modificado.',
                    'Resets only visual preferences (sidebar, animations, controller theme). No save, cache, or LARP INI file will be changed.',
                  ),
                  onConfirm: async () => {
                    await api.resetLauncherUiPreferences();
                    await onRefresh();
                    onToast('info', tr('Preferências visuais restauradas.', 'Visual preferences restored.'));
                  },
                })
              }
              className="px-3.5 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1.5"
            >
              <RotateCcw className="w-3.5 h-3.5" /> {tr('Restaurar preferências visuais', 'Restore visual preferences')}
            </button>
          </div>
        </div>
      )}

      {tab === 'instalacoes' && (
        <div className="nexus-panel rounded-2xl p-5 space-y-4 text-xs">
          <div className="rounded-xl bg-[#8B5CF6]/10 border border-[#8B5CF6]/35 p-3.5 flex flex-wrap items-center justify-between gap-3">
            <div className="space-y-0.5">
              <div className="font-semibold text-white">
                {tr('Assistente de Pasta Unificada Nexus-LARP', 'Unified Nexus-LARP Folder Wizard')}
              </div>
              <div className="text-[#D4D4D8]">
                {tr(
                  'Cria automaticamente <Disco>\\Nexus-LARP\\{larp, data, cache, backups} e permite baixar o LARP em 1 clique.',
                  'Automatically creates <Drive>\\Nexus-LARP\\{larp, data, cache, backups} and lets you download LARP in 1 click.',
                )}
              </div>
            </div>
            <button
              type="button"
              onClick={onOpenFirstRunWizard}
              className="px-4 py-2 rounded-xl text-xs font-semibold bg-[#8B5CF6]/25 border border-[#8B5CF6] text-white hover:bg-[#8B5CF6]/40"
            >
              {tr('Abrir Assistente Nexus-LARP', 'Open Nexus-LARP Wizard')}
            </button>
          </div>

          <div>
            <label className="block font-semibold text-[#A1A1AA] mb-1.5">
              {tr('Pasta da instalação ativa do LARP (`bin\\larp.exe`)', 'Active LARP installation folder (`bin\\larp.exe`)')}
            </label>
            <div className="flex gap-2">
              <input
                value={cfg.larp_dir}
                onChange={(e) => setCfg({ ...cfg, larp_dir: e.target.value })}
                className="flex-1 bg-[#09090F] border border-white/15 rounded-xl px-3 py-2.5 text-sm text-white font-mono"
              />
              <button
                type="button"
                onClick={async () => {
                  const p = await api.pickDirectory(tr('Selecionar pasta do LARP', 'Select LARP folder'));
                  if (p) setCfg({ ...cfg, larp_dir: p });
                }}
                className="px-3.5 py-2 rounded-xl bg-[#191927] border border-white/15 hover:border-white/30 text-white flex items-center gap-1.5"
              >
                <FolderOpen className="w-4 h-4" /> {tr('Escolher', 'Browse')}
              </button>
            </div>
          </div>

          <div>
            <label className="block font-semibold text-[#A1A1AA] mb-1.5">
              {tr('Pasta dos arquivos do jogo (`game_scarlett_master.exe`)', 'Game files folder (`game_scarlett_master.exe`)')}
            </label>
            <div className="flex gap-2">
              <input
                value={cfg.game_dir}
                onChange={(e) => setCfg({ ...cfg, game_dir: e.target.value })}
                className="flex-1 bg-[#09090F] border border-white/15 rounded-xl px-3 py-2.5 text-sm text-white font-mono"
              />
              <button
                type="button"
                onClick={async () => {
                  const p = await api.pickDirectory(tr('Selecionar pasta do jogo', 'Select game folder'));
                  if (p) setCfg({ ...cfg, game_dir: p });
                }}
                className="px-3.5 py-2 rounded-xl bg-[#191927] border border-white/15 hover:border-white/30 text-white flex items-center gap-1.5"
              >
                <FolderOpen className="w-4 h-4" /> {tr('Escolher', 'Browse')}
              </button>
            </div>
          </div>
        </div>
      )}

      {tab === 'armazenamento' && (
        <div className="nexus-panel rounded-2xl p-5 space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-4 rounded-xl bg-[#8B5CF6]/10 border border-[#8B5CF6]/35 p-4">
            <div className="text-sm text-[#D4D4D8]">
              {tr(
                'Use o Assistente de Migração Guiado para mover saves, caches e backups com backup prévio automático e verificação SHA-256.',
                'Use the Guided Migration Wizard to move saves, shader caches, and backups with automatic pre-backup and SHA-256 verification.',
              )}
            </div>
            <button
              type="button"
              onClick={onOpenMigration}
              className="nexus-play-glow px-4 py-2 rounded-xl text-xs font-semibold text-white flex items-center gap-1.5 shrink-0"
            >
              <FolderCog className="w-4 h-4" /> {tr('Abrir Assistente de Migração', 'Open Migration Wizard')}
            </button>
          </div>

          <div className="space-y-3 text-xs">
            <label className="block space-y-1">
              <span className="text-[#A1A1AA]">{tr('Diretório persistente de dados (`LARP_DATA_DIR`)', 'Persistent data directory (`LARP_DATA_DIR`)')}</span>
              <input
                value={cfg.persistent_data_dir ?? ''}
                onChange={(e) =>
                  setCfg({ ...cfg, persistent_data_dir: e.target.value.trim() || null })
                }
                placeholder={`${tr('Padrão', 'Default')} (${snapshot.larp_validation.effective_data_dir})`}
                className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2.5 text-sm text-white font-mono"
              />
            </label>
            <label className="block space-y-1">
              <span className="text-[#A1A1AA]">{tr('Diretório persistente de cache (`LARP_CACHE_DIR`)', 'Persistent cache directory (`LARP_CACHE_DIR`)')}</span>
              <input
                value={cfg.persistent_cache_dir ?? ''}
                onChange={(e) =>
                  setCfg({ ...cfg, persistent_cache_dir: e.target.value.trim() || null })
                }
                placeholder={`${tr('Padrão', 'Default')} (${snapshot.larp_validation.effective_cache_dir})`}
                className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2.5 text-sm text-white font-mono"
              />
            </label>
            <label className="block space-y-1">
              <span className="text-[#A1A1AA]">{tr('Pasta dedicada para backups versionados', 'Dedicated folder for versioned backups')}</span>
              <input
                value={cfg.backups_dir ?? ''}
                onChange={(e) =>
                  setCfg({ ...cfg, backups_dir: e.target.value.trim() || null })
                }
                placeholder={tr('Ex.: E:\\Nexus-LARP\\backups', 'e.g. E:\\Nexus-LARP\\backups')}
                className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2.5 text-sm text-white font-mono"
              />
            </label>
          </div>
        </div>
      )}

      {tab === 'backups' && (
        <div className="nexus-panel rounded-2xl p-5 space-y-3">
          <ToggleSwitch
            checked={cfg.auto_backup_on_launch}
            onChange={(v) => setCfg({ ...cfg, auto_backup_on_launch: v })}
            label={tr('Criar backup completo antes de iniciar o jogo', 'Create full backup before launching game')}
          />
          <ToggleSwitch
            checked={cfg.backup_after_exit}
            onChange={(v) => setCfg({ ...cfg, backup_after_exit: v })}
            label={tr('Criar backup completo após o término da sessão', 'Create full backup after game session exits')}
          />
          <ToggleSwitch
            checked={cfg.backup_before_update}
            onChange={(v) => setCfg({ ...cfg, backup_before_update: v })}
            label={tr('Criar backup completo antes de aplicar atualização do LARP', 'Create full backup before applying LARP update')}
          />
          <ToggleSwitch
            checked={cfg.backup_on_change}
            onChange={(v) => setCfg({ ...cfg, backup_on_change: v })}
            label={tr('Monitorar alterações de saves em segundo plano', 'Monitor save file changes in the background')}
          />
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 pt-2 text-xs">
            <label className="space-y-1">
              <span className="text-[#A1A1AA]">{tr('Intervalo de verificação (segundos)', 'Check interval (seconds)')}</span>
              <input
                type="number"
                min={15}
                max={3600}
                value={cfg.backup_check_interval_sec}
                onChange={(e) =>
                  setCfg({ ...cfg, backup_check_interval_sec: Math.max(15, Number(e.target.value) || 60) })
                }
                className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2.5 text-sm text-white"
              />
            </label>
            <label className="space-y-1">
              <span className="text-[#A1A1AA]">{tr('Limite de retenção de backups gerenciados', 'Managed backup retention limit')}</span>
              <input
                type="number"
                min={3}
                max={100}
                value={cfg.backup_retention_count}
                onChange={(e) =>
                  setCfg({ ...cfg, backup_retention_count: Math.max(3, Number(e.target.value) || 20) })
                }
                className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2.5 text-sm text-white"
              />
            </label>
          </div>
        </div>
      )}

      {tab === 'avancado' && (
        <div className="grid grid-cols-1 xl:grid-cols-2 gap-5">
          <div className="nexus-surface rounded-2xl p-5 space-y-3">
            <div className="text-sm font-bold text-white flex items-center gap-2">
              <Terminal className="w-4 h-4 text-[#A78BFA]" />
              {tr('Log do Nexus Launcher (`launcher.log`)', 'Nexus Launcher Log (`launcher.log`)')}
            </div>
            <pre className="bg-[#09090F] border border-white/10 rounded-xl p-3 font-mono text-[11px] text-[#D4D4D8] max-h-72 overflow-y-auto whitespace-pre-wrap">
              {logs.length ? logs.join('\n') : tr('(sem registros ainda)', '(no entries yet)')}
            </pre>
          </div>

          <div className="nexus-surface rounded-2xl p-5 space-y-3">
            <div className="text-sm font-bold text-white flex items-center gap-2">
              <History className="w-4 h-4 text-[#A78BFA]" />
              {tr('Histórico de Operações', 'Operation History')} ({ops.length})
            </div>
            <div className="space-y-2 max-h-72 overflow-y-auto pr-1 text-xs">
              {ops.length === 0 ? (
                <div className="text-[#A1A1AA]">{tr('Nenhuma operação registrada ainda.', 'No operations recorded yet.')}</div>
              ) : (
                ops.map((o) => (
                  <div key={o.id} className="bg-[#09090F] border border-white/10 rounded-xl p-2.5">
                    <div className="font-semibold text-white">{o.title}</div>
                    <div className="text-[#A1A1AA]">{o.details}</div>
                    <div className="text-[11px] text-[#71717A] mt-0.5">
                      {new Date(o.timestamp).toLocaleString()}
                    </div>
                  </div>
                ))
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
