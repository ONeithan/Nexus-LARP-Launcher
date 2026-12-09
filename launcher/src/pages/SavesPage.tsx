import { useEffect, useState } from 'react';
import {
  AlertTriangle,
  Archive,
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  Clock,
  FolderCog,
  FolderOpen,
  History,
  RotateCcw,
  Save,
  ShieldAlert,
  ShieldCheck,
  Upload,
} from 'lucide-react';
import { StatusBadge } from '../components/ui/StatusBadge';
import { ToggleSwitch } from '../components/ui/ToggleSwitch';
import { useI18n } from '../i18n';
import { api, formatBytes, formatError, formatUnixDate } from '../lib/tauri';
import type { AppSnapshot, SaveBackupMetadata, SaveScanResult } from '../types/api';

interface SavesPageProps {
  snapshot: AppSnapshot;
  onRefresh: () => Promise<void>;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
  onAskModal: (opts: { title: string; body: string; onConfirm?: () => Promise<void> }) => void;
  onOpenMigration: () => void;
}

export function SavesPage({
  snapshot,
  onRefresh,
  onToast,
  onAskModal,
  onOpenMigration,
}: SavesPageProps) {
  const { tr } = useI18n();
  const { config } = snapshot;
  const [scan, setScan] = useState<SaveScanResult | null>(null);
  const [backups, setBackups] = useState<SaveBackupMetadata[]>([]);
  const [busy, setBusy] = useState(false);
  const [expandedSlot, setExpandedSlot] = useState<string | null>(null);

  async function reloadSaves() {
    try {
      const [s, b] = await Promise.all([api.scanSaves(), api.listSaveBackups()]);
      setScan(s);
      setBackups(b);
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  useEffect(() => {
    reloadSaves();
  }, [config.larp_dir, config.persistent_data_dir, config.backups_dir]);

  async function updateBackupConfig(patch: Partial<typeof config>) {
    try {
      await api.saveLauncherConfig({ ...config, ...patch });
      await onRefresh();
    } catch (e) {
      onToast('error', formatError(e));
    }
  }

  async function handleBackupNow() {
    try {
      setBusy(true);
      const b = await api.createSaveBackup('manual');
      await reloadSaves();
      onToast('success', `Backup criado: ${b.id} (${b.file_count} arquivos).`);
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleImportFolder() {
    const dir = await api.pickDirectory('Selecionar pasta de save (ex.: v1 ou SARC0000~...)');
    if (!dir) return;
    try {
      setBusy(true);
      const msg = await api.importExternalSave(dir);
      await reloadSaves();
      onToast('success', msg);
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleImportZip() {
    const file = await api.pickFile('Selecionar arquivo ZIP de save', [
      { name: 'Arquivo ZIP', extensions: ['zip'] },
    ]);
    if (!file) return;
    try {
      setBusy(true);
      const msg = await api.importExternalSave(file);
      await reloadSaves();
      onToast('success', msg);
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleExportZip() {
    const dest = await api.saveFile(
      'Exportar saves e storage como ZIP',
      `nexus-larp-saves-${snapshot.game_validation.title_id}.zip`,
      [{ name: 'ZIP', extensions: ['zip'] }],
    );
    if (!dest) return;
    try {
      setBusy(true);
      const count = await api.exportSavesZip(dest);
      onToast('success', `${count} arquivos exportados com sucesso.`);
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  const running = snapshot.running_status.running;
  const quotaPct = scan
    ? Math.min(100, (scan.total_quota_used_bytes / scan.quota_limit_bytes) * 100)
    : 0;

  return (
    <div className="space-y-6 w-full">
      {/* Cabeçalho AAA com ações de proteção */}
      <div className="nexus-panel rounded-2xl p-5 flex flex-wrap items-center justify-between gap-4">
        <div className="space-y-1">
          <h2 className="text-xl font-bold text-[#F4F4F5]">{tr('Gerenciador de Saves & Proteção', 'Save Manager & Protection')}</h2>
          <p className="text-xs text-[#A1A1AA]">
            {tr('Dados ativos', 'Active data')}: <code className="text-[#A78BFA]">{scan?.effective_data_dir ?? '—'}</code> ·{' '}
            Backups: <code className="text-[#34D399]">{config.backups_dir ?? tr('Padrão ao lado dos dados', 'Default alongside data')}</code>
          </p>
        </div>

        <div className="flex flex-wrap gap-2">
          <button
            type="button"
            disabled={busy}
            onClick={handleBackupNow}
            title={
              running
                ? tr('Seguro mesmo com o jogo rodando — copia em segundo plano sem travar a janela', 'Safe even while game runs — copies in background without UI freeze')
                : tr('Criar backup completo em segundo plano', 'Create full backup in background')
            }
            className="nexus-play-glow px-4 py-2 rounded-xl text-xs font-semibold text-white flex items-center gap-1.5 disabled:opacity-40"
          >
            <Save className="w-4 h-4" />
            {running ? tr('Backup em 2º plano', 'Background Backup') : tr('Criar Backup Agora', 'Create Backup Now')}
          </button>
          <button
            type="button"
            disabled={busy || running}
            onClick={handleImportFolder}
            title={
              running
                ? tr('Feche o jogo para importar saves com segurança', 'Close the game first to import saves safely')
                : undefined
            }
            className="px-3.5 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 hover:border-white/25 text-[#F4F4F5] flex items-center gap-1.5 disabled:opacity-40 disabled:cursor-not-allowed"
          >
            <Upload className="w-3.5 h-3.5" />
            {tr('Importar pasta', 'Import Folder')}
          </button>
          <button
            type="button"
            disabled={busy || running}
            onClick={handleImportZip}
            title={
              running
                ? tr('Feche o jogo para importar saves com segurança', 'Close the game first to import saves safely')
                : undefined
            }
            className="px-3.5 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 hover:border-white/25 text-[#F4F4F5] flex items-center gap-1.5 disabled:opacity-40 disabled:cursor-not-allowed"
          >
            <Upload className="w-3.5 h-3.5" />
            {tr('Importar ZIP', 'Import ZIP')}
          </button>
          <button
            type="button"
            disabled={busy}
            onClick={handleExportZip}
            className="px-3.5 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 hover:border-white/25 text-[#F4F4F5] flex items-center gap-1.5"
          >
            <Archive className="w-3.5 h-3.5" />
            {tr('Exportar ZIP', 'Export ZIP')}
          </button>
          <button
            type="button"
            onClick={onOpenMigration}
            className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#8B5CF6]/15 border border-[#8B5CF6]/40 text-[#A78BFA] hover:bg-[#8B5CF6]/25 flex items-center gap-1.5"
          >
            <FolderCog className="w-3.5 h-3.5" />
            {tr('Migrar para Pasta Persistente', 'Migrate to Persistent Folder')}
          </button>
        </div>
      </div>

      {/* Alerta de conflito Autosave vs Manual */}
      {scan?.conflict_warning && (
        <div className="rounded-2xl bg-amber-500/10 border border-amber-500/35 p-4 flex flex-wrap items-center justify-between gap-4">
          <div className="flex items-start gap-3 min-w-0 flex-1">
            <ShieldAlert className="w-5 h-5 text-amber-400 shrink-0 mt-0.5" />
            <div className="space-y-1 text-sm text-amber-200">
              <div>{scan.conflict_warning.message}</div>
              {running && (
                <div className="text-xs text-amber-300/90 font-medium">
                  {tr(
                    'Jogo em execução: feche o jogo antes de priorizar o slot manual (evita conflito com o autosave aberto).',
                    'Game is running: close the game before prioritizing the manual slot (prevents corrupting active saves).',
                  )}
                </div>
              )}
            </div>
          </div>
          <button
            type="button"
            disabled={busy || running}
            title={
              running
                ? tr('Feche o jogo para priorizar o slot manual com segurança', 'Close the game to safely prioritize the manual slot')
                : tr('Cria backup completo e coloca o slot manual no topo', 'Creates a full backup and makes the manual slot load first')
            }
            onClick={() =>
              onAskModal({
                title: tr('Priorizar save manual?', 'Prioritize manual save?'),
                body: tr(
                  `O Nexus criará um backup completo antes de arquivar o autosave '${scan.conflict_warning?.autosave_folder}' e atualizar o timestamp do slot manual para o jogo carregá-lo automaticamente.`,
                  `Nexus will create a full backup before archiving autosave '${scan.conflict_warning?.autosave_folder}' and refreshing the manual slot timestamp so the game loads it first.`,
                ),
                onConfirm: async () => {
                  try {
                    setBusy(true);
                    await api.prioritizeManualSlot(scan.conflict_warning!.manual_folder);
                    await reloadSaves();
                    await onRefresh();
                    onToast('success', tr('Slot manual priorizado com backup prévio.', 'Manual slot prioritized with full backup.'));
                  } finally {
                    setBusy(false);
                  }
                },
              })
            }
            className="px-4 py-2 rounded-xl text-xs font-semibold bg-amber-500 hover:bg-amber-400 text-slate-950 shrink-0 disabled:opacity-40 disabled:cursor-not-allowed cursor-pointer"
          >
            {tr('Priorizar slot manual (com backup)', 'Prioritize manual slot (with backup)')}
          </button>
        </div>
      )}

      {/* Resumo de Quota / Integridade XUID / Storage */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <div className="nexus-surface rounded-2xl p-4 space-y-2">
          <div className="text-xs text-[#A1A1AA]">{tr('Cota XGameSave em uso', 'XGameSave Quota Used')}</div>
          <div className="text-base font-bold text-[#F4F4F5]">
            {formatBytes(scan?.total_quota_used_bytes ?? 0)} / {formatBytes(scan?.quota_limit_bytes ?? 0)}
          </div>
          <div className="h-2 rounded-full bg-white/10 overflow-hidden">
            <div className="h-full bg-gradient-to-r from-[#8B5CF6] to-[#6366F1]" style={{ width: `${Math.max(1, quotaPct)}%` }} />
          </div>
        </div>
        <div className="nexus-surface rounded-2xl p-4 flex items-center justify-between">
          <div>
            <div className="text-xs text-[#A1A1AA]">{tr('Conta / XUID ativo', 'Active Account / XUID')}</div>
            <div className="text-base font-bold font-mono text-[#F4F4F5] mt-1">{scan?.xuid ?? '—'}</div>
          </div>
          <StatusBadge tone={scan?.xuid_compatible ? 'success' : 'error'}>
            {scan?.xuid_compatible ? 'XUID LARP' : tr('XUID divergente', 'XUID mismatch')}
          </StatusBadge>
        </div>
        <div className="nexus-surface rounded-2xl p-4 flex items-center justify-between">
          <div>
            <div className="text-xs text-[#A1A1AA]">{tr('Pasta storage/', 'storage/ Folder')}</div>
            <div className="text-sm font-semibold text-[#F4F4F5] mt-1">
              {scan?.storage_has_settings
                ? tr('settings.xml presente', 'settings.xml present')
                : scan?.storage_exists
                ? tr('Existente', 'Present')
                : tr('Ausente', 'Missing')}
            </div>
          </div>
          <StatusBadge tone={scan?.storage_exists ? 'success' : 'error'}>
            {scan?.storage_exists ? tr('Íntegro', 'Healthy') : tr('Crítico', 'Missing')}
          </StatusBadge>
        </div>
      </div>

      {/* Slots estilo Menu Carregar Jogo + 5 Dimensões de Verificação */}
      <section className="space-y-3">
        <div className="flex items-center justify-between">
          <h3 className="text-sm font-bold uppercase tracking-wider text-[#A1A1AA]">
            {tr(`Slots Detectados (${scan?.containers.length ?? 0})`, `Detected Slots (${scan?.containers.length ?? 0})`)}
          </h3>
          {scan && (
            <button
              type="button"
              onClick={() => api.openFolder(scan.effective_data_dir)}
              className="text-xs text-[#A78BFA] hover:underline flex items-center gap-1"
            >
              <FolderOpen className="w-3.5 h-3.5" /> {tr('Abrir pasta de dados', 'Open data folder')}
            </button>
          )}
        </div>

        {!scan || scan.containers.length === 0 ? (
          <div className="nexus-surface rounded-2xl p-8 text-center text-sm text-[#A1A1AA]">
            {tr('Nenhum container de save encontrado em', 'No save containers found in')} <code>{scan?.effective_data_dir}</code>.
          </div>
        ) : (
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            {scan.containers.map((c) => {
              const expanded = expandedSlot === c.folder_name;
              const v = c.verification;
              return (
                <div
                  key={c.folder_name}
                  className="nexus-panel rounded-2xl p-5 space-y-4 border border-white/10"
                >
                  <div className="flex items-start justify-between gap-3">
                    <div className="space-y-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <span className="text-lg font-bold text-white">
                          {c.mission_title ?? c.container_name}
                        </span>
                        <StatusBadge tone={c.is_autosave ? 'warning' : 'purple'}>
                          {c.is_autosave
                            ? 'Autosave'
                            : c.is_manual_slot
                            ? `${tr('Slot Manual', 'Manual Slot')} ${c.slot_index ?? ''}`
                            : tr('Sistema', 'System')}
                        </StatusBadge>
                      </div>
                      <div className="text-xs text-[#A1A1AA]">
                        {tr('Progresso:', 'Progress:')}{' '}
                        <strong className="text-[#F4F4F5]">
                          {c.progress_percent !== null && c.progress_percent !== undefined
                            ? `${c.progress_percent.toFixed(2)}%`
                            : tr('Indisponível', 'Unavailable')}
                        </strong>{' '}
                        · {tr('Personagem:', 'Character:')} <strong className="text-[#D4D4D8]">{tr('Indisponível', 'Unavailable')}</strong> · {tr('Tempo de jogo:', 'Playtime:')}{' '}
                        <strong className="text-[#D4D4D8]">{tr('Indisponível', 'Unavailable')}</strong>
                      </div>
                      <div className="text-xs text-[#A1A1AA] flex items-center gap-2">
                        <Clock className="w-3.5 h-3.5" />
                        <span>Manifesto: {formatUnixDate(c.manifest_modified_unix)}</span>
                        <span>· {formatBytes(c.total_size_bytes)}</span>
                      </div>
                    </div>

                    <StatusBadge tone={backups.length > 0 ? 'success' : 'neutral'}>
                      {backups.length > 0 ? tr('Backup disponível', 'Backup available') : tr('Sem backup ainda', 'No backup yet')}
                    </StatusBadge>
                  </div>

                  {/* 5 dimensões reais de verificação */}
                  <div className="grid grid-cols-2 sm:grid-cols-5 gap-1.5 text-[11px]">
                    {[
                      { label: tr('Estrutura', 'Structure'), ok: v.structure_valid },
                      { label: tr('IDs XUID/Hash', 'XUID/Hash IDs'), ok: v.ids_compatible },
                      { label: tr('Esquema ASAV', 'ASAV Schema'), ok: v.schema_compatible },
                      { label: tr('Reconh. Jogo', 'Game Load Check'), ok: v.game_recognition_verified, pending: true },
                      { label: tr('Carga Gameplay', 'Gameplay Load'), ok: v.gameplay_load_verified, pending: true },
                    ].map((dim) => (
                      <div
                        key={dim.label}
                        className={`rounded-lg px-2 py-1.5 border text-center ${
                          dim.ok
                            ? 'bg-[#34D399]/10 border-[#34D399]/30 text-[#34D399]'
                            : dim.pending
                            ? 'bg-[#FBBF24]/10 border-[#FBBF24]/25 text-[#FDE68A]'
                            : 'bg-rose-500/10 border-rose-500/30 text-rose-300'
                        }`}
                      >
                        <div className="font-semibold">{dim.label}</div>
                        <div>
                          {dim.ok
                            ? tr('Verificado', 'Verified')
                            : dim.pending
                            ? tr('Aguardando teste', 'Pending test')
                            : tr('Divergente', 'Mismatch')}
                        </div>
                      </div>
                    ))}
                  </div>

                  {c.issues.length > 0 && (
                    <div className="rounded-xl bg-rose-500/10 border border-rose-500/30 p-2.5 text-xs text-rose-200 space-y-1">
                      {c.issues.map((iss) => (
                        <div key={iss} className="flex items-center gap-1.5">
                          <AlertTriangle className="w-3.5 h-3.5 shrink-0" />
                          <span>{iss}</span>
                        </div>
                      ))}
                    </div>
                  )}

                  {/* Acordeão discreto de Detalhes Técnicos */}
                  <button
                    type="button"
                    onClick={() => setExpandedSlot(expanded ? null : c.folder_name)}
                    className="text-xs text-[#A1A1AA] hover:text-white flex items-center gap-1.5"
                  >
                    {expanded ? <ChevronUp className="w-3.5 h-3.5" /> : <ChevronDown className="w-3.5 h-3.5" />}
                    {expanded ? tr('Ocultar detalhes técnicos', 'Hide technical details') : tr('Detalhes técnicos do container', 'Container technical details')}
                  </button>

                  {expanded && (
                    <div className="rounded-xl bg-[#09090F] border border-white/10 p-3 text-xs font-mono text-[#D4D4D8] space-y-1">
                      <div>Container: {c.container_name} ({c.folder_name}) · {tr('Versão ativa:', 'Active version:')} {c.active_version}</div>
                      <div>XUID: {c.xuid} · SCID: {c.scid}</div>
                      <div>Blobs ({c.blob_count}): {c.blob_names.join(', ')}</div>
                      <div>
                        ASAV v{c.asav_version ?? '—'} · Schema GUID: {c.schema_guid_hex ?? '—'}
                      </div>
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </section>

      {/* Automação de Backups + Histórico */}
      <section className="grid grid-cols-1 xl:grid-cols-12 gap-5">
        <div className="xl:col-span-5 nexus-panel rounded-2xl p-5 space-y-3">
          <div className="text-sm font-bold text-[#F4F4F5] flex items-center gap-2">
            <ShieldCheck className="w-4 h-4 text-[#34D399]" />
            {tr('Política Automática de Backups', 'Automatic Backup Policy')}
          </div>

          <ToggleSwitch
            checked={config.auto_backup_on_launch}
            onChange={(v) => updateBackupConfig({ auto_backup_on_launch: v })}
            label={tr('Backup automático antes de iniciar o jogo', 'Auto-backup before game launch')}
          />
          <ToggleSwitch
            checked={config.backup_after_exit}
            onChange={(v) => updateBackupConfig({ backup_after_exit: v })}
            label={tr('Backup automático após encerrar o jogo', 'Auto-backup after game exit')}
          />
          <ToggleSwitch
            checked={config.backup_before_update}
            onChange={(v) => updateBackupConfig({ backup_before_update: v })}
            label={tr('Backup automático antes de atualizar o LARP', 'Auto-backup before updating LARP')}
          />
          <ToggleSwitch
            checked={config.backup_on_change}
            onChange={(v) => updateBackupConfig({ backup_on_change: v })}
            label={tr('Monitorar alterações de save em segundo plano (manual e autosave)', 'Monitor save changes in background (manual & autosave)')}
            description={tr('Ativo por padrão: detecta qualquer save manual ou autosave em segundo plano (inclusive com o jogo aberto) e gera backup automático.', 'Enabled by default: detects any manual or autosave write in background (even while playing) and creates an automatic backup.')}
          />

          <div className="grid grid-cols-2 gap-3 pt-2">
            <label className="text-xs space-y-1">
              <span className="text-[#A1A1AA]">{tr('Intervalo (seg)', 'Interval (sec)')}</span>
              <input
                type="number"
                min={15}
                max={3600}
                value={config.backup_check_interval_sec}
                onChange={(e) =>
                  updateBackupConfig({
                    backup_check_interval_sec: Math.max(15, Number(e.target.value) || 60),
                  })
                }
                className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-white"
              />
            </label>
            <label className="text-xs space-y-1">
              <span className="text-[#A1A1AA]">{tr('Retenção máx. (versões)', 'Max retention (versions)')}</span>
              <input
                type="number"
                min={3}
                max={100}
                value={config.backup_retention_count}
                onChange={(e) =>
                  updateBackupConfig({
                    backup_retention_count: Math.max(3, Number(e.target.value) || 20),
                  })
                }
                className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-white"
              />
            </label>
          </div>
        </div>

        <div className="xl:col-span-7 nexus-panel rounded-2xl p-5 space-y-3">
          <div className="flex items-center justify-between">
            <div className="text-sm font-bold text-[#F4F4F5] flex items-center gap-2">
              <History className="w-4 h-4 text-[#A78BFA]" />
              {tr('Backups Versionados', 'Versioned Backups')} ({backups.length})
            </div>
            {config.backups_dir && (
              <button
                type="button"
                onClick={() => api.openFolder(config.backups_dir!)}
                className="text-xs text-[#A78BFA] hover:underline"
              >
                {tr('Abrir pasta de backups', 'Open backups folder')}
              </button>
            )}
          </div>

          {backups.length === 0 ? (
            <div className="text-sm text-[#A1A1AA] py-8 text-center">
              {tr('Nenhum backup criado pelo Nexus ainda. Clique em "Criar Backup Agora".', 'No Nexus backups created yet. Click "Create Backup Now".')}
            </div>
          ) : (
            <div className="space-y-2 max-h-[320px] overflow-y-auto pr-1">
              {backups.map((b) => (
                <div
                  key={b.id}
                  className="bg-[#09090F] border border-white/10 rounded-xl p-3 flex flex-wrap items-center justify-between gap-3"
                >
                  <div className="space-y-0.5">
                    <div className="text-sm font-semibold text-white flex items-center gap-2">
                      <CheckCircle2 className="w-3.5 h-3.5 text-[#34D399]" />
                      <span>{b.id}</span>
                      <StatusBadge tone="info">{b.reason}</StatusBadge>
                    </div>
                    <div className="text-xs text-[#A1A1AA]">
                      {new Date(b.created_at).toLocaleString()} · {b.file_count} {tr('arquivos', 'files')} ·{' '}
                      {formatBytes(b.total_size_bytes)} · LARP {b.larp_version}
                    </div>
                  </div>

                  <button
                    type="button"
                    disabled={busy || running}
                    title={
                      running
                        ? tr('Feche o jogo para restaurar saves com segurança', 'Close the game first to restore saves safely')
                        : undefined
                    }
                    onClick={() =>
                      onAskModal({
                        title: tr(`Restaurar backup ${b.id}?`, `Restore backup ${b.id}?`),
                        body: tr(
                          'Por segurança, um novo backup do estado atual será criado automaticamente antes de restaurar este snapshot.',
                          'For safety, a fresh backup of the current state will be created automatically before restoring this snapshot.',
                        ),
                        onConfirm: async () => {
                          await api.restoreSaveBackup(b.id);
                          await reloadSaves();
                          onToast('success', tr(`Backup ${b.id} restaurado.`, `Backup ${b.id} restored.`));
                        },
                      })
                    }
                    className="px-3 py-1.5 rounded-lg text-xs font-semibold bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1.5 disabled:opacity-40 disabled:cursor-not-allowed"
                  >
                    <RotateCcw className="w-3.5 h-3.5" />
                    {tr('Restaurar', 'Restore')}
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>
      </section>
    </div>
  );
}
