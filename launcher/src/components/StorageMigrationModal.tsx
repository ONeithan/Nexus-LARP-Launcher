import { useEffect, useState } from 'react';
import {
  AlertTriangle,
  ArrowRight,
  CheckCircle2,
  FolderOpen,
  HardDrive,
  Info,
  RotateCcw,
  ShieldCheck,
} from 'lucide-react';
import { Modal } from './Modal';
import { useI18n } from '../i18n';
import { api, formatBytes, formatError } from '../lib/tauri';
import type {
  BackgroundJobProgress,
  MigrationExecuteRequest,
  MigrationPlan,
  MigrationResult,
} from '../types/api';

interface StorageMigrationModalProps {
  open: boolean;
  onClose: () => void;
  currentDataDir: string;
  currentCacheDir: string;
  currentBackupsDir: string;
  running: boolean;
  jobProgress: BackgroundJobProgress | null;
  onMigrated: () => Promise<void>;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
}

function deriveSiblingDir(currentPath: string, folderName: string): string {
  const cleaned = currentPath.trim().replace(/[\\/]+$/, '');
  if (!cleaned) return '';
  const lastSlash = Math.max(cleaned.lastIndexOf('\\'), cleaned.lastIndexOf('/'));
  if (lastSlash <= 0) return '';
  const parent = cleaned.slice(0, lastSlash);
  const grandSlash = Math.max(parent.lastIndexOf('\\'), parent.lastIndexOf('/'));
  const rootParent = grandSlash > 0 ? parent.slice(0, grandSlash) : parent;
  return `${rootParent}\\${folderName}`;
}

export function StorageMigrationModal({
  open,
  onClose,
  currentDataDir,
  currentCacheDir,
  currentBackupsDir,
  running,
  jobProgress,
  onMigrated,
  onToast,
}: StorageMigrationModalProps) {
  const { tr } = useI18n();
  const [step, setStep] = useState<1 | 2 | 3>(1);
  const [targetDataDir, setTargetDataDir] = useState(() =>
    deriveSiblingDir(currentDataDir, 'Nexus-LARP-Data'),
  );
  const [targetCacheDir, setTargetCacheDir] = useState(() =>
    deriveSiblingDir(currentCacheDir, 'Nexus-LARP-Cache'),
  );
  const [targetBackupsDir, setTargetBackupsDir] = useState(
    () => currentBackupsDir || deriveSiblingDir(currentDataDir, 'Nexus-LARP-Backups'),
  );
  const [migrateData, setMigrateData] = useState(true);
  const [migrateCache, setMigrateCache] = useState(true);
  const [conflictStrategy, setConflictStrategy] =
    useState<MigrationExecuteRequest['conflict_strategy']>('merge_preserve_newer');
  const [plan, setPlan] = useState<MigrationPlan | null>(null);
  const [result, setResult] = useState<MigrationResult | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (open) {
      if (!targetDataDir) setTargetDataDir(deriveSiblingDir(currentDataDir, 'Nexus-LARP-Data'));
      if (!targetCacheDir) setTargetCacheDir(deriveSiblingDir(currentCacheDir, 'Nexus-LARP-Cache'));
      if (!targetBackupsDir) {
        setTargetBackupsDir(
          currentBackupsDir || deriveSiblingDir(currentDataDir, 'Nexus-LARP-Backups'),
        );
      }
    }
  }, [open, currentDataDir, currentCacheDir, currentBackupsDir]);

  const handleAnalyze = async () => {
    try {
      setBusy(true);
      const p = await api.inspectStorageMigration(
        targetDataDir,
        targetCacheDir,
        targetBackupsDir,
      );
      setPlan(p);
      setStep(2);
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  };

  const handleExecute = async () => {
    try {
      setBusy(true);
      const res = await api.executeStorageMigration({
        target_data_dir: targetDataDir,
        target_cache_dir: targetCacheDir,
        target_backups_dir: targetBackupsDir,
        migrate_data: migrateData,
        migrate_cache: migrateCache,
        conflict_strategy: conflictStrategy,
      });
      setResult(res);
      setStep(3);
      await onMigrated();
      onToast('success', res.message);
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  };

  const handleRollback = async () => {
    try {
      setBusy(true);
      await api.rollbackStorageMigration();
      await onMigrated();
      onToast(
        'info',
        tr(
          'Ponteiros restaurados para a configuração anterior sem apagar arquivos.',
          'Directory pointers restored to previous configuration without deleting files.',
        ),
      );
      setStep(1);
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title={tr(
        'Assistente de Migração e Separação de Armazenamento',
        'Storage Separation & Migration Wizard',
      )}
      maxWidthClass="max-w-3xl"
      footer={
        step === 1 ? (
          <>
            <button
              type="button"
              onClick={onClose}
              className="px-4 py-2 rounded-xl text-sm text-[#A1A1AA] hover:text-white hover:bg-white/5"
            >
              {tr('Cancelar', 'Cancel')}
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={handleAnalyze}
              className="nexus-play-glow px-5 py-2 rounded-xl text-sm font-semibold text-white flex items-center gap-2 disabled:opacity-40"
            >
              <span>
                {busy
                  ? tr('Analisando discos...', 'Analyzing disks...')
                  : tr('Analisar espaço e conflitos', 'Analyze space & conflicts')}
              </span>
              <ArrowRight className="w-4 h-4" />
            </button>
          </>
        ) : step === 2 ? (
          <>
            <button
              type="button"
              disabled={busy}
              onClick={() => setStep(1)}
              className="px-4 py-2 rounded-xl text-sm text-[#A1A1AA] hover:text-white hover:bg-white/5"
            >
              {tr('Voltar', 'Back')}
            </button>
            <button
              type="button"
              disabled={busy || !plan?.can_proceed}
              onClick={handleExecute}
              className="nexus-play-glow px-5 py-2 rounded-xl text-sm font-semibold text-white flex items-center gap-2 disabled:opacity-40"
            >
              <ShieldCheck className="w-4 h-4" />
              <span>
                {busy
                  ? tr('Migrando em 2º plano...', 'Migrating in background...')
                  : tr('Criar backup e migrar agora', 'Create backup & migrate now')}
              </span>
            </button>
          </>
        ) : (
          <>
            <button
              type="button"
              disabled={busy}
              onClick={handleRollback}
              className="px-4 py-2 rounded-xl text-sm text-[#FBBF24] border border-[#FBBF24]/30 hover:bg-[#FBBF24]/10 flex items-center gap-1.5"
            >
              <RotateCcw className="w-4 h-4" />
              {tr('Desfazer ponteiros (Rollback)', 'Undo pointers (Rollback)')}
            </button>
            <button
              type="button"
              onClick={onClose}
              className="nexus-play-glow px-5 py-2 rounded-xl text-sm font-semibold text-white"
            >
              {tr('Concluir', 'Done')}
            </button>
          </>
        )
      }
    >
      {running && (
        <div className="mb-4 rounded-xl bg-[#8B5CF6]/15 border border-[#8B5CF6]/40 p-3 text-xs text-[#E4E4E7] flex items-start gap-2">
          <Info className="w-4 h-4 text-[#A78BFA] shrink-0 mt-0.5" />
          <span>
            {tr(
              'Jogo aberto: a migração funciona normalmente em segundo plano sem fechar sua sessão. Arquivos bloqueados pelo jogo serão ignorados com segurança e os novos caminhos passam a valer na próxima vez que você iniciar o jogo.',
              'Game running: migration runs safely in the background without closing your session. Any files locked by the game are skipped safely, and the new paths take effect the next time you launch the game.',
            )}
          </span>
        </div>
      )}

      {step === 1 && (
        <div className="space-y-4">
          <div className="rounded-xl bg-[#191927] border border-white/10 p-4 text-sm text-[#A1A1AA]">
            {tr(
              `Separa saves e caches da pasta substituível do LARP (${currentDataDir || '—'}) para pastas persistentes dedicadas, garantindo que futuras atualizações do LARP nunca colidam com seus saves e shaders. Os arquivos originais não serão apagados.`,
              `Separates saves and caches out of the replaceable LARP folder (${currentDataDir || '—'}) into dedicated persistent folders, ensuring future LARP updates never overwrite your saves or shaders. Original files are never deleted.`,
            )}
          </div>

          <div className="space-y-3">
            <div>
              <label className="block text-xs font-semibold uppercase tracking-wider text-[#A1A1AA] mb-1.5">
                {tr('Dados e Saves Persistentes (LARP_DATA_DIR)', 'Persistent Data & Saves (LARP_DATA_DIR)')}
              </label>
              <div className="flex gap-2">
                <input
                  type="text"
                  value={targetDataDir}
                  onChange={(e) => setTargetDataDir(e.target.value)}
                  placeholder="Ex.: C:\Nexus-LARP-Data"
                  className="flex-1 bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-[#F4F4F5]"
                />
                <button
                  type="button"
                  onClick={async () => {
                    const p = await api.pickDirectory(tr('Escolher pasta de Dados (LARP_DATA_DIR)', 'Choose Data folder (LARP_DATA_DIR)'));
                    if (p) setTargetDataDir(p);
                  }}
                  className="px-3 py-2 rounded-xl bg-[#191927] border border-white/10 hover:border-white/25 text-xs flex items-center gap-1.5"
                >
                  <FolderOpen className="w-4 h-4" /> {tr('Escolher', 'Browse')}
                </button>
              </div>
              <div className="text-xs text-[#A1A1AA] mt-1">
                {tr('Atual', 'Current')}: {currentDataDir || '—'}
              </div>
            </div>

            <div>
              <label className="block text-xs font-semibold uppercase tracking-wider text-[#A1A1AA] mb-1.5">
                {tr(
                  'Caches de Shaders e Pipelines (LARP_CACHE_DIR — recomendado em SSD/NVMe)',
                  'Shader & Pipeline Caches (LARP_CACHE_DIR — SSD/NVMe recommended)',
                )}
              </label>
              <div className="flex gap-2">
                <input
                  type="text"
                  value={targetCacheDir}
                  onChange={(e) => setTargetCacheDir(e.target.value)}
                  placeholder="Ex.: C:\Nexus-LARP-Cache"
                  className="flex-1 bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-[#F4F4F5]"
                />
                <button
                  type="button"
                  onClick={async () => {
                    const p = await api.pickDirectory(tr('Escolher pasta de Caches (LARP_CACHE_DIR)', 'Choose Cache folder (LARP_CACHE_DIR)'));
                    if (p) setTargetCacheDir(p);
                  }}
                  className="px-3 py-2 rounded-xl bg-[#191927] border border-white/10 hover:border-white/25 text-xs flex items-center gap-1.5"
                >
                  <FolderOpen className="w-4 h-4" /> {tr('Escolher', 'Browse')}
                </button>
              </div>
              <div className="text-xs text-[#A1A1AA] mt-1">
                {tr('Atual', 'Current')}: {currentCacheDir || '—'}
              </div>
            </div>

            <div>
              <label className="block text-xs font-semibold uppercase tracking-wider text-[#A1A1AA] mb-1.5">
                {tr(
                  'Backups Versionados do Nexus (recomendado em um disco secundário)',
                  'Nexus Versioned Backups (secondary drive recommended)',
                )}
              </label>
              <div className="flex gap-2">
                <input
                  type="text"
                  value={targetBackupsDir}
                  onChange={(e) => setTargetBackupsDir(e.target.value)}
                  placeholder="Ex.: C:\Nexus-LARP-Backups"
                  className="flex-1 bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-sm text-[#F4F4F5]"
                />
                <button
                  type="button"
                  onClick={async () => {
                    const p = await api.pickDirectory(tr('Escolher pasta de Backups', 'Choose Backups folder'));
                    if (p) setTargetBackupsDir(p);
                  }}
                  className="px-3 py-2 rounded-xl bg-[#191927] border border-white/10 hover:border-white/25 text-xs flex items-center gap-1.5"
                >
                  <FolderOpen className="w-4 h-4" /> {tr('Escolher', 'Browse')}
                </button>
              </div>
            </div>
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1">
            <label className="flex items-center gap-2.5 p-3 rounded-xl bg-[#09090F] border border-white/10 cursor-pointer">
              <input
                type="checkbox"
                checked={migrateData}
                onChange={(e) => setMigrateData(e.target.checked)}
                className="accent-[#8B5CF6]"
              />
              <span className="text-sm">{tr('Copiar saves, storage e configurações', 'Copy saves, storage & configs')}</span>
            </label>
            <label className="flex items-center gap-2.5 p-3 rounded-xl bg-[#09090F] border border-white/10 cursor-pointer">
              <input
                type="checkbox"
                checked={migrateCache}
                onChange={(e) => setMigrateCache(e.target.checked)}
                className="accent-[#8B5CF6]"
              />
              <span className="text-sm">{tr('Copiar caches de shaders/pipelines/DirectStorage', 'Copy shader/pipeline/DirectStorage caches')}</span>
            </label>
          </div>
        </div>
      )}

      {step === 2 && plan && (
        <div className="space-y-4">
          {plan.blocking_reasons.length > 0 && (
            <div className="rounded-xl bg-rose-500/15 border border-rose-500/35 p-3.5 text-sm text-rose-200 space-y-1">
              {plan.blocking_reasons.map((r) => (
                <div key={r} className="flex items-center gap-2">
                  <AlertTriangle className="w-4 h-4 shrink-0" />
                  <span>{r}</span>
                </div>
              ))}
            </div>
          )}

          {[plan.data_check, plan.cache_check].map((chk) => (
            <div key={chk.label} className="rounded-xl bg-[#09090F] border border-white/10 p-4 space-y-2">
              <div className="flex items-center justify-between">
                <div className="font-semibold text-[#F4F4F5] flex items-center gap-2">
                  <HardDrive className="w-4 h-4 text-[#A78BFA]" />
                  {chk.label}
                </div>
                <span className="text-xs px-2.5 py-0.5 rounded-full bg-white/5 text-[#A1A1AA]">
                  {tr('Livre no destino', 'Free at destination')}: {formatBytes(chk.volume_free_bytes)}
                </span>
              </div>
              <div className="text-xs text-[#A1A1AA]">
                {tr('Origem', 'Source')}: <code className="text-[#F4F4F5]">{chk.source_dir}</code> ({chk.source_file_count} {tr('arquivos', 'files')} · {formatBytes(chk.source_size_bytes)})
              </div>
              <div className="text-xs text-[#A1A1AA]">
                {tr('Destino', 'Destination')}: <code className="text-[#F4F4F5]">{chk.target_dir}</code>
              </div>
              {chk.target_has_existing_files && (
                <div className="text-xs text-[#FBBF24]">
                  {tr(`Destino já possui ${chk.target_existing_count} arquivo(s).`, `Destination already contains ${chk.target_existing_count} file(s).`)}
                </div>
              )}
            </div>
          ))}

          <div>
            <div className="text-xs font-semibold uppercase tracking-wider text-[#A1A1AA] mb-2">
              {tr('Política caso já existam arquivos no destino', 'Conflict policy if destination already has files')}
            </div>
            <div className="grid grid-cols-1 sm:grid-cols-3 gap-2">
              {[
                {
                  id: 'merge_preserve_newer',
                  title: tr('Mesclar (mais recentes)', 'Merge (preserve newer)'),
                  desc: tr('Copia apenas arquivos ausentes ou mais novos.', 'Copies only missing or newer files.'),
                },
                {
                  id: 'backup_and_overwrite',
                  title: tr('Backup + sobrescrever', 'Backup + overwrite'),
                  desc: tr('Salva snapshot do destino e replica a origem.', 'Snapshots destination and mirrors source.'),
                },
                {
                  id: 'keep_destination',
                  title: tr('Manter destino atual', 'Keep existing destination'),
                  desc: tr('Apenas aponta o LARP para os arquivos já existentes.', 'Only points LARP to the existing files.'),
                },
              ].map((opt) => (
                <button
                  key={opt.id}
                  type="button"
                  onClick={() =>
                    setConflictStrategy(opt.id as MigrationExecuteRequest['conflict_strategy'])
                  }
                  className={`p-3 rounded-xl border text-left transition-all ${
                    conflictStrategy === opt.id
                      ? 'bg-[#8B5CF6]/20 border-[#8B5CF6] text-white'
                      : 'bg-[#09090F] border-white/10 text-[#A1A1AA] hover:border-white/25'
                  }`}
                >
                  <div className="text-xs font-semibold text-[#F4F4F5]">{opt.title}</div>
                  <div className="text-[11px] mt-1">{opt.desc}</div>
                </button>
              ))}
            </div>
          </div>

          <div className="space-y-1 text-xs text-[#A1A1AA]">
            {plan.warnings.map((w) => (
              <div key={w}>• {w}</div>
            ))}
          </div>

          {busy && (
            <div className="rounded-xl bg-[#09090F] border border-[#8B5CF6]/45 p-3.5 space-y-2">
              <div className="flex items-center justify-between text-xs font-semibold text-white">
                <span>{jobProgress?.message ?? tr('Iniciando migração em segundo plano...', 'Starting background migration...')}</span>
                <span className="text-[#A78BFA]">
                  {(jobProgress?.percent ?? 0).toFixed(1)}%
                </span>
              </div>
              <div className="h-2 rounded-full bg-white/10 overflow-hidden">
                <div
                  className="h-full bg-gradient-to-r from-[#8B5CF6] to-[#34D399] transition-all duration-150"
                  style={{ width: `${Math.max(4, jobProgress?.percent ?? 4)}%` }}
                />
              </div>
              <div className="text-[11px] text-[#A1A1AA]">
                {tr(
                  'A cópia roda em segundo plano sem travar o launcher nem fechar seu jogo.',
                  'Copying runs in the background without freezing the launcher or closing your game.',
                )}
              </div>
            </div>
          )}
        </div>
      )}

      {step === 3 && result && (
        <div className="space-y-4">
          <div className="rounded-2xl bg-[#34D399]/10 border border-[#34D399]/30 p-4 flex items-start gap-3">
            <CheckCircle2 className="w-6 h-6 text-[#34D399] shrink-0 mt-0.5" />
            <div>
              <div className="font-semibold text-[#F4F4F5] text-base">
                {tr(
                  'Estrutura persistente configurada e validada via `larp.exe config`',
                  'Persistent structure configured & validated via `larp.exe config`',
                )}
              </div>
              <div className="text-sm text-[#A1A1AA] mt-1">{result.message}</div>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-3 text-xs">
            <div className="p-3 rounded-xl bg-[#09090F] border border-white/10">
              <div className="text-[#A1A1AA]">{tr('Dados confirmados pelo LARP', 'LARP Confirmed Data')}</div>
              <div className="font-mono text-[#F4F4F5] mt-1">{result.confirmed_effective_data_dir}</div>
            </div>
            <div className="p-3 rounded-xl bg-[#09090F] border border-white/10">
              <div className="text-[#A1A1AA]">{tr('Caches confirmados pelo LARP', 'LARP Confirmed Cache')}</div>
              <div className="font-mono text-[#F4F4F5] mt-1">{result.confirmed_effective_cache_dir}</div>
            </div>
            <div className="p-3 rounded-xl bg-[#09090F] border border-white/10">
              <div className="text-[#A1A1AA]">{tr('Backup prévio', 'Pre-migration Backup')}</div>
              <div className="font-mono text-[#34D399] mt-1">{result.backup_created_id ?? tr('Não necessário', 'Not needed')}</div>
            </div>
            <div className="p-3 rounded-xl bg-[#09090F] border border-white/10">
              <div className="text-[#A1A1AA]">{tr('Integridade & Bloqueios', 'Integrity & Locks')}</div>
              <div className="text-[#F4F4F5] mt-1">
                {result.verified_critical_hashes} SHA-256 · {result.skipped_locked_files} {tr('ignorados em uso', 'skipped while in use')}
              </div>
            </div>
          </div>
        </div>
      )}
    </Modal>
  );
}
