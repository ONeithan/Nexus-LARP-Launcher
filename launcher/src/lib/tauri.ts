import { invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';
import type {
  AdaptiveStreamingPlan,
  AllIniSettings,
  AppSnapshot,
  BackgroundVramReport,
  CacheOverview,
  ControllerLiveState,
  ControllersStatusReport,
  DiagnosticsReport,
  DiscordRpcStatus,
  DryRunResult,
  EffectiveSettings,
  ImportDoomsdayResult,
  LaunchPreview,
  LaunchProfile,
  LarpEditionChannel,
  LauncherConfig,
  LauncherReleaseCheck,
  LauncherUpdateApplyResult,
  ManagedProject,
  MigrationExecuteRequest,
  MigrationPlan,
  MigrationResult,
  MonitorDisplayInfo,
  NvidiaShaderHeapStatus,
  OperationHistoryEntry,
  PreparedUpdate,
  ProjectReleaseInfo,
  ReleaseAssetInfo,
  ReleaseInfo,
  RollbackSnapshot,
  RunningGameStatus,
  SaveBackupMetadata,
  SaveScanResult,
  SettingOptionMeta,
  ShaderDualitySyncReport,
  UninstallLarpResult,
} from '../types/api';

export function formatError(err: unknown): string {
  if (typeof err === 'string') return err;
  if (err && typeof err === 'object' && 'message' in err) {
    return String((err as { message: unknown }).message);
  }
  return 'Erro inesperado na operação.';
}

export function formatBytes(bytes: number): string {
  if (!bytes || bytes <= 0) return '0 B';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.min(units.length - 1, Math.floor(Math.log(bytes) / Math.log(1024)));
  const val = bytes / 1024 ** i;
  return `${val.toFixed(i === 0 ? 0 : i === 1 ? 1 : 2)} ${units[i]}`;
}

export function formatUnixDate(sec: number | null | undefined): string {
  if (!sec) return '—';
  return new Date(sec * 1000).toLocaleString('pt-BR');
}

export const api = {
  installOptiScaler: () => invoke<void>('install_optiscaler'),
  optiScaler: (change: [string, string] | null = null) => invoke<Record<string, string> | null>('optiscaler_settings', { change }),
  getAppState: () => invoke<AppSnapshot>('get_app_state'),
  saveLauncherConfig: (newConfig: LauncherConfig) =>
    invoke<AppSnapshot>('save_launcher_config', { newConfig }),
  setupNexusWorkspace: (gameDir: string, workspaceRoot: string) =>
    invoke<AppSnapshot>('setup_nexus_workspace_cmd', { gameDir, workspaceRoot }),
  getEffectiveSettings: () => invoke<EffectiveSettings>('get_effective_settings_cmd'),
  getLaunchPreview: (execute?: boolean) =>
    invoke<LaunchPreview>('get_launch_preview_cmd', { execute: execute ?? true }),

  inspectStorageMigration: (
    targetDataDir: string,
    targetCacheDir: string,
    targetBackupsDir: string,
  ) =>
    invoke<MigrationPlan>('inspect_storage_migration_cmd', {
      targetDataDir,
      targetCacheDir,
      targetBackupsDir,
    }),
  executeStorageMigration: (req: MigrationExecuteRequest) =>
    invoke<MigrationResult>('execute_storage_migration_cmd', { req }),
  rollbackStorageMigration: () => invoke<AppSnapshot>('rollback_storage_migration_cmd'),

  getControllersStatus: () => invoke<ControllersStatusReport>('get_controllers_status_cmd'),
  pollControllerLive: (slot: number) => invoke<ControllerLiveState>('poll_controller_live_cmd', { slot }),
  testControllerVibration: (
    slot: number,
    leftMotor: number,
    rightMotor: number,
    durationMs: number,
  ) => invoke<void>('test_controller_vibration_cmd', { slot, leftMotor, rightMotor, durationMs }),

  getGraphicsSchema: () => invoke<SettingOptionMeta[]>('get_graphics_schema_cmd'),
  readAllIniSettings: () => invoke<AllIniSettings>('read_all_ini_settings'),
  saveGraphicsSettings: (req: {
    settings_picture: Record<string, string>;
    settings_untested: Record<string, string>;
    settings_layer: Record<string, string>;
    options_ini: Record<string, string>;
    menu_style_ini: Record<string, string>;
  }) => invoke<void>('save_graphics_settings', { req }),
  resetAllGraphicsDefaults: () => invoke<void>('reset_all_graphics_defaults'),
  saveControlsSettings: (
    controlsUpdates: Record<string, string>,
    menuStyleUpdates: Record<string, string>,
  ) => invoke<void>('save_controls_settings', { controlsUpdates, menuStyleUpdates }),

  listProfiles: () => invoke<LaunchProfile[]>('list_profiles_cmd'),
  saveProfile: (profile: LaunchProfile) => invoke<LaunchProfile[]>('save_profile_cmd', { profile }),
  deleteProfile: (profileId: string) => invoke<LaunchProfile[]>('delete_profile_cmd', { profileId }),
  resetBuiltinProfile: (profileId: string) =>
    invoke<LaunchProfile[]>('reset_builtin_profile_cmd', { profileId }),
  activateProfile: (profileId: string) =>
    invoke<AppSnapshot>('activate_profile_cmd', { profileId }),
  exportProfile: (profile: LaunchProfile, destPath: string) =>
    invoke<void>('export_profile_cmd', { profile, destPath }),
  importProfile: (srcPath: string) => invoke<LaunchProfile[]>('import_profile_cmd', { srcPath }),

  scanSaves: () => invoke<SaveScanResult>('scan_saves_cmd'),
  listSaveBackups: () => invoke<SaveBackupMetadata[]>('list_save_backups_cmd'),
  createSaveBackup: (reason?: string) =>
    invoke<SaveBackupMetadata>('create_save_backup_cmd', { reason: reason ?? null }),
  restoreSaveBackup: (backupId: string) =>
    invoke<SaveBackupMetadata>('restore_save_backup_cmd', { backupId }),
  prioritizeManualSlot: (manualFolderName: string) =>
    invoke<void>('prioritize_manual_slot_cmd', { manualFolderName }),
  importExternalSave: (sourcePath: string) =>
    invoke<string>('import_external_save_cmd', { sourcePath }),
  exportSavesZip: (destZip: string) => invoke<number>('export_saves_zip_cmd', { destZip }),
  checkSavesFingerprint: () => invoke<string>('check_saves_fingerprint_cmd'),
  configurePersistentDataDir: (newDataDir: string | null, migrateExisting: boolean) =>
    invoke<AppSnapshot>('configure_persistent_data_dir_cmd', { newDataDir, migrateExisting }),

  scanCaches: () => invoke<CacheOverview>('scan_caches_cmd'),
  clearCacheCategory: (categoryId: string) =>
    invoke<number>('clear_cache_category_cmd', { categoryId }),
  queryNvHeap: () => invoke<NvidiaShaderHeapStatus | null>('query_nv_heap_cmd'),
  setNvShaderHeap: (mb: number | null) =>
    invoke<NvidiaShaderHeapStatus>('set_nv_shader_heap_cmd', { mb }),

  fetchReleases: (edition?: LarpEditionChannel, forceRefresh?: boolean) =>
    invoke<ReleaseInfo[]>('fetch_releases_cmd', {
      edition: edition ?? null,
      forceRefresh: forceRefresh ?? null,
    }),
  switchLarpEdition: (edition: LarpEditionChannel) =>
    invoke<AppSnapshot>('switch_larp_edition_cmd', { edition }),
  downloadPrepareUpdate: (tagName: string, asset: ReleaseAssetInfo) =>
    invoke<PreparedUpdate>('download_prepare_update_cmd', { tagName, asset }),
  applyPreparedUpdate: (extractedDir: string, tagName?: string) =>
    invoke<RollbackSnapshot>('apply_prepared_update_cmd', {
      extractedDir,
      tagName: tagName ?? null,
    }),
  uninstallLarp: (mode: 'binaries_only' | 'binaries_and_cache' | 'full_reset') =>
    invoke<UninstallLarpResult>('uninstall_larp_cmd', { mode }),
  listRollbacks: () => invoke<RollbackSnapshot[]>('list_rollbacks_cmd'),
  restoreRollback: (snapshotId: string) =>
    invoke<void>('restore_rollback_cmd', { snapshotId }),
  inspectBackgroundVram: () =>
    invoke<BackgroundVramReport>('inspect_background_vram_cmd'),
  closeBackgroundVramApps: (processNames: string[]) =>
    invoke<number>('close_background_vram_apps_cmd', { processNames }),

  analyzeLogs: () => invoke<DiagnosticsReport>('analyze_logs_cmd'),
  exportTechnicalReport: (destPath: string, format: 'md' | 'json') =>
    invoke<void>('export_technical_report_cmd', { destPath, format }),
  runOfficialZipLogs: () => invoke<string>('run_official_zip_logs_cmd'),
  readLauncherLog: () => invoke<string[]>('read_launcher_log_cmd'),
  readRawLogTail: (kind: 'play' | 'play_err' | 'crashes' | 'launcher', maxLines?: number) =>
    invoke<string[]>('read_raw_log_tail_cmd', { kind, maxLines: maxLines ?? 200 }),
  listOperationHistory: () => invoke<OperationHistoryEntry[]>('list_operation_history_cmd'),
  resetLauncherUiPreferences: () => invoke<AppSnapshot>('reset_launcher_ui_preferences_cmd'),

  setShaderTurboMod: (
    enabled: boolean,
    preloadThreads?: string,
    keptMipsMb?: number,
    preloadAllPso?: boolean,
    isolateCacheByVersion?: boolean,
  ) =>
    invoke<AppSnapshot>('set_shader_turbo_mod_cmd', {
      enabled,
      preloadThreads: preloadThreads ?? null,
      keptMipsMb: keptMipsMb ?? null,
      preloadAllPso: preloadAllPso ?? null,
      isolateCacheByVersion: isolateCacheByVersion ?? null,
    }),
  setFpsBoostMod: (enabled: boolean, fg2x?: boolean, lock30?: boolean) =>
    invoke<AppSnapshot>('set_fps_boost_mod_cmd', {
      enabled,
      fg2x: fg2x ?? null,
      lock30: lock30 ?? null,
    }),
  setQualityFpsBoostMod: (
    enabled: boolean,
    tier?: string,
    fgMode?: string,
    mfgUnlocker?: boolean,
  ) =>
    invoke<AppSnapshot>('set_quality_fps_boost_mod_cmd', {
      enabled,
      tier: tier ?? null,
      fgMode: fgMode ?? null,
      mfgUnlocker: mfgUnlocker ?? null,
    }),
  exportShaderCachePack: (destZip: string) =>
    invoke<number>('export_shader_cache_pack_cmd', { destZip }),
  importShaderCachePack: (srcZip: string) =>
    invoke<number>('import_shader_cache_pack_cmd', { srcZip }),
  syncShaderCacheDuality: (extraSourceDir?: string) =>
    invoke<ShaderDualitySyncReport>('sync_shader_cache_duality_cmd', {
      extraSourceDir: extraSourceDir ?? null,
    }),

  getDiscordRpcStatus: () => invoke<DiscordRpcStatus>('get_discord_rpc_status_cmd'),
  setDiscordRpcEnabled: (enabled: boolean) =>
    invoke<AppSnapshot>('set_discord_rpc_enabled_cmd', { enabled }),
  saveDiscordRpcConfig: (enabled: boolean, appId: string) =>
    invoke<[AppSnapshot, DiscordRpcStatus]>('save_discord_rpc_config_cmd', { enabled, appId }),

  checkLauncherUpdate: (forceRefresh?: boolean) =>
    invoke<LauncherReleaseCheck>('check_launcher_update_cmd', {
      forceRefresh: forceRefresh ?? null,
    }),
  applyLauncherUpdate: () => invoke<LauncherUpdateApplyResult>('apply_launcher_update_cmd'),

  switchRuntimeEngine: (engine: 'larp' | 'doomsday', edition?: 'nvidia' | 'amd') =>
    invoke<AppSnapshot>('switch_runtime_engine_cmd', {
      engine,
      edition: edition ?? null,
    }),
  setNexusBooster: (enabled: boolean, audioFix?: boolean, doomsdaySafeQueues?: boolean) =>
    invoke<AppSnapshot>('set_nexus_booster_cmd', {
      enabled,
      audioFix: audioFix ?? null,
      doomsdaySafeQueues: doomsdaySafeQueues ?? null,
    }),
  importDoomsdayPackage: (sourcePath: string, edition: 'nvidia' | 'amd') =>
    invoke<[AppSnapshot, ImportDoomsdayResult]>('import_doomsday_package_cmd', {
      sourcePath,
      edition,
    }),
  compileDoomsdayPipelines: (full = false) =>
    invoke<string>('compile_doomsday_pipelines_cmd', { full }),
  markWhatsNewSeen: (version: string) =>
    invoke<AppSnapshot>('mark_whats_new_seen_cmd', { version }),
  getAdaptiveStreamingPlan: () =>
    invoke<AdaptiveStreamingPlan>('get_adaptive_streaming_plan_cmd'),
  applyRecommendedStreamingFix: (clampResolution?: boolean, logSignature?: string | null) =>
    invoke<AppSnapshot>('apply_recommended_streaming_fix_cmd', {
      clampResolution: clampResolution ?? false,
      logSignature: logSignature ?? null,
    }),
  dismissPagerBanner: (logSignature: string) =>
    invoke<AppSnapshot>('dismiss_pager_banner_cmd', { logSignature }),
  listMonitors: () => invoke<MonitorDisplayInfo[]>('list_monitors_cmd'),
  applyWindowMonitor: (monitorId: string, fullscreen: boolean, maximize: boolean) =>
    invoke<{ fell_back_to_primary: boolean; target_monitor_label: string }>('apply_window_monitor_cmd', {
      monitorId,
      fullscreen,
      maximize,
    }),
  listManagedProjects: () => invoke<ManagedProject[]>('list_managed_projects_cmd'),
  discoverProjectFromSource: (sourceInput: string, customName?: string) =>
    invoke<ManagedProject>('discover_project_from_source_cmd', {
      sourceInput,
      customName: customName ?? null,
    }),
  addOrUpdateManagedProject: (project: ManagedProject) =>
    invoke<ManagedProject[]>('add_or_update_managed_project_cmd', { project }),
  removeManagedProject: (projectId: string) =>
    invoke<ManagedProject[]>('remove_managed_project_cmd', { projectId }),
  fetchProjectReleases: (projectId: string, forceRefresh?: boolean) =>
    invoke<ProjectReleaseInfo[]>('fetch_project_releases_cmd', {
      projectId,
      forceRefresh: forceRefresh ?? null,
    }),
  installProjectRelease: (
    projectId: string,
    tag: string,
    assetUrl: string,
    assetName: string,
    expectedSha256?: string | null,
  ) =>
    invoke<ManagedProject>('install_project_release_cmd', {
      projectId,
      tag,
      assetUrl,
      assetName,
      expectedSha256: expectedSha256 ?? null,
    }),
  launchIndependentProject: (projectId: string, tag: string) =>
    invoke<void>('launch_independent_project_cmd', { projectId, tag }),
  repairVodkaDependencies: () => invoke<void>('repair_vodka_dependencies_cmd'),
  activateProjectVersion: (projectId: string, tag: string) =>
    invoke<AppSnapshot>('activate_project_version_cmd', { projectId, tag }),
  uninstallProjectVersion: (projectId: string, tag: string) =>
    invoke<ManagedProject>('uninstall_project_version_cmd', { projectId, tag }),
  exportAdapterManifest: (projectId: string, destPath: string) =>
    invoke<void>('export_adapter_manifest_cmd', { projectId, destPath }),
  importAdapterManifest: (srcPath: string) =>
    invoke<ManagedProject>('import_adapter_manifest_cmd', { srcPath }),

  launchGame: () => invoke<RunningGameStatus>('launch_game_cmd'),
  dryRunLarp: () => invoke<DryRunResult>('dry_run_larp_cmd'),
  getRunningStatus: () => invoke<RunningGameStatus>('get_running_status_cmd'),
  terminateRunningGame: () => invoke<void>('terminate_running_game_cmd'),
  openFolder: (path: string) => invoke<void>('open_folder_in_explorer', { path }),

  pickDirectory: async (title: string): Promise<string | null> => {
    const res = await open({ directory: true, multiple: false, title });
    return typeof res === 'string' ? res : null;
  },
  pickFile: async (title: string, filters: { name: string; extensions: string[] }[]): Promise<string | null> => {
    const res = await open({ directory: false, multiple: false, title, filters });
    return typeof res === 'string' ? res : null;
  },
  saveFile: async (title: string, defaultPath: string, filters: { name: string; extensions: string[] }[]): Promise<string | null> => {
    const res = await save({ title, defaultPath, filters });
    return typeof res === 'string' ? res : null;
  },
};
