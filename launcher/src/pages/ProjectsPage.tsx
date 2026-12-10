import { useEffect, useState } from 'react';
import {
  Box,
  CheckCircle2,
  Download,
  ExternalLink,
  FileJson,
  FolderOpen,
  Layers,
  Plus,
  RefreshCw,
  Shield,
  Sliders,
  Trash2,
} from 'lucide-react';
import { openUrl } from '@tauri-apps/plugin-opener';
import { Modal } from '../components/Modal';
import { StatusBadge } from '../components/ui/StatusBadge';
import { useI18n } from '../i18n';
import { api, formatError } from '../lib/tauri';
import type {
  AppSnapshot,
  ManagedProject,
  NavRoute,
  ProjectReleaseInfo,
} from '../types/api';

interface ProjectsPageProps {
  snapshot: AppSnapshot;
  onRefresh: () => Promise<void>;
  onNavigate: (route: NavRoute) => void;
  onToast: (kind: 'success' | 'error' | 'info', text: string) => void;
}

function compatBadge(
  compat: string,
  tr: (pt: string, en: string) => string,
): { tone: 'success' | 'info' | 'warning' | 'neutral'; label: string } {
  switch (compat) {
    case 'native_larp':
      return { tone: 'success', label: tr('Compatível nativamente', 'Native LARP') };
    case 'adapted':
      return { tone: 'info', label: tr('Compatível c/ adaptador', 'Adapted') };
    case 'independent':
      return { tone: 'warning', label: tr('Projeto independente', 'Independent') };
    default:
      return { tone: 'neutral', label: tr('Compatibilidade desconhecida', 'Unknown compatibility') };
  }
}

export function ProjectsPage({
  snapshot,
  onRefresh,
  onNavigate,
  onToast,
}: ProjectsPageProps) {
  const { tr } = useI18n();
  const [projects, setProjects] = useState<ManagedProject[]>([]);
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState(false);

  // Modal + Adicionar projeto
  const [addOpen, setAddOpen] = useState(false);
  const [sourceInput, setSourceInput] = useState('');
  const [customName, setCustomName] = useState('');
  const [discovered, setDiscovered] = useState<ManagedProject | null>(null);
  const [discovering, setDiscovering] = useState(false);

  // Modal Releases
  const [relProject, setRelProject] = useState<ManagedProject | null>(null);
  const [releases, setReleases] = useState<ProjectReleaseInfo[]>([]);
  const [relLoading, setRelLoading] = useState(false);

  // Modal Manifest
  const [manifestProject, setManifestProject] = useState<ManagedProject | null>(null);

  const [selectedTags, setSelectedTags] = useState<Record<string, string>>({});
  const [pending, setPending] = useState<{ project: ManagedProject; tag: string; benchmark: boolean } | null>(null);

  const activeProjectId = snapshot.config.active_project_id ||
    (snapshot.config.larp_edition === 'amd' ? 'iceboerg-larp-amd' : 'larpcity-larp');

  function activeTag(project: ManagedProject) {
    if (project.manifest.id !== activeProjectId) return undefined;
    return snapshot.config.active_project_version ||
      project.installed_versions.find(v => v.install_dir === snapshot.config.larp_dir)?.tag;
  }

  async function startSelected() {
    if (!pending || busy) return;
    const { project, tag, benchmark } = pending;
    try {
      setBusy(true);
      if (project.manifest.compatibility === 'independent') {
        await api.launchIndependentProject(project.manifest.id, tag);
      } else {
        const active = await api.activateProjectVersion(project.manifest.id, tag);
        await onRefresh();
        if (benchmark) {
          const opti = await api.optiScaler();
          const launch = await api.getLaunchPreview(true);
          const enabledOverride = launch.env_vars.some(([k, v]) =>
            /_(DLSS_FG|XESS_FG|FRAME_GENERATION)$/.test(k) && !['off', '0', 'false'].includes(v.toLowerCase()));
          if (active.effective_settings.frame_generation.value.toLowerCase() !== 'off'
              || (opti && opti.Enabled !== 'false' && opti.FGInput !== 'nofg' && opti.FGInput !== 'auto')
              || enabledOverride) {
            throw new Error(tr('Desative a geração de quadros no perfil e no OptiScaler antes do benchmark de FPS base.', 'Disable frame generation in the profile and OptiScaler before a base FPS benchmark.'));
          }
        }
        await api.launchGame();
        await onRefresh();
        onNavigate(benchmark ? 'diagnostics' : 'home');
      }
      setPending(null);
    } catch (e) {
      onToast('error', formatError(e));
      setPending(null);
    } finally {
      setBusy(false);
    }
  }

  const running = snapshot.running_status.running;

  async function loadProjects() {
    try {
      setLoading(true);
      const list = await api.listManagedProjects();
      setProjects(list);
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    loadProjects();
  }, []);

  async function handleDiscover() {
    if (!sourceInput.trim()) return;
    try {
      setDiscovering(true);
      const res = await api.discoverProjectFromSource(sourceInput.trim(), customName.trim() || undefined);
      setDiscovered(res);
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setDiscovering(false);
    }
  }

  async function handleSaveDiscovered() {
    if (!discovered) return;
    try {
      setBusy(true);
      const updated = await api.addOrUpdateManagedProject(discovered);
      setProjects(updated);
      setAddOpen(false);
      setSourceInput('');
      setCustomName('');
      setDiscovered(null);
      onToast('success', tr(`Projeto "${discovered.manifest.name}" adicionado ao Nexus.`, `Project "${discovered.manifest.name}" added.`));
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function openReleasesModal(p: ManagedProject, force = false) {
    setRelProject(p);
    setReleases([]);
    try {
      setRelLoading(true);
      const list = await api.fetchProjectReleases(p.manifest.id, force);
      setReleases(list);
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setRelLoading(false);
    }
  }

  async function handleInstallAsset(
    project: ManagedProject,
    tag: string,
    url: string,
    name: string,
    sha256: string | null,
  ) {
    try {
      setBusy(true);
      onToast('info', tr(`Baixando e verificando ${name}...`, `Downloading & verifying ${name}...`));
      const updatedProj = await api.installProjectRelease(
        project.manifest.id,
        tag,
        url,
        name,
        sha256,
      );
      setProjects((prev) =>
        prev.map((x) => (x.manifest.id === updatedProj.manifest.id ? updatedProj : x)),
      );
      setRelProject(updatedProj);
      onToast('success', tr(`Versão ${tag} instalada com segurança.`, `Version ${tag} installed safely.`));
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleActivateVersion(projectId: string, tag: string) {
    try {
      setBusy(true);
      await api.activateProjectVersion(projectId, tag);
      await loadProjects();
      await onRefresh();
      onToast(
        'success',
        tr(
          `Versão ${tag} ativada como runtime principal (cache isolado preservado).`,
          `Version ${tag} activated as runtime (isolated cache preserved).`,
        ),
      );
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function repairVodkaDependencies() {
    setBusy(true);
    try {
      await api.repairVodkaDependencies();
      onToast('success', tr('DLLs do VODKA verificadas.', 'VODKA runtime DLLs verified.'));
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleUninstallVersion(projectId: string, tag: string) {
    try {
      setBusy(true);
      const updated = await api.uninstallProjectVersion(projectId, tag);
      setProjects((prev) =>
        prev.map((x) => (x.manifest.id === updated.manifest.id ? updated : x)),
      );
      setRelProject(updated);
      onToast(
        'success',
        tr(`Versão ${tag} removida sem tocar nos saves.`, `Version ${tag} removed cleanly (saves intact).`),
      );
    } catch (e) {
      onToast('error', formatError(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="space-y-6 w-full">
      <div className="nexus-panel rounded-2xl p-5 flex flex-wrap items-center justify-between gap-4">
        <div className="space-y-1">
          <div className="flex flex-wrap items-center gap-2.5">
            <h2 className="text-xl font-bold text-[#F4F4F5] flex items-center gap-2">
              <Box className="w-5 h-5 text-[#A78BFA]" />
              {tr('Nexus Project Manager — Projetos & Engines', 'Nexus Project Manager — Projects & Engines')}
            </h2>
            <StatusBadge tone="purple">
              {projects.length} {tr('registrado(s)', 'registered')}
            </StatusBadge>
          </div>
          <p className="text-xs text-[#A1A1AA]">
            {tr(
              'Adicione repositórios GitHub, GitLab, Codeberg, releases ou pastas locais, valide compatibilidade real, gerencie múltiplas versões sem perder saves e use adaptadores declarativos JSON.',
              'Add GitHub, GitLab, Codeberg repos, releases or local folders, inspect real compatibility, manage multiple versions without touching saves, and share declarative JSON adapters.',
            )}
          </p>
        </div>

        <div className="flex flex-wrap gap-2">
          <button
            type="button"
            disabled={loading}
            onClick={loadProjects}
            className="px-3 py-2 rounded-xl text-xs font-medium bg-[#191927] border border-white/10 hover:border-white/25 text-white flex items-center gap-1.5"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${loading ? 'animate-spin' : ''}`} />
            {tr('Atualizar', 'Refresh')}
          </button>
          <button
            type="button"
            disabled={busy}
            onClick={async () => {
              const p = await api.pickFile(
                tr('Importar Adapter Manifest (.json)', 'Import Adapter Manifest (.json)'),
                [{ name: 'JSON', extensions: ['json'] }],
              );
              if (!p) return;
              try {
                const imported = await api.importAdapterManifest(p);
                await loadProjects();
                onToast('success', tr(`Manifest "${imported.manifest.name}" importado.`, `Manifest "${imported.manifest.name}" imported.`));
              } catch (e) {
                onToast('error', formatError(e));
              }
            }}
            className="px-3.5 py-2 rounded-xl text-xs font-semibold bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1.5"
          >
            <FileJson className="w-3.5 h-3.5 text-[#38BDF8]" />
            {tr('Importar Manifest', 'Import Manifest')}
          </button>
          <button
            type="button"
            onClick={() => {
              setDiscovered(null);
              setAddOpen(true);
            }}
            className="nexus-play-glow px-4 py-2 rounded-xl text-xs font-bold text-white flex items-center gap-1.5"
          >
            <Plus className="w-4 h-4" />
            {tr('+ Adicionar projeto', '+ Add Project')}
          </button>
        </div>
      </div>

      {/* Aviso de segurança */}
      <div className="rounded-2xl bg-[#0D101B] border border-emerald-400/30 p-3.5 flex items-center gap-2.5 text-xs text-emerald-100">
        <Shield className="w-4 h-4 text-[#34D399] shrink-0" />
        <span>
          {tr(
            'Segurança e isolamento ativos: scripts externos nunca são executados automaticamente, extrações ZIP validam Zip-Slip, cada versão usa pasta própria e saves originais permanecem intactos.',
            'Security & isolation active: external scripts never auto-run, ZIP extraction blocks Zip-Slip, each version uses an isolated directory, and saves remain untouched.',
          )}
        </span>
      </div>

      {/* Cards de Projetos */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        {[...projects].sort((a, b) => Number(b.manifest.id === 'nexus-hybrid-test1-vodka') - Number(a.manifest.id === 'nexus-hybrid-test1-vodka')).map((p) => {
          const cb = compatBadge(p.manifest.compatibility, tr);
          const isActiveProject = p.manifest.id === activeProjectId;
          const currentTag = activeTag(p);

          const selected = p.installed_versions.find(v => v.tag === selectedTags[p.manifest.id])
            ?? p.installed_versions.find(v => v.tag === currentTag)
            ?? p.installed_versions.find(v => v.tag === p.active_version) ?? p.installed_versions[0];
          const compatible = ['adapted', 'native_larp'].includes(p.manifest.compatibility);
          return (
            <div
              key={p.manifest.id}
              className={`nexus-panel rounded-2xl p-5 flex flex-col justify-between gap-4 border ${
                isActiveProject ? 'border-[#8B5CF6]/60' : 'border-white/10'
              }`}
            >
              <div className="space-y-3">
                <div className="flex items-start justify-between gap-3">
                  <div className="flex items-center gap-3 min-w-0">
                    {p.manifest.icon_url ? (
                      <img
                        src={p.manifest.icon_url}
                        alt={p.manifest.name}
                        className="w-11 h-11 rounded-xl border border-white/15 object-cover shrink-0 bg-[#09090F]"
                      />
                    ) : (
                      <div className="w-11 h-11 rounded-xl bg-[#8B5CF6]/20 border border-[#8B5CF6]/40 flex items-center justify-center shrink-0">
                        <Layers className="w-5 h-5 text-[#A78BFA]" />
                      </div>
                    )}
                    <div className="min-w-0">
                      <div className="font-bold text-white text-sm truncate">{p.manifest.name}</div>
                      <div className="text-[11px] text-[#A1A1AA] truncate">
                        {p.manifest.author || 'Comunidade'} · {p.manifest.source_kind.toUpperCase()}
                      </div>
                    </div>
                  </div>
                  <div className="flex flex-wrap gap-1.5 shrink-0">
                    {isActiveProject && (
                      <StatusBadge tone="purple">{tr('Em uso', 'Active')}</StatusBadge>
                    )}
                    <StatusBadge tone={cb.tone}>{cb.label}</StatusBadge>
                  </div>
                </div>

                <p className="text-xs text-[#D4D4D8] leading-relaxed line-clamp-2">
                  {p.manifest.description || tr('Sem descrição informada.', 'No description provided.')}
                </p>

                <div className="grid grid-cols-2 gap-2 text-xs">
                  <div className="bg-[#09090F] border border-white/10 rounded-xl p-2.5">
                    <div className="text-[11px] text-[#A1A1AA]">{tr('Versão instalada', 'Installed')}</div>
                    <div className="font-semibold text-white truncate">
                      {selected ? <select aria-label={tr('Versão do projeto', 'Project version')} className="bg-[#11111B] max-w-full"
                        value={selected.tag} onChange={e => setSelectedTags({ ...selectedTags, [p.manifest.id]: e.target.value })}>
                        {p.installed_versions.map(v => <option key={v.install_dir} value={v.tag}>{v.tag}</option>)}
                      </select> : tr('Não instalada', 'Not installed')}
                    </div>
                  </div>
                  <div className="bg-[#09090F] border border-white/10 rounded-xl p-2.5">
                    <div className="text-[11px] text-[#A1A1AA]">{tr('Última remota', 'Latest remote')}</div>
                    <div className="font-semibold text-emerald-300 truncate">
                      {p.latest_remote_tag || tr('Consultar Releases', 'Check Releases')}
                    </div>
                  </div>
                </div>
              </div>

              <div className="flex flex-wrap items-center gap-2 pt-2 border-t border-white/10 text-xs">
                {selected && (compatible || p.manifest.id === 'nexus-vodka') && (
                  <button
                    type="button"
                    disabled={busy || running || selected.tag === currentTag}
                    onClick={() => handleActivateVersion(p.manifest.id, selected.tag)}
                    className="nexus-play-glow px-3 py-1.5 rounded-lg font-semibold text-white flex items-center gap-1 disabled:opacity-40"
                  >
                    <CheckCircle2 className="w-3.5 h-3.5" /> {selected.tag === currentTag ? tr('Usando esta versão', 'Using this version') : tr('Usar versão', 'Use version')}
                  </button>
                )}
                {p.manifest.id === 'nexus-vodka' && selected?.tag === 'v0.4.14' && (
                  <button type="button" disabled={running || busy} onClick={repairVodkaDependencies}
                    className="px-3 py-1.5 rounded-lg border border-white/15 disabled:opacity-40">
                    {tr('Verificar / instalar DLLs', 'Verify / install DLLs')}
                  </button>
                )}
                {p.manifest.source_kind !== 'local_dir' && (
                  <button
                    type="button"
                    onClick={() => openReleasesModal(p, false)}
                    className="px-3 py-1.5 rounded-lg font-semibold bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1"
                  >
                    <Download className="w-3.5 h-3.5 text-[#A78BFA]" /> {tr('Releases', 'Releases')}
                  </button>
                )}
                <button
                  type="button"
                  onClick={() => setManifestProject(p)}
                  className="px-3 py-1.5 rounded-lg bg-[#191927] border border-white/10 hover:border-white/25 text-[#D4D4D8] flex items-center gap-1"
                >
                  <Sliders className="w-3.5 h-3.5" /> {tr('Manifest', 'Manifest')}
                </button>
                <button
                  type="button"
                  disabled={!selected || busy || running || (!compatible && p.manifest.compatibility !== 'independent')}
                  onClick={() => selected && setPending({ project: p, tag: selected.tag, benchmark: false })}
                  className="px-3 py-1.5 rounded-lg bg-[#191927] border border-white/10 hover:border-white/25 text-[#D4D4D8]"
                >
                  {tr('Jogar', 'Play')}
                </button>
                {compatible && selected && (
                  <button type="button" className="px-3 py-1.5 rounded-lg border border-white/15"
                    disabled={busy || running} onClick={() => setPending({ project: p, tag: selected.tag, benchmark: true })}>
                    {tr('Benchmark de FPS base', 'Base FPS benchmark')}
                  </button>
                )}
                {p.manifest.source_url.startsWith('http') && (
                  <button
                    type="button"
                    onClick={() => openUrl(p.manifest.source_url).catch(() => {})}
                    className="px-2.5 py-1.5 rounded-lg bg-[#191927] border border-white/10 hover:border-white/25 text-[#A1A1AA] hover:text-white flex items-center gap-1"
                    title={tr('Abrir repositório', 'Open repository')}
                  >
                    <ExternalLink className="w-3.5 h-3.5" />
                  </button>
                )}
                {!p.is_builtin && (
                  <button
                    type="button"
                    disabled={busy}
                    onClick={async () => {
                      try {
                        const updated = await api.removeManagedProject(p.manifest.id);
                        setProjects(updated);
                        onToast('info', tr('Projeto removido da lista (saves preservados).', 'Project removed from registry.'));
                      } catch (e) {
                        onToast('error', formatError(e));
                      }
                    }}
                    className="ml-auto px-2.5 py-1.5 rounded-lg bg-rose-500/15 border border-rose-400/35 text-rose-200 hover:bg-rose-500/25"
                    title={tr('Remover cadastro', 'Remove entry')}
                  >
                    <Trash2 className="w-3.5 h-3.5" />
                  </button>
                )}
              </div>
            </div>
          );
        })}
      </div>

      {/* Modal: + Adicionar Projeto */}
      <Modal open={pending !== null} onClose={() => !busy && setPending(null)}
        title={pending?.benchmark ? tr('Iniciar sessão de benchmark', 'Start benchmark session') : tr('Iniciar projeto', 'Start project')}
        footer={<button disabled={busy} className="px-4 py-2 rounded-lg bg-[#6747b9]" onClick={startSelected}>{tr('Iniciar', 'Start')}</button>}>
        {pending && <>
          <p>{pending.project.manifest.name} · {pending.tag}</p>
          <code className="break-all">{pending.project.installed_versions.find(v => v.tag === pending.tag)?.executable_path}</code>
          {pending.benchmark && <p className="mt-3">{tr('Percorra o mesmo trecho do save com FG desligado. Ao encerrar o jogo, compare esta sessão em Diagnóstico.', 'Use the same save and route with FG off. After closing the game, compare the session in Diagnostics.')}</p>}
        </>}
      </Modal>
      <Modal
        open={addOpen}
        onClose={() => !busy && !discovering && setAddOpen(false)}
        title={tr('+ Adicionar projeto ao Nexus', '+ Add Project to Nexus')}
        footer={
          <>
            <button
              type="button"
              onClick={() => setAddOpen(false)}
              className="px-4 py-2 rounded-xl text-xs text-[#A1A1AA] hover:text-white"
            >
              {tr('Cancelar', 'Cancel')}
            </button>
            {discovered && (
              <button
                type="button"
                disabled={busy}
                onClick={handleSaveDiscovered}
                className="nexus-play-glow px-5 py-2 rounded-xl text-xs font-bold text-white disabled:opacity-40"
              >
                {tr('Salvar Projeto & Adaptador', 'Save Project & Adapter')}
              </button>
            )}
          </>
        }
      >
        <div className="space-y-4 text-xs">
          <div className="space-y-1.5">
            <label className="font-semibold text-[#F4F4F5] block">
              {tr('URL (GitHub / GitLab / Codeberg / Release) ou diretório local', 'URL (GitHub / GitLab / Codeberg / Release) or local folder')}
            </label>
            <div className="flex gap-2">
              <input
                type="text"
                value={sourceInput}
                onChange={(e) => setSourceInput(e.target.value)}
                placeholder="https://github.com/usuario/fork-larp"
                className="flex-1 bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-white outline-none focus:border-[#8B5CF6]"
              />
              <button
                type="button"
                onClick={async () => {
                  const dir = await api.pickDirectory(tr('Selecionar pasta de engine local', 'Pick local engine directory'));
                  if (dir) setSourceInput(dir);
                }}
                className="px-3 py-2 rounded-xl bg-[#191927] border border-white/15 hover:border-[#8B5CF6] text-white flex items-center gap-1"
              >
                <FolderOpen className="w-3.5 h-3.5" /> {tr('Pasta', 'Browse')}
              </button>
            </div>
          </div>

          <div className="space-y-1.5">
            <label className="font-semibold text-[#F4F4F5] block">
              {tr('Nome personalizado (opcional)', 'Custom name (optional)')}
            </label>
            <input
              type="text"
              value={customName}
              onChange={(e) => setCustomName(e.target.value)}
              placeholder={tr('Ex.: Meu Fork Experimental 8GB', 'e.g. Custom 8GB Experimental Fork')}
              className="w-full bg-[#09090F] border border-white/15 rounded-xl px-3 py-2 text-white outline-none focus:border-[#8B5CF6]"
            />
          </div>

          <button
            type="button"
            disabled={discovering || !sourceInput.trim()}
            onClick={handleDiscover}
            className="w-full py-2.5 rounded-xl font-bold bg-[#8B5CF6]/25 border border-[#8B5CF6]/55 text-white hover:bg-[#8B5CF6]/40 disabled:opacity-40"
          >
            {discovering ? tr('Analisando estrutura e API...', 'Inspecting structure & API...') : tr('Analisar & Identificar Compatibilidade', 'Inspect & Discover Compatibility')}
          </button>

          {discovered && (
            <div className="rounded-xl bg-[#09090F] border border-white/15 p-3.5 space-y-2">
              <div className="flex items-center justify-between gap-2">
                <strong className="text-white text-sm">{discovered.manifest.name}</strong>
                <StatusBadge tone={compatBadge(discovered.manifest.compatibility, tr).tone}>
                  {compatBadge(discovered.manifest.compatibility, tr).label}
                </StatusBadge>
              </div>
              <div className="text-[#A1A1AA]">{discovered.manifest.description}</div>
              {discovered.latest_remote_tag && (
                <div className="text-emerald-300">
                  {tr('Última release encontrada:', 'Latest release found:')} {discovered.latest_remote_tag}
                </div>
              )}
              <ul className="space-y-0.5 text-[11px] text-[#D4D4D8]">
                {discovered.manifest.compatibility_reasons.map((r) => (
                  <li key={r}>• {r}</li>
                ))}
              </ul>
            </div>
          )}
        </div>
      </Modal>

      {/* Modal: Releases & Versões Instaladas */}
      <Modal
        open={Boolean(relProject)}
        onClose={() => !busy && setRelProject(null)}
        title={relProject ? `${tr('Releases & Versões —', 'Releases & Versions —')} ${relProject.manifest.name}` : ''}
      >
        {relProject && (
          <div className="space-y-4 text-xs max-h-[65vh] overflow-y-auto pr-1">
            {relProject.installed_versions.length > 0 && (
              <div className="space-y-2">
                <div className="font-bold text-[#F4F4F5]">{tr('Versões Instaladas no Disco', 'Installed Versions')}</div>
                {relProject.installed_versions.map((v) => (
                  <div
                    key={v.tag}
                    className="rounded-xl bg-[#09090F] border border-white/10 p-3 flex flex-wrap items-center justify-between gap-2"
                  >
                    <div className="min-w-0">
                      <div className="font-bold text-white">{v.tag}</div>
                      <div className="text-[11px] text-[#A1A1AA] truncate">{v.install_dir}</div>
                    </div>
                    <div className="flex gap-2">
                      <button
                        type="button"
                        disabled={busy || running || activeTag(relProject) === v.tag}
                        onClick={() => handleActivateVersion(relProject.manifest.id, v.tag)}
                        className="px-3 py-1 rounded-lg bg-[#8B5CF6]/25 border border-[#8B5CF6]/45 text-white font-semibold"
                      >
                        {activeTag(relProject) === v.tag ? tr('Usando esta versão', 'Using this version') : tr('Ativar / Rollback', 'Activate')}
                      </button>
                      <button
                        type="button"
                        disabled={busy || running || (activeTag(relProject) === v.tag)}
                        title={activeTag(relProject) === v.tag
                          ? tr('Selecione outra engine ou versão antes de desinstalar.', 'Select another engine or version before uninstalling.') : undefined}
                        onClick={() => handleUninstallVersion(relProject.manifest.id, v.tag)}
                        className="px-2.5 py-1 rounded-lg bg-rose-500/15 border border-rose-400/35 text-rose-200"
                      >
                        {tr('Desinstalar', 'Uninstall')}
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            )}

            <div className="flex items-center justify-between">
              <span className="font-bold text-[#F4F4F5]">{tr('Releases Remotas (API Oficial c/ Cache)', 'Remote Releases (Cached API)')}</span>
              <button
                type="button"
                disabled={relLoading}
                onClick={() => openReleasesModal(relProject, true)}
                className="text-[#A78BFA] hover:underline flex items-center gap-1"
              >
                <RefreshCw className={`w-3 h-3 ${relLoading ? 'animate-spin' : ''}`} />
                {tr('Atualizar lista', 'Force refresh')}
              </button>
            </div>

            {relLoading ? (
              <div className="text-[#A1A1AA] py-4 text-center">{tr('Consultando releases...', 'Fetching releases...')}</div>
            ) : releases.length === 0 ? (
              <div className="text-[#A1A1AA] py-4 text-center">{tr('Nenhuma release encontrada.', 'No releases found.')}</div>
            ) : (
              releases.map((r) => (
                <div key={r.tag_name} className="rounded-xl bg-[#09090F] border border-white/10 p-3 space-y-2">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="font-bold text-white">{r.name || r.tag_name}</div>
                    <StatusBadge tone={r.prerelease ? 'warning' : 'info'}>
                      {r.tag_name}{r.prerelease ? ' · pre' : ''}
                    </StatusBadge>
                  </div>
                  {r.body && (
                    <p className="text-[11px] text-[#A1A1AA] line-clamp-3 whitespace-pre-wrap">{r.body}</p>
                  )}
                  <div className="space-y-1.5">
                    {r.assets.filter((a) => a.compatible_with_host).slice(0, 6).map((a) => (
                      <div key={a.name} className="flex items-center justify-between gap-2 bg-[#11111B] rounded-lg px-2.5 py-1.5 border border-white/5">
                        <span className="truncate text-[#D4D4D8] font-mono text-[11px]">
                          {a.name} {a.size > 0 ? `(${(a.size / 1048576).toFixed(1)} MB)` : ''}
                        </span>
                        <button
                          type="button"
                          disabled={busy}
                          onClick={() => handleInstallAsset(relProject, r.tag_name, a.download_url, a.name, a.expected_sha256)}
                          className="px-2.5 py-1 rounded-md bg-emerald-500/20 border border-emerald-400/40 text-emerald-200 font-semibold shrink-0 hover:bg-emerald-500/30"
                        >
                          {tr('Baixar & Instalar', 'Install')}
                        </button>
                      </div>
                    ))}
                  </div>
                </div>
              ))
            )}
          </div>
        )}
      </Modal>

      {/* Modal: Manifest Declarativo & Matriz de Capacidades */}
      <Modal
        open={Boolean(manifestProject)}
        onClose={() => setManifestProject(null)}
        title={manifestProject ? `Nexus Universal Adapter — ${manifestProject.manifest.name}` : ''}
        footer={
          manifestProject && (
            <button
              type="button"
              onClick={async () => {
                const dest = await api.saveFile(
                  tr('Exportar Adapter Manifest JSON', 'Export Adapter Manifest JSON'),
                  `${manifestProject.manifest.id}.adapter.json`,
                  [{ name: 'JSON', extensions: ['json'] }],
                );
                if (!dest) return;
                try {
                  await api.exportAdapterManifest(manifestProject.manifest.id, dest);
                  onToast('success', tr('Manifest exportado com sucesso.', 'Manifest exported.'));
                } catch (e) {
                  onToast('error', formatError(e));
                }
              }}
              className="nexus-play-glow px-4 py-2 rounded-xl text-xs font-semibold text-white flex items-center gap-1.5"
            >
              <FileJson className="w-3.5 h-3.5" /> {tr('Exportar JSON', 'Export JSON')}
            </button>
          )
        }
      >
        {manifestProject && (
          <div className="space-y-3 text-xs">
            <div className="grid grid-cols-2 gap-2">
              {[
                [tr('Executável', 'Executable'), manifestProject.manifest.executable_rel_path || '—'],
                [tr('Prefixo Env', 'Env Prefix'), manifestProject.manifest.env_prefix || tr('Nenhum', 'None')],
                [tr('Contrato Pipelines', 'Pipeline Contract'), manifestProject.manifest.pipeline_contract || 'none'],
                [
                  tr('Compartilha pasta do jogo', 'Shares Game Directory'),
                  manifestProject.manifest.shares_larp_game_dir ? tr('Sim', 'Yes') : tr('Não (Isolado)', 'No (Isolated)'),
                ],
              ].map(([k, v]) => (
                <div key={k} className="bg-[#09090F] border border-white/10 rounded-xl p-2.5">
                  <div className="text-[11px] text-[#A1A1AA]">{k}</div>
                  <div className="font-mono text-white truncate">{v}</div>
                </div>
              ))}
            </div>
            <div className="bg-[#09090F] border border-white/10 rounded-xl p-3 space-y-2">
              <div className="font-bold text-[#A78BFA]">{tr('Capacidades Reais Confirmadas', 'Confirmed Real Capabilities')}</div>
              <div className="flex flex-wrap gap-1.5">
                {Object.entries(manifestProject.manifest.capabilities).map(([cap, ok]) => (
                  <StatusBadge key={cap} tone={ok ? 'success' : 'neutral'}>
                    {cap}: {ok ? 'ON' : 'N/A'}
                  </StatusBadge>
                ))}
              </div>
            </div>
          </div>
        )}
      </Modal>
    </div>
  );
}
