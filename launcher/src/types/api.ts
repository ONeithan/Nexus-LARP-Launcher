export type NavRoute =
  | 'home'
  | 'graphics'
  | 'controls'
  | 'mods'
  | 'profiles'
  | 'projects'
  | 'saves'
  | 'cache'
  | 'updates'
  | 'diagnostics'
  | 'settings';

export type OnLaunchAction = 'keep_open' | 'minimize' | 'close';

export type LarpEditionChannel = 'nvidia' | 'amd' | 'amd-fork';

export interface LauncherConfig {
  larp_dir: string;
  game_dir: string;
  active_profile_id: string;
  persistent_data_dir: string | null;
  persistent_cache_dir: string | null;
  persistent_pipeline_cache_dir: string | null;
  backups_dir: string | null;
  auto_backup_on_launch: boolean;
  backup_after_exit: boolean;
  backup_before_update: boolean;
  backup_on_change: boolean;
  backup_check_interval_sec: number;
  backup_retention_count: number;
  play_intro_video: boolean;
  on_launch_action: OnLaunchAction;
  language: string;
  custom_cover_path: string | null;
  diag_dred: boolean;
  diag_byte_views_off: boolean;
  diag_shader_replace_off: boolean;
  warn_no_controller: boolean;
  controller_visual_profile: string;
  sidebar_collapsed: boolean;
  room_mode_enabled: boolean;
  animations_enabled: boolean;
  custom_larp_env: Record<string, string>;
  migration_banner_dismissed: boolean;
  mod_shader_turbo_cache: boolean;
  mod_shader_preload_threads: string;
  mod_shader_kept_mips_mb: number;
  mod_shader_preload_all_pso: boolean;
  mod_shader_isolate_cache_by_version: boolean;
  mod_fps_boost: boolean;
  mod_fps_boost_fg: boolean;
  mod_fps_boost_lock_30: boolean;
  mod_quality_fps_boost: boolean;
  mod_quality_fps_tier: string;
  mod_quality_fps_fg: string;
  mod_quality_fps_mfg_unlocker: boolean;
  apply_game_taskbar_icon: boolean;
  auto_check_updates: boolean;
  auto_update_launcher: boolean;
  discord_rpc_enabled: boolean;
  discord_app_id: string;
  larp_trainer_enabled: boolean;
  larp_hdr_enabled: boolean;
  larp_edition: '' | LarpEditionChannel | string;
  amd_compiler_guard: boolean;
  amd_antilag2: boolean;
  amd_pipeline_hold_drawn: boolean;
  amd_fg_backend: 'xess' | 'fsr' | 'off' | string;
  runtime_engine: 'larp' | 'doomsday' | string;
  doomsday_nvidia_dir: string;
  doomsday_amd_dir: string;
  nexus_booster_enabled: boolean;
  doomsday_audio_fix: boolean;
  doomsday_safe_queues: boolean;
  doomsday_owned_addons: 'all' | 'none' | string;
  last_seen_launcher_version: string;
  initial_setup_completed: boolean;
  dlss_preset: string;
  execution_mode: 'original' | 'nexus_optimized' | 'nexus_research' | string;
  memory_profile: 'original' | 'balanced' | 'high_capacity' | 'texture_integrity' | 'max_native_perf' | 'adaptive_x3d' | string;
  adaptive_streaming_enabled: boolean;
  nvme_cache_limit_gb: number;
  auto_clamp_oversized_resolution: boolean;
  experimental_wait_spin_us: number;
  diag_card_times: boolean;
  diag_d3d12_debug: boolean;
  active_project_id: string;
  active_project_version: string;
  launcher_monitor_id: string;
  game_monitor_id: string;
  game_picture_monitor_id: string;
  start_in_game_picture: boolean;
  always_start_maximized: boolean;
  dismissed_pager_log_signature: string;
}

export interface BackgroundJobProgress {
  job_id: string;
  kind: 'backup' | 'migration' | 'cache_pack' | string;
  stage: string;
  current: number;
  total: number;
  percent: number;
  message: string;
  done: boolean;
}

export interface OperationHistoryEntry {
  id: string;
  timestamp: string;
  kind: string;
  title: string;
  details: string;
  success: boolean;
}

export interface GpuInfo {
  name: string;
  vendor: string;
  vendor_id: number;
  vram_mb: number;
  driver_version: string | null;
}

export interface StorageInfo {
  drive: string;
  bus_type: string;
  media_type: string;
  model: string;
  is_nvme: boolean;
  is_ssd: boolean;
  free_gb: number;
  total_gb: number;
}

export interface DxgiMemorySnapshot {
  local_budget_mb: number;
  local_usage_mb: number;
  nonlocal_budget_mb: number;
  nonlocal_usage_mb: number;
  scope_note?: string;
}

export interface MonitorDisplayInfo {
  id: string;
  friendly_name: string;
  index: number;
  x: number;
  y: number;
  width: number;
  height: number;
  work_x: number;
  work_y: number;
  work_width: number;
  work_height: number;
  is_primary: boolean;
}

export interface WindowMonitorMoveResult {
  fell_back_to_primary: boolean;
  target_monitor_label: string;
}

export interface MemoryModuleInfo {
  slot: string;
  manufacturer: string;
  part_number: string;
  capacity_mb: number;
  speed_mts: number;
}

export interface MemoryTopologyInfo {
  modules: MemoryModuleInfo[];
  total_slots_used: number;
  is_asymmetric_flex_mode: boolean;
  effective_speed_mts: number | null;
  note: string;
}

export interface PcieLinkInfo {
  current_gen: number | null;
  current_width: number | null;
  max_gen: number | null;
  max_width: number | null;
}

export interface HardwareInfo {
  cpu_name: string;
  physical_cores: number;
  logical_cores: number;
  total_ram_mb: number;
  available_ram_mb: number;
  gpu: GpuInfo;
  monitor_width: number;
  monitor_height: number;
  larp_storage: StorageInfo | null;
  game_storage: StorageInfo | null;
  dxgi_memory?: DxgiMemorySnapshot | null;
  memory_topology?: MemoryTopologyInfo | null;
  pcie_link?: PcieLinkInfo | null;
  monitors?: MonitorDisplayInfo[];
}

export interface BuildInfo {
  raw_header: string;
  version: string;
  package_kind: string;
  channel: string;
  branch: string;
  commit: string;
  shader_cache_impact: string;
  expected_sha256: string | null;
  actual_sha256: string | null;
  sha256_matches: boolean | null;
  built_utc: string;
}

export interface LarpValidation {
  valid: boolean;
  larp_dir: string;
  runtime_kind?: 'larp' | 'doomsday' | string;
  larp_exe_exists: boolean;
  shader_replace_exists: boolean;
  dlss_exists: boolean;
  fsr_exists: boolean;
  agility_d3d12_exists: boolean;
  sdl3_exists: boolean;
  streamline_exists: boolean;
  game_dir_txt: string | null;
  build_info: BuildInfo | null;
  uses_legacy_untested_keys: boolean;
  effective_data_dir: string;
  effective_cache_dir: string;
  issues: string[];
  warnings: string[];
}

export interface GameValidation {
  valid: boolean;
  game_dir: string;
  exe_exists: boolean;
  appdata_rpf_exists: boolean;
  ttdb_graphics_exists: boolean;
  ttdb_graphics_size: number | null;
  microsoft_game_config_exists: boolean;
  title_id: string;
  issues: string[];
  warnings: string[];
}

export interface RunningGameStatus {
  running: boolean;
  pid: number | null;
  elapsed_seconds: number | null;
  launched_by_nexus: boolean;
}

export interface LaunchProfile {
  id: string;
  name: string;
  description: string;
  builtin: boolean;
  console: string;
  resolution: string;
  frame_rate: string;
  upscaler: string;
  upscaler_mode: string;
  upscaler_sharpening: string;
  frame_generation: string;
  frame_generator: string;
  reflex: string;
  texture_detail: string;
  display_mode: string;
  perf_overlay: string;
  stream_budget: string;
  card_budget: string;
  nvapi_cvv: string;
  extra_picture: Record<string, string>;
}

export interface EffectiveValue {
  value: string;
  source: 'cli' | 'env' | 'ini' | 'default' | string;
}

export interface EffectiveSettings {
  console: EffectiveValue;
  resolution: EffectiveValue;
  frame_rate: EffectiveValue;
  upscaler: EffectiveValue;
  upscaler_mode: EffectiveValue;
  upscaler_sharpening: EffectiveValue;
  frame_generation: EffectiveValue;
  frame_generator: EffectiveValue;
  reflex: EffectiveValue;
  texture_detail: EffectiveValue;
  display_mode: EffectiveValue;
  perf_overlay: EffectiveValue;
  stream_budget: EffectiveValue;
  card_budget: EffectiveValue;
  nvapi_cvv: EffectiveValue;
  controls_mode: EffectiveValue;
  prompts_mode: EffectiveValue;
  ds_triggers: EffectiveValue;
  active_profile_id: string;
  matched_profile_id: string | null;
  profile_in_sync: boolean;
  profile_drift_fields: string[];
}

export interface LaunchPreview {
  larp_exe: string;
  game_exe: string;
  args: string[];
  env_vars: [string, string][];
  effective_data_dir: string;
  effective_cache_dir: string;
  effective_pipeline_cache_dir: string;
  title_id: string;
  ini_paths: string[];
  full_command_line: string;
  warnings: string[];
}

export interface AppSnapshot {
  config: LauncherConfig;
  hardware: HardwareInfo;
  larp_validation: LarpValidation;
  game_validation: GameValidation;
  running_status: RunningGameStatus;
  profiles: LaunchProfile[];
  effective_settings: EffectiveSettings;
}

export interface SettingOptionMeta {
  key: string;
  legacy_key: string | null;
  section: string;
  file: string;
  env_var: string | null;
  category: string;
  label_pt: string;
  description_pt: string;
  value_type: string;
  choices: string[];
  default_value: string;
  requires_restart: boolean;
  apply_mode_pt: string;
  is_experimental: boolean;
  risk_note_pt: string | null;
  perf_impact_pt: string;
  min_version: string;
  runtime_only: boolean;
}

export interface AllIniSettings {
  settings_ini: Record<string, Record<string, string>>;
  options_ini: Record<string, string>;
  menu_style_ini: Record<string, string>;
  controls_ini: Record<string, string>;
  controls_source: string;
  uses_legacy_untested_keys: boolean;
}

export interface SaveVerificationBreakdown {
  structure_valid: boolean;
  ids_compatible: boolean;
  schema_compatible: boolean;
  game_recognition_verified: boolean;
  gameplay_load_verified: boolean;
}

export interface SaveContainerSummary {
  folder_name: string;
  container_name: string;
  display_name: string;
  scid: string;
  xuid: string;
  active_version: string;
  blob_count: number;
  blob_names: string[];
  total_size_bytes: number;
  manifest_modified_unix: number;
  header_timestamp_unix: number | null;
  mission_title: string | null;
  progress_percent: number | null;
  slot_index: number | null;
  schema_guid_hex: string | null;
  asav_version: number | null;
  valid: boolean;
  verification: SaveVerificationBreakdown;
  issues: string[];
  is_autosave: boolean;
  is_manual_slot: boolean;
}

export interface SaveConflictWarning {
  autosave_folder: string;
  autosave_title: string;
  autosave_mtime: number;
  manual_folder: string;
  manual_title: string;
  manual_mtime: number;
  message: string;
}

export interface SaveScanResult {
  effective_data_dir: string;
  title_id: string;
  xuid: string;
  xuid_compatible: boolean;
  storage_exists: boolean;
  storage_has_settings: boolean;
  total_quota_used_bytes: number;
  quota_limit_bytes: number;
  containers: SaveContainerSummary[];
  conflict_warning: SaveConflictWarning | null;
  issues: string[];
}

export interface SaveBackupMetadata {
  id: string;
  created_at: string;
  reason: string;
  title_id: string;
  larp_version: string;
  source_data_dir: string;
  total_size_bytes: number;
  file_count: number;
}

export interface CacheCategoryStats {
  id: string;
  label: string;
  path: string;
  exists: boolean;
  size_bytes: number;
  file_count: number;
  description: string;
}

export interface PipelineBlobGroup {
  folder_name: string;
  path: string;
  size_bytes: number;
  file_count: number;
  is_legacy: boolean;
}

export interface NvidiaShaderHeapStatus {
  profile_name: string | null;
  heap_mb: number | null;
  raw_output: string;
  is_default_512: boolean;
}

export interface CacheOverview {
  effective_cache_dir: string;
  effective_pipeline_dir: string;
  categories: CacheCategoryStats[];
  total_size_bytes: number;
  pipeline_blob_groups: PipelineBlobGroup[];
  shader_replace_count: number;
  nv_heap: NvidiaShaderHeapStatus | null;
}

export interface ReleaseAssetInfo {
  name: string;
  size: number;
  download_url: string;
  package_kind: string;
  platform: string;
  gpu_channel: string;
  expected_sha256: string | null;
  compatible_with_host: boolean;
  compatibility_note: string;
}

export interface ReleaseInfo {
  tag_name: string;
  name: string;
  published_at: string;
  prerelease: boolean;
  html_url: string;
  body: string;
  assets: ReleaseAssetInfo[];
}

export interface UpdateProgressEvent {
  stage: string;
  downloaded_bytes: number;
  total_bytes: number | null;
  percent: number;
  message: string;
}

export interface PreparedUpdate {
  tag_name: string;
  asset_name: string;
  zip_path: string;
  extracted_dir: string;
  computed_sha256: string;
  expected_sha256: string | null;
  sha256_verified: boolean | null;
  package_kind: string;
}

export interface ImportDoomsdayResult {
  edition: 'nvidia' | 'amd' | string;
  dest_dir: string;
  version: string;
  sha256: string | null;
  official_hash_match: boolean | null;
}

export interface HeavyBackgroundApp {
  process_name: string;
  display_name: string;
  instance_count: number;
  ram_mb: number;
  estimated_vram_note: string;
  auto_respawns_note?: string | null;
}

export interface BackgroundVramReport {
  gpu_used_mb: number | null;
  gpu_total_mb: number | null;
  gpu_free_mb: number | null;
  game_running?: boolean;
  game_process_vram_mb?: number | null;
  non_game_vram_mb?: number | null;
  vram_measurement_source?: string;
  heavy_apps: HeavyBackgroundApp[];
}

export interface UninstallLarpResult {
  mode: 'binaries_only' | 'binaries_and_cache' | 'full_reset' | string;
  backup_id: string | null;
  removed_items: number;
  freed_bytes: number;
}

export interface RollbackSnapshot {
  id: string;
  created_at: string;
  previous_version: string;
  path: string;
}

export interface DiagnosticFinding {
  id: string;
  severity: 'critical' | 'warning' | 'info' | string;
  status: 'active_confirmed' | 'historical' | 'mitigation_applied' | 'awaiting_validation' | 'info' | string;
  status_label: string;
  category: string;
  title: string;
  observed_facts: string[];
  hypotheses: string[];
  recommendations: string[];
}

export interface TelemetrySample {
  index: number;
  timestamp: string | null;
  elapsed_sec: number;
  fps: number;
  frametime_ms: number;
  gpu_busy_pct: number | null;
  pipelines_being_made: number | null;
  vram_used_mb: number | null;
  vram_budget_mb: number | null;
  shared_ram_mb: number | null;
}

export interface TelemetryAggregates {
  sample_count: number;
  session_duration_sec: number | null;
  avg_fps: number | null;
  min_fps: number | null;
  max_fps: number | null;
  p95_frametime_ms: number | null;
  p50_frametime_ms?: number | null;
  p99_frametime_ms?: number | null;
  fps_p1_samples?: number | null;
  estimated_presented_fps?: number | null;
  peak_vram_mb: number | null;
  peak_shared_ram_mb: number | null;
  avg_gpu_busy_pct: number | null;
}

export interface PipelineCacheMetrics {
  on_disk_blob_files: number | null;
  listed: number | null;
  queued: number | null;
  quad_mask_variants: number | null;
  without_stored_shader: number | null;
  queue_ms: number | null;
  made: number | null;
  resident_graphics: number | null;
  loaded_with_blob: number | null;
  skipped_with_blob: number | null;
  created_without_blob: number | null;
  being_made_last_frame: number | null;
}

export interface StreamedMemoryMetrics {
  original_budget_mb: number | null;
  active_budget_mb: number | null;
  is_auto_budget: boolean;
  refusals_count: number | null;
  refused_mb: number | null;
  in_use_mb: number | null;
  refusals_per_minute: number | null;
}

export interface LogTelemetrySummary {
  last_fps: number | null;
  last_frametime_ms: number | null;
  vram_used_mb: number | null;
  vram_budget_mb: number | null;
  shared_ram_used_mb: number | null;
  process_private_mb: number | null;
  streamed_refusals_count: number | null;
  dstorage_entries: number | null;
  dstorage_mb: number | null;
  shader_replacements_loaded: number | null;
  pipelines_cached_count: number;
  pipelines_rebuilt_count: number;
  pipelines_building_pending: number | null;
  pipeline_metrics: PipelineCacheMetrics;
  streamed_metrics: StreamedMemoryMetrics;
  aggregates: TelemetryAggregates;
  samples: TelemetrySample[];
  fg_requested?: string | null;
  fg_effective?: string | null;
  fg_multiplier_effective?: number;
  card_times_detected?: boolean;
  between_lists_ms?: number | null;
  copy_queue_wait_ms?: number | null;
  lists_per_frame?: number | null;
  configured_resolution?: string | null;
  internal_render_resolution?: string | null;
  monitor_resolution_from_log?: string | null;
  supersampling_mismatch?: boolean;
}

export interface CorrelatedIncident {
  signature_id: string;
  hresult: string;
  classification: string;
  root_cause_stage: string;
  summary: string;
  occurrences: number;
  recommended_action: string;
}

export interface AdaptiveStreamingPlan {
  recommended_stream_budget_mb: number;
  recommended_kept_mips_mb: number;
  recommended_dstorage_cache_gb: number;
  recommended_wait_spin_us: number | null;
  nvme_free_gb: number;
  nvme_safe_cap_gb: number;
  wddm_budget_mb: number;
  wddm_used_mb: number;
  background_vram_mb: number | null;
  resolution_exceeds_monitor: boolean;
  monitor_resolution: string;
  configured_resolution: string;
  suggested_clamp_resolution: string | null;
  pixel_overshoot_pct?: number | null;
  pixel_reduction_pct?: number | null;
  target_monitor_label?: string | null;
  pager_saturated_last_run: boolean;
  reasons: string[];
  warnings: string[];
}

export interface EngineCapabilities {
  pipeline_list: boolean;
  pipeline_compile: boolean;
  external_cache: boolean;
  graphics_settings_ini: boolean;
  stream_budget_cli: boolean;
  card_budget_cli: boolean;
  card_times: boolean;
  dred: boolean;
  f10_menu: boolean;
}

export interface UniversalAdapterManifest {
  id: string;
  name: string;
  description: string;
  author: string;
  icon_url: string | null;
  source_kind: string;
  source_url: string;
  compatibility: 'native_larp' | 'adapted' | 'independent' | 'unknown' | string;
  compatibility_reasons: string[];
  executable_rel_path: string;
  launch_args_template: string[];
  env_prefix: string;
  extra_env: Record<string, string>;
  working_dir_mode: string;
  shares_larp_game_dir: boolean;
  isolated_cache_subdir: string;
  capabilities: EngineCapabilities;
  pipeline_contract: string | null;
}

export interface InstalledProjectVersion {
  tag: string;
  install_dir: string;
  installed_at: string;
  executable_path: string;
  sha256: string | null;
  size_bytes: number;
}

export interface ManagedProject {
  manifest: UniversalAdapterManifest;
  installed_versions: InstalledProjectVersion[];
  active_version: string | null;
  latest_remote_tag: string | null;
  latest_remote_published_at: string | null;
  readme_excerpt: string | null;
  last_checked_at: string | null;
  is_builtin: boolean;
}

export interface ProjectReleaseAsset {
  name: string;
  size: number;
  download_url: string;
  expected_sha256: string | null;
  os_hint: string;
  compatible_with_host: boolean;
}

export interface ProjectReleaseInfo {
  tag_name: string;
  name: string;
  published_at: string;
  prerelease: boolean;
  html_url: string;
  body: string;
  assets: ProjectReleaseAsset[];
}

export interface AudioDeviceInfo {
  name: string;
  status: string;
  manufacturer: string;
}

export interface TimelineEvent {
  timestamp: string;
  unix_ts: number | null;
  kind: string;
  title: string;
  details: string;
}

export interface DiagnosticsReport {
  analyzed_at: string;
  play_log_exists: boolean;
  play_err_exists: boolean;
  crashes_log_exists: boolean;
  last_session_started_at: string | null;
  last_session_ended_at: string | null;
  last_crash_unix: number | null;
  nv_heap_mb: number | null;
  active_issue_count: number;
  historical_crash_count: number;
  audio_devices: AudioDeviceInfo[];
  telemetry: LogTelemetrySummary;
  findings: DiagnosticFinding[];
  crash_entries: string[];
  timeline: TimelineEvent[];
  correlated_incidents?: CorrelatedIncident[];
  play_log_signature?: string | null;
}

export interface DryRunResult {
  success: boolean;
  exit_code: number | null;
  output: string;
}

export interface UpdateMonitorState {
  checking: boolean;
  lastCheckedAt: number | null;
  latestStable: ReleaseInfo | null;
  availableUpdate: ReleaseInfo | null;
  releases: ReleaseInfo[];
  error: string | null;
}

export interface GameExitedEvent {
  exit_code: number | null;
  duration_seconds: number;
  log_path: string;
  post_exit_backup_id: string | null;
}

export interface ConnectedControllerInfo {
  slot: number;
  connected: boolean;
  display_name: string;
  vendor_hint: '8bitdo' | 'xbox' | 'playstation' | 'xinput' | string;
  xinput_compatible: boolean;
  connection_type: string;
  battery_type: string;
  battery_level: string;
  supports_vibration: boolean;
}

export interface ControllersStatusReport {
  checked_at: string;
  any_connected: boolean;
  controllers: ConnectedControllerInfo[];
  pnp_device_names: string[];
  sdl3_present: boolean;
  sdl3_note: string;
}

export interface ControllerLiveState {
  slot: number;
  connected: boolean;
  packet_number: number;
  a: boolean;
  b: boolean;
  x: boolean;
  y: boolean;
  lb: boolean;
  rb: boolean;
  back: boolean;
  start: boolean;
  ls: boolean;
  rs: boolean;
  dpad_up: boolean;
  dpad_down: boolean;
  dpad_left: boolean;
  dpad_right: boolean;
  lt: number;
  rt: number;
  lx: number;
  ly: number;
  rx: number;
  ry: number;
}

export interface MigrationTargetCheck {
  label: string;
  source_dir: string;
  target_dir: string;
  same_path: boolean;
  source_exists: boolean;
  source_size_bytes: number;
  source_file_count: number;
  target_has_existing_files: boolean;
  target_existing_count: number;
  volume_mount: string;
  volume_free_bytes: number;
  has_enough_space: boolean;
}

export interface MigrationPlan {
  can_proceed: boolean;
  blocking_reasons: string[];
  warnings: string[];
  data_check: MigrationTargetCheck;
  cache_check: MigrationTargetCheck;
  backups_dir: string;
  backups_volume_free_bytes: number;
  recommended_commands: string[];
}

export interface MigrationExecuteRequest {
  target_data_dir: string;
  target_cache_dir: string;
  target_backups_dir: string;
  migrate_data: boolean;
  migrate_cache: boolean;
  conflict_strategy: 'keep_destination' | 'merge_preserve_newer' | 'backup_and_overwrite';
}

export interface MigrationResult {
  success: boolean;
  backup_created_id: string | null;
  data_files_copied: number;
  cache_files_copied: number;
  skipped_locked_files: number;
  restart_required: boolean;
  verified_critical_hashes: number;
  confirmed_effective_data_dir: string;
  confirmed_effective_cache_dir: string;
  message: string;
}

export interface ShaderDualitySyncReport {
  linked_files: number;
  copied_files: number;
  skipped_existing: number;
  skipped_invalid: number;
  source_dirs_scanned: string[];
  target_dir: string;
}

export interface DiscordRpcStatus {
  enabled: boolean;
  connected: boolean;
  discord_running: boolean;
  has_app_id: boolean;
  activity_summary: string;
  last_error: string | null;
}

export interface LauncherReleaseCheck {
  current_version: string;
  latest_version: string;
  update_available: boolean;
  release_name: string;
  release_notes: string;
  published_at: string;
  exe_download_url: string | null;
  exe_name: string | null;
  exe_size: number;
  sha256_url: string | null;
  expected_sha256: string | null;
  html_url: string;
}

export interface LauncherUpdateProgress {
  stage: string;
  downloaded_bytes: number;
  total_bytes: number | null;
  percent: number;
  message: string;
}

export interface LauncherUpdateApplyResult {
  target_exe_path: string;
  new_version: string;
  verified_sha256: string;
  restart_triggered: boolean;
}
