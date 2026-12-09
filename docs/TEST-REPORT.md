# Relatório de Testes e Validação — Nexus LARP Launcher (`docs/TEST-REPORT.md`)

**Data:** 2026-12-09  
**Versão testada:** `1.0.11` (Canal Experimental `v1.3.0-exp.1` PR `#2811`, Auditoria `v1.0.10`, Modo Game Picture, Multi-Monitor, Foco/Cursor & 100% `en-US`)  
**Toolchain Launcher:** `rustc 1.100.1` (`stable-x86_64-pc-windows-gnu`), `w64devkit GCC`, `Node`, `npm`  
**Toolchain Motor Isolada (`toolchain/`):** `stable-x86_64-pc-windows-msvc 1.100.1`, `DXC v1.10.2611`, `LLVM 23.1.7`, `xwin 0.10.0` (Windows SDK `10.0.26100` + MSVC CRT), `PresentMon 2.6.1 x64`

---

## 1. Resumo dos Resultados Executados na v1.0.11

| Camada | Comando Executado | Resultado Real | Detalhes |
| --- | --- | --- | --- |
| **Motor Experimental (`v1.3.0-exp.1`)** | `cargo +stable-x86_64-pc-windows-msvc test` + `build --release -p larp` | **Testes upstream aprovados + Binário compilado** | `larp-shader user_zero_is_for_nvidia_graphics_stages_only` (`1 passed`), `larp-gpu legacy_windows_blobs_are_ignored_and_incomplete_identity_reuses_only_memory` (passed). Gerado `engines\nexus-larp-exp\v1.3.0-exp.1\bin\larp.exe` (`18.168.320` bytes · `SHA-256: ac72f575f54c5b3b79d3414ad0eb2c0b3a06a3c5d14ab933ebed22b29d1186bb`) + `155` arquivos `shader-replace` (`larp.exe --version` -> `larp 0.1.0`). **Pendente teste A/B dentro do jogo pelo usuário.** |
| **Auditoria i18n (`pt-BR` ↔ `en-US`)** | `node scripts/check-i18n.mjs --strict` | **Exit 0 (`UNTRANSLATED_TSX_HITS=0`)** | `PT_KEYS=27 EN_KEYS=27`, `MISSING_IN_EN=0`, `EXTRA_IN_EN=0`, `UNTRANSLATED_TSX_HITS=0`. |
| **Backend Rust (Unit + Integration)** | `cargo test --lib -- --nocapture` | **60 passed, 0 failed, 1 ignored** (`0.89s`, 0 warnings) | Inclui novos testes `monitor_resolver_falls_back_to_primary_when_saved_disconnected`, `non_game_vram_subtracts_game_and_respects_4gb_threshold`, além de toda a suíte `adaptive_streaming`, `hardware`, `project_manager`, `diagnostics` e `updater`. O 1 ignorado é `live_discord_ipc_handshake_and_set_activity` (requer Discord aberto). |
| **Frontend TypeScript + Vite** | `npx tsc --noEmit && npm run build` | **0 erros** (`1635` módulos, `2.85s`) | `GamePictureMode.tsx`, `SettingsPage.tsx`, `HomePage.tsx`, `ModsPage.tsx`, `ControlsPage.tsx`, `GraphicsPage.tsx`, `ProfilesPage.tsx`, `DiagnosticsPage.tsx`, `WhatsNewModal.tsx` compilados. |
| **Packaging Standalone EXE** | `npm run tauri build -- --no-bundle` + `cargo build --release` (`standalone-exe`) | **`Nexus-LARP-Launcher.exe` (`9.017.344` bytes)** | `SHA-256: f5ac69404b04b3baa8995121d2380d9868d0131db39640c3bfdf5475b01daff3` · `ProductVersion = 1.0.11` · `FileVersion = 1.0.11`. Contém `payload.zip` com `nexus-larp-launcher.exe` + `WebView2Loader.dll`. Releases `v1.0.0`–`v1.0.10` preservados intactos em `dist's/`. |
| **Smoke Test Isolado (`--root`)** | `dist's/v1.0.11/Nexus-LARP-Launcher.exe --root %TEMP%\TestDriveV11` | **Aprovado (`APPDATA_NEW_WEBVIEW2_COUNT=0`)** | `WORKSPACE_CREATED=True`, `EXTRACTED_WEBVIEW2LOADER=True`, `PORTABLE_WEBVIEW2=True`, `HAS_MONITOR_AND_EXP_KEYS=True`, `ALWAYS_START_MAXIMIZED=True`, `HAS_V11_FINAL_LOG=True`, `CONFIG_FILE=config.json`. Pasta temporária removida após validação. |

---

## 2. Histórico Anterior — v1.0.10

**Versão testada:** `1.0.10` (`Nexus Adaptive Streaming`, `Hardware Intelligence DXGI/SMBIOS/PCIe`, `Failure Forensics + LARP_CARD_TIMES=1`, `Nexus Project Manager & Universal Adapter`)  

| Camada | Comando Executado | Resultado Real | Detalhes |
| --- | --- | --- | --- |
| **Backend Rust (Unit + Integration)** | `cargo test --lib -- --nocapture` | **58 passed, 0 failed, 1 ignored** | Inclui 5 novos testes de `adaptive_streaming`, 2 de `hardware`, 3 de `project_manager`, novos testes de `diagnostics` (pager saturation, resolution mismatch, FG base vs presented, `LARP_CARD_TIMES`), além da suíte completa existente. O 1 ignorado é `live_discord_ipc_handshake_and_set_activity` (requer Discord aberto). |
| **Frontend TypeScript + Vite** | `npx tsc --noEmit && npm run build` | **0 erros** (`1635 módulos`, `3.35s`) | Tipagem estrita `v1.0.10` validada (`ProjectsPage.tsx`, `HomePage.tsx`, `ModsPage.tsx`, `DiagnosticsPage.tsx`, `WhatsNewModal.tsx`, `i18n`, `types/api.ts`). |
| **Packaging Standalone EXE** | `npm run tauri build -- --no-bundle` + `build-standalone` | **`Nexus-LARP-Launcher.exe` (`8.971.776` bytes)** | `SHA-256: b37861cb6804e98567750015b734fdc0c569a53ac0fc3ad65a087b2cc327d91b` · `ProductVersion = 1.0.10` · `FileVersion = 1.0.10`. Releases anteriores (`v1.0.0`–`v1.0.9`) preservados intactos em `dist's/`. |
| **Smoke Test Isolado (`--root`)** | `Nexus-LARP-Launcher.exe --root %TEMP%\TestDriveV10Clean` | **Aprovado (`APPDATA_NEW_WEBVIEW2_COUNT=0`)** | Workspace criado em 1s (`WORKSPACE_CREATED=True`), WebView2 portátil ativo (`WebView2-8d0998d0`), `config.json` inicializado com `execution_mode=nexus_optimized`, `memory_profile=balanced`, `adaptive_streaming_enabled=True`, `nvme_cache_limit_gb=25`, e `launcher.log` gravando `Nexus LARP Launcher v1.0.10 iniciado.`. |

---

## 3. Histórico Anterior — v1.0.9

**Versão testada:** `1.0.9` (`Fix object_detail_distance 0.75/0.5`, `LARP_DLSS_PRESET=E/K/M`, `Liberador VRAM 2º Plano`, `Desinstalar LARP 3 Modos`, `Inspetor Dinâmico c/ Diagnóstico`, `Fix Badges & Markdown UI`)  

### Resumo dos Resultados Executados na v1.0.9

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test -- --nocapture` (`launcher/src-tauri`) | **48 passed / 0 failed** (`1 ignored` — `live_discord_ipc_handshake_and_set_activity`, zero warnings, `0.81s`) — inclui `allowlist_accepts_known_vram_hogs_and_rejects_system_and_game`, `uninstall_larp_preserves_saves_and_creates_backup_across_all_modes`, `effective_dlss_preset` (`E`/`K`/`M`/AMD) e `object_detail_distance` `0.75`/`0.5` + sanitização `0.85` |
| TypeScript + Vite Build (`v1.0.9`) | `npx tsc --noEmit && npm run build` | **PASSOU** (`exit 0`, `1633` módulos transformados, `3.35s`) |
| Build Standalone `v1.0.9` | `npm run tauri build -- --no-bundle` + `payload.zip` (`nexus-larp-launcher.exe` + `WebView2Loader.dll`) + `cargo build --release` (`launcher/standalone-exe`) | **PASSOU** — gerado único **`Nexus-LARP-Launcher.exe`** (`8.768.000` bytes · `ProductVersion='1.0.9'`, `SHA256='1223cb72ada9b53b3e5ba93a1c6613a0f808d3921565036d789c9fe195876d8e'`) |
| Smoke Test Isolado Zero-AppData (`v1.0.9`) | Execução de `dist's/v1.0.9/Nexus-LARP-Launcher.exe --root <tmp>\TestDrive` em pasta vazia | **PASSOU** — **`PRODUCT_VERSION=1.0.9`**, **`WORKSPACE_CREATED=True`**, **`PORTABLE_WEBVIEW2=True`**, **`APPDATA_NEW_WEBVIEW2_COUNT=0`**, **`CONFIG_HAS_DLSS_PRESET=True`**, log `[2026-12-09 02:13:14] [INFO] Nexus LARP Launcher v1.0.9 iniciado.` |

## Histórico Anterior — v1.0.8

**Data:** 2026-12-09  
**Versão testada:** `1.0.8` (`Escudo Anti-2FPS 8 GB VRAM`, `Separação 3 Canais NVIDIA / AMD Oficial / Fork iceboerg00`, `Fix Loop Wizard Inicial`, `Splash Dinâmico v1.0.8` + `WebView2Loader.dll` empacotado)  

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test -- --nocapture` (`launcher/src-tauri`) | **46 passed / 0 failed** (`1 ignored` — `live_discord_ipc_handshake_and_set_activity`, zero warnings) — inclui `safe_kept_mips_mb_for_vram(4096, 8192) == Some(128)`, `safe_texture_detail_for_quality_mod` (`2 levels down` em `3x`/`4x` no 8 GB + `bvh_quality=low`), `initial_setup_completed` roundtrip/auto-migração e 3 caches distintos (`nvidia`, `amd`, `amd-fork`) |
| TypeScript + Vite Build (`v1.0.8`) | `npx tsc --noEmit && npm run build` | **PASSOU** (`exit 0`, `1633` módulos transformados, `3.22s`) |
| Build Standalone `v1.0.8` | `npm run tauri build -- --no-bundle` + `payload.zip` (`nexus-larp-launcher.exe` + `WebView2Loader.dll`) + `cargo build --release` (`launcher/standalone-exe`) | **PASSOU** — gerado único **`Nexus-LARP-Launcher.exe`** (`8.723.456` bytes · `ProductVersion='1.0.8'`, `SHA256='234b9d0195153201dc327c9d67d224654a6a5ba8fc27aa9d38a11678ae26d777'`) |
| Smoke Test Isolado Zero-AppData (`v1.0.8`) | Execução de `dist's/v1.0.8/Nexus-LARP-Launcher.exe --root <tmp>\TestDrive` em pasta vazia | **PASSOU** — **`PRODUCT_VERSION=1.0.8`**, **`WORKSPACE_CREATED=True`**, **`PORTABLE_WEBVIEW2=True`**, **`APPDATA_NEW_WEBVIEW2_COUNT=0`**, **`CONFIG_HAS_INIT_FLAG=True`**, log `[2026-12-09 00:22:50] [INFO] Nexus LARP Launcher v1.0.8 iniciado.` |

## Histórico Anterior — v1.0.7

**Data:** 2026-12-08  
**Versão testada:** `1.0.7` (`Pronto p/ LARP v1.3.0 NVIDIA & AMD`, `Remoção Doomsday`, `Cache GitHub Zero-403 + ETag`, `Perguntar antes de Atualizar`, `Discord 2 Estados`, `Pause Seguro & Limpeza profiles.json`)  

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Auditoria Segurança LARP `v1.3.0` (`docs/Larp`) | `MpCmdRun.exe -Scan -ScanType 3` + verificação SHA-256 & flags `larp.exe` | **LIMPO** (`DEFENDER_EXIT=0`, zero ameaças); `larp.exe` SHA-256 `486050ec...4115c` validado; confirmados novos flags nativos (`LARP_SUBRENDER_WORKERS`, `LARP_DSTORAGE_CACHE_GB`, `LARP_OPT_SKIP_UNTOUCHED_LISTS`, `LARP_ONE_QUEUE`, `LARP_ALIAS_SHARE`, `LARP_DLSS_PRESET`) |
| Backend Rust (`cargo test`) | `cargo test -- --nocapture` (`launcher/src-tauri`) | **46 passed / 0 failed** (`1 ignored` — `live_discord_ipc_handshake_and_set_activity`, zero warnings) — inclui `parses_v130_plain_checksum_block_and_classifies_official_amd_and_disk_cache`, `sanitize_builtin_profiles_cleans_stale_card_and_stream_budget`, `nexus_booster_emits_larp_130_flags_and_amd_safety_override` e `builds_valid_playing_and_idle_activity_payloads` |
| TypeScript + Vite Build (`v1.0.7`) | `npx tsc --noEmit && npm run build` | **PASSOU** (`exit 0`, `1633` módulos transformados, `2.79s`) |
| Build Standalone `v1.0.7` | `npm run tauri build -- --no-bundle` + `cargo build --release` (`launcher/standalone-exe`) | **PASSOU** — gerado único **`Nexus-LARP-Launcher.exe`** (`8.718.848` bytes · `ProductVersion='1.0.7'`, `SHA256='9c43bcf27cd6895f5e615b70dd69a87b7cfe01a353245f58609d192da5da6d29'`) |
| Smoke Test Isolado Zero-AppData (`v1.0.7`) | Execução de `dist's/v1.0.7/Nexus-LARP-Launcher.exe --root <tmp>\TestDrive` em pasta vazia | **PASSOU** — **`PRODUCT_VERSION=1.0.7`**, **`WORKSPACE_CREATED=True`**, **`PORTABLE_WEBVIEW2=True`**, **`APPDATA_NEW_WEBVIEW2_COUNT=0`**, log `[2026-12-08 22:44:13] [INFO] Nexus LARP Launcher v1.0.7 iniciado.` |

## Histórico Anterior — v1.0.6

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test -- --nocapture` (`launcher/src-tauri`) | **44 passed / 0 failed** (`1 ignored` — `live_discord_ipc_handshake_and_set_activity`, zero warnings) — inclui `sanitize_legacy_preset_artifacts_cleans_v104_v105_poisoned_files`, verificação de ausência de `card_budget=6144`, `LARP_KEPT_MIPS_MB=0` e `grass_quality`, e reset das 5 chaves de iluminação/GI/sombras para `default` |
| TypeScript + Vite Build (`v1.0.6`) | `npx tsc --noEmit && npm run build` | **PASSOU** (`exit 0`, `1633` módulos transformados, `3.22s`) |
| Build Standalone `v1.0.6` | `npm run tauri build -- --no-bundle` + `cargo build --release` (`launcher/standalone-exe`) | **PASSOU** — gerado único **`Nexus-LARP-Launcher.exe`** (`8.676.352` bytes · `ProductVersion='1.0.6'`, `SHA256='5cc942d7ee8e95b7db57bb4873b895373e0c9f2499cd8a35d00ea2d73fb35e76'`) |
| Smoke Test Isolado Zero-AppData (`v1.0.6`) | Execução de `dist's/v1.0.6/Nexus-LARP-Launcher.exe --root <tmp>\TestDrive` em pasta vazia | **PASSOU** — **`PRODUCT_VERSION=1.0.6`**, **`WORKSPACE_CREATED=True`**, **`PORTABLE_WEBVIEW2=True`**, **`APPDATA_NEW_WEBVIEW2_COUNT=0`**, log `[2026-12-08 21:34:47] [INFO] Nexus LARP Launcher v1.0.6 iniciado.` |

## Histórico Anterior — v1.0.5

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test -- --nocapture` (`launcher/src-tauri`) | **43 passed / 0 failed** (`1 ignored` — `live_discord_ipc_handshake_and_set_activity`, zero warnings) — inclui validação de que nenhuma das 5 flags experimentais (`LARP_COPY_MEMO`, `LARP_QUAD_PREWARM`, `LARP_WAIT_SPIN_US`, `LARP_PIPELINE_WAIT_MS`, `LARP_NO_TEARING`) é injetada e de que `stream_budget = default` + reset de `vrs_enabled`/`async_compute_enabled`/`small_cull_threshold`/`world_height_shadow_quality` passam |
| TypeScript + Vite Build (`v1.0.5`) | `npx tsc --noEmit && npm run build` | **PASSOU** (`exit 0`, `1633` módulos transformados, `2.96s`) |
| Build Standalone `v1.0.5` | `npm run tauri build -- --no-bundle` + `cargo build --release` (`launcher/standalone-exe`) | **PASSOU** — gerado único **`Nexus-LARP-Launcher.exe`** (`8.668.672` bytes · `ProductVersion='1.0.5'`, `SHA256='415b078acf19c595f636c0f301f99606f5c676d700a73df33ffb76c58583f70f'`) |
| Smoke Test Isolado Zero-AppData (`v1.0.5`) | Execução de `dist's/v1.0.5/Nexus-LARP-Launcher.exe --root <tmp>\TestDrive` em pasta vazia | **PASSOU** — **`PRODUCT_VERSION=1.0.5`**, **`WORKSPACE_CREATED=True`**, **`PORTABLE_WEBVIEW2=True`**, **`APPDATA_NEW_WEBVIEW2_COUNT=0`**, log `[2026-12-08 20:51:20] [INFO] Nexus LARP Launcher v1.0.5 iniciado.` |

## Histórico Anterior — v1.0.4

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test -- --nocapture` (`launcher/src-tauri`) | **43 passed / 0 failed** (`1 ignored` — `live_discord_ipc_handshake_and_set_activity`, zero warnings) — inclui `amd_fsr_frame_generator_in_ini_is_not_overridden_by_xess`, `ultra_40fps_tier_applies_full_relief_booster_and_restores_snapshot`, `doomsday_runtime_and_nexus_booster_emit_expected_env_vars` |
| TypeScript + Vite Build (`v1.0.4`) | `npx tsc --noEmit && npm run build` | **PASSOU** (`exit 0`, `1633` módulos transformados, `8.22s`) |
| Build Standalone `v1.0.4` | `npm run tauri build -- --no-bundle` + `cargo build --release` (`launcher/standalone-exe`) | **PASSOU** — gerado único **`Nexus-LARP-Launcher.exe`** (`8.668.160` bytes · `ProductVersion='1.0.4'`, `SHA256='c7f310ae4078c10613d2e95be0a0fab239b2c0fea293f0cc1e41804b232ccae1'`) |
| Smoke Test Isolado Zero-AppData (`v1.0.4`) | Execução de `dist's/v1.0.4/Nexus-LARP-Launcher.exe --root <tmp>\TestDrive` em pasta vazia | **PASSOU** — **`PRODUCT_VERSION=1.0.4`**, **`WORKSPACE_CREATED=True`**, **`PORTABLE_WEBVIEW2=True`**, **`APPDATA_NEW_WEBVIEW2_COUNT=0`**, log `[2026-12-08 16:01:19] [INFO] Nexus LARP Launcher v1.0.4 iniciado.` |

## Histórico Anterior — v1.0.3

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Auditoria Segurança & Bug Reports (`docs/Doomsday`) | `MpCmdRun.exe -Scan -ScanType 3` + análise de `crashes*.log` e 10 `report*.zip` | **LIMPO** (`DEFENDER_EXIT=0`, zero ameaças); identificados `0x887A0006` (`no list for the copy queue`), `0x887A0005` (`async_compute`/multi-fila), `amdxc64.dll` `0xc0000005` e `dlss` em GPU AMD |
| Backend Rust (`cargo test`) | `cargo test -- --nocapture` (`launcher/src-tauri`) | **42 passed / 0 failed** (`1 ignored` — `live_discord_ipc_handshake_and_set_activity`, zero warnings) — inclui `ultra_40fps_tier_applies_full_relief_booster_and_restores_snapshot`, `detects_doomsday_copy_queue_and_amdxc64_access_violation`, `doomsday_runtime_and_nexus_booster_emit_expected_env_vars` |
| TypeScript + Vite Build (`v1.0.3`) | `npx tsc --noEmit && npm run build` | **PASSOU** (`exit 0`, `1633` módulos transformados, `2.76s`) |
| Build Standalone `v1.0.3` | `npm run tauri build -- --no-bundle` + `cargo build --release` (`launcher/standalone-exe`) | **PASSOU** — gerado único **`Nexus-LARP-Launcher.exe`** (`8.666.624` bytes · `ProductVersion='1.0.3'`, `SHA256='f8fda92d6e265a2f659c1a40a45dcbc6f3383943523b7b6744a22ac61e74634a'`) |
| Smoke Test Isolado Zero-AppData (`v1.0.3`) | Execução de `dist's/v1.0.3/Nexus-LARP-Launcher.exe --root <tmp>\TestDrive` em pasta vazia | **PASSOU** — **`PRODUCT_VERSION=1.0.3`**, **`WORKSPACE_CREATED=True`**, **`PORTABLE_WEBVIEW2=True`**, **`APPDATA_NEW_WEBVIEW2_COUNT=0`**, log `[INFO] Nexus LARP Launcher v1.0.3 iniciado.` gravado dentro da pasta portátil |

## Histórico Anterior — v1.0.2

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test` (`launcher/src-tauri`) | **38 passed / 0 failed** (`1 ignored` — `live_discord_ipc_handshake_and_set_activity` testado separadamente com sucesso em `0.44s`) — inclui `is_larp_game_process_ignores_cli_helpers`, `default_discord_app_id_works_without_custom_assets`, `classifies_larp_amd_release_assets`, `detects_larp_amd_from_changelog_when_build_txt_missing`, `amd_edition_injects_compiler_guard_and_pipeline_hold` |
| Teste ao Vivo Discord IPC (`v1.0.1`/`v1.0.2`) | `cargo test live_discord_ipc_handshake_and_set_activity -- --ignored` | **1 passed / 0 failed** (`0.44s` — conectou no pipe local do Discord com App ID `1445160676522856458` sem erro) |
| TypeScript + Vite Build (`v1.0.2`) | `npx tsc --noEmit && npm run build` | **PASSOU** (`exit 0`, `1631` módulos, `8.16s` no build final) |
| Build Standalone `v1.0.2` | `npm run tauri build -- --no-bundle` + `cargo build --release` (`launcher/standalone-exe`) | **PASSOU** — gerado único **`Nexus-LARP-Launcher.exe`** (`8.595.456` bytes · `ProductVersion='1.0.2'`, `SHA256='5b208c35ded66443ed0eadb04e31186a7d94f66a05b3e4a875e961c283ee3423'`) |
| Smoke Test Isolado Zero-AppData (`v1.0.2`) | Execução de `dist's/v1.0.2/Nexus-LARP-Launcher.exe --root <tmp>\TestDrive` em pasta vazia | **PASSOU** — `SMOKE_PID=37048`, **`PRODUCT_VERSION=1.0.2`**, **`TITLE='Nexus LARP Launcher'`**, **`CLS_ICON=True`**, **`WORKSPACE_CREATED=True`**, **`CFG_LARP_EDITION=''`**, **`APPDATA_NEW_WEBVIEW2_COUNT=0`** |

## 2. Rebuild Limpo — v1.0.1

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test` (`launcher/src-tauri`) | **35 passed / 0 failed** (`0.74s`) + **1 passed** no teste ao vivo `live_discord_ipc_handshake_and_set_activity` |
| TypeScript + Vite Build | `npx tsc --noEmit && npm run build` | **PASSOU** (`exit 0`, `1631` módulos, `2.88s`) |
| Pacote `dist's/v1.0.1/` | `Nexus-LARP-Launcher.exe` + `SHA256SUMS.txt` | **GERADO** (`8.573.440` bytes · SHA-256 `a559e73c79a6398cec6aadbc3a3382a8c730fda8ad2ff5b04dfe098804decfc4`) |
| Smoke Test Isolado Zero-AppData (`v1.0.1`) | Execução de `Nexus-LARP-Launcher.exe --root <tmp>\TestDrive` em pasta vazia | **PASSOU** — `SMOKE_PID=39192`, **`PRODUCT_VERSION=1.0.1`**, **`TITLE='Nexus LARP Launcher'`**, **`CLS_ICON=True`**, **`WORKSPACE_CREATED=True`**, **`APPDATA_NEW_WEBVIEW2_COUNT=0`** |

## Histórico Anterior — v1.0.0-r6

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test` (`launcher/src-tauri`) | **26 passed / 0 failed** (`0.72s`) — inclui `app_data_dir_and_config_respect_nexus_root_env` |
| TypeScript + Vite Build | `npx tsc --noEmit` + `npm run build` | **PASSOU** (`exit 0`, `1631` módulos, `2.70s`, zero erros TS) |
| Build Standalone Zero-AppData | `npm run tauri build -- --no-bundle` + `cargo build --release` (`launcher/standalone-exe`) | **PASSOU** — gerado único **`Nexus-LARP-Launcher.exe`** (`8.502.272` bytes · `ProductName='Nexus LARP Launcher'`, `COMPANY_NAME=''`, ícone `32x32` embutido `True`) |
| Pacote `dist's/v1.0.0-r6/` | Cópia + `SHA256SUMS.txt` | **GERADO** (`Nexus-LARP-Launcher.exe` SHA-256 `a4f05d9dcd6f7ead18331fb838651487ddf7bac73c3c855701b9f4f8de8fbd24`) |
| Smoke Test Isolado Zero-AppData | Execução de `Nexus-LARP-Launcher.exe --root <tmp>\TestDrive` em pasta vazia | **PASSOU** — criou `Nexus-LARP\{larp, data, cache, backups, launcher, launcher\runtime, launcher\config.json, launcher\WebView2-9b7232e0}`, **`APPDATA_NEW_WEBVIEW2_COUNT=0`**, **`SMOKE_PID=19848`**, `RESPONDING=True`, **`TITLE='Nexus LARP Launcher'`**, **`CLS_ICON=True`**, `HKCU_REG_POLLUTED=False` |

## Histórico Anterior — v1.0.0-r5

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test` (`launcher/src-tauri`) | **25 passed / 0 failed** (`0.69s`) |
| TypeScript + Vite Build | `npx tsc --noEmit` + `npm run build` | **PASSOU** (`exit 0`, `1631` módulos, `2.68s`, zero erros TS) |
| Build Standalone Single-EXE | `npm run tauri build -- --no-bundle` + `cargo build --release` (`launcher/standalone-exe`) | **PASSOU** — gerado único **`Nexus-LARP-Launcher.exe`** (`8.476.160` bytes · `ProductName='Nexus LARP Launcher'`, `COMPANY_NAME=''`, ícone `32x32` embutido `True`) |
| Pacote `dist's/v1.0.0-r5/` | Cópia + `SHA256SUMS.txt` | **GERADO** (`Nexus-LARP-Launcher.exe` SHA-256 `545b590f693ee1615a36318a60bc78f9e13d9b0c75c75320148f857e6089fbda`, sem instalador nem DLL solta) |
| Smoke Test Isolado (Pasta Vazia) | Execução de `Nexus-LARP-Launcher.exe` sozinho em `%TEMP%` vazio (zero DLLs ao lado) + Win32 `EnumWindows` / `GetClassLongPtr` | **PASSOU** (`SMOKE_PID=21956`, `RESPONDING=True`, `HWND=4981412`, **`TITLE='Nexus LARP Launcher'`**, **`CLS_ICON=True`**) |

## Histórico Anterior — v1.0.0-r4

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test` (`launcher/src-tauri`) | **25 passed / 0 failed** (`1.27s`) — inclui `fresh_install_into_empty_nexus_larp_dir_works` + todos os testes de mods VRAM, shader cache isolado, updater v1.2.4 e saves |
| TypeScript + Vite Build | `npx tsc --noEmit` + `npm run build` | **PASSOU** (`exit 0`, `1631` módulos, `3.03s`, zero erros TS) |
| Build Tauri 2 Release + NSIS | `npm run tauri build` | **PASSOU** (`2m 35s` release; `nexus-larp-launcher.exe` + NSIS `Nexus LARP Launcher_1.0.0_x64-setup.exe` `6.56 MiB`) |
| Auditoria de Privacidade do Repositório | Varredura regex completa em todo o repo (excluindo `.gitignore`) | **PASSOU (`FULL_REPO_LEAKS=0`)** |
| Pacote `dist's/v1.0.0-r4/` | Cópias + ZIP Portátil + SHA-256 | **GERADO** (`Nexus LARP Launcher_1.0.0_x64-setup.exe` `FB8697...`, `Nexus-LARP-Launcher-v1.0.0-windows-portable.zip` `EB8EC3...`, `nexus-larp-launcher.exe` `AE136D...`, `WebView2Loader.dll` `86545B...`, `SHA256SUMS.txt`) |
| Smoke Test Seguro (`v1.0.0-r4`) | Execução isolada + Win32 `EnumWindows` + `GetClassLongPtr` | **PASSOU** (`SMOKE_PID=41460`, `EXITED=False`, **`TITLE='Nexus LARP Launcher'`**, **`CLS_ICON=True`**) |

## Histórico Anterior — v1.0.0-r3

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test` (`launcher/src-tauri`) | **24 passed / 0 failed** (`1.00s`) — inclui asserções de `safe_kept_mips_mb_for_vram(4096, 8192) == 0`, `card_budget = 5632` + `stream_budget = 1792` em GPU 8 GB, `720p` -> `ultra quality` + nitidez `0.4`, `global_illumination_quality`/`bvh_quality = low`, e Frame Gen `5x`/`6x` |
| TypeScript + Vite Build | `npx tsc --noEmit` + `npm run build` | **PASSOU** (`exit 0`, `1630` módulos, `2.54s`, zero erros TS) |
| Build Tauri 2 Release + NSIS | `npm run tauri build` | **PASSOU** (`2m 34s` release; `nexus-larp-launcher.exe` + NSIS `Nexus LARP Launcher_1.0.0_x64-setup.exe` `6.56 MiB`) |
| Auditoria de Saneamento GitHub | Varredura regex em `launcher/src`, `launcher/src-tauri/src`, `README.md`, `ARCHITECTURE.md` | **PASSOU (`CODE_AND_PUBLIC_DOCS_LEAKS=0`)** |
| Pacote `dist's/v1.0.0-r3/` | Cópias + SHA-256 | **GERADO** (`nexus-larp-launcher.exe` `33FAC1...`, `WebView2Loader.dll` `86545B...`, `Nexus LARP Launcher_1.0.0_x64-setup.exe` `E5E015...`, `SHA256SUMS.txt`) — builds anteriores preservadas intactas |
| Smoke Test Seguro (`v1.0.0-r3`) | Execução isolada + Win32 `EnumWindows` + `GetClassLongPtr` | **PASSOU** (`SMOKE_PID=12360`, `EXITED=False`, **`TITLE='Nexus LARP Launcher'`**, **`CLS_ICON=True`**) |

## Histórico Anterior — v1.0.0-r2

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test` (`launcher/src-tauri`) | **24 passed / 0 failed** (`1.01s`) — inclui `shader_turbo_fast_boot_and_versioned_cache_vault`, `shader_turbo_fast_boot_sets_default_keep_graphics_in_ini`, `quality_fps_mod_preserves_custom_resolution_and_restores_snapshot` (8 GB VRAM safe + 16 GB VRAM full), `full_v124_update_copies_nested_shader_replace_subdirs`, `embedded_game_icon_loads_as_valid_hicon` e `migration_sets_restart_required_when_game_is_running` |
| TypeScript + Vite Build | `npx tsc --noEmit` + `npm run build` | **PASSOU** (`exit 0`, `1630` módulos, `7.10s`, zero erros TS) |
| Build Tauri 2 Release + NSIS | `npm run tauri build` | **PASSOU** (`5m 34s` release; `nexus-larp-launcher.exe` + NSIS `Nexus LARP Launcher_1.0.0_x64-setup.exe` `6.56 MiB`) |
| Auditoria de Saneamento GitHub | Varredura regex em código-fonte (`launcher/src`, `launcher/src-tauri/src`), `README.md` e `ARCHITECTURE.md` | **PASSOU (`0 vazamentos` nos arquivos rastreáveis pelo GitHub; `larp-main/`, `larp-v1.2.3*`, `larp-v1.2.4*`, `dist's/` ignorados via `.gitignore`)** |
| Pacote `dist's/v1.0.0-r2/` | Cópias + SHA-256 | **GERADO** (`nexus-larp-launcher.exe` `35D76F...`, `WebView2Loader.dll` `86545B...`, `Nexus LARP Launcher_1.0.0_x64-setup.exe` `8FE7BC...`, `SHA256SUMS.txt`) — `dist's/v1.0.0-release/` preservada intacta |
| Smoke Test Seguro (`v1.0.0-r2`) | Execução isolada + Win32 `EnumWindows` + `GetClassLongPtr` | **PASSOU** (`SMOKE_PID=35856`, `EXITED=False`, **`TITLE='Nexus LARP Launcher'`**, **`CLS_ICON=True`**) |

## Histórico Anterior — v1.0.0

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test` (`launcher/src-tauri`) | **21 passed / 0 failed** (`0.66s`) — inclui `updater::tests::incremental_update_preserves_dlss_and_data_while_creating_rollback`, `embedded_game_icon_loads_as_valid_hicon`, `quality_fps_mod_preserves_custom_resolution_and_restores_snapshot`, `migration_sets_restart_required_when_game_is_running`, padrão `series-s` e parser `ASAV` |
| TypeScript + Vite Build | `npx tsc --noEmit` + `npm run build` | **PASSOU** (`exit 0`, `1630` módulos, `4.87s`, zero erros TS) |
| Build Tauri 2 Release + NSIS | `npm run tauri build` | **PASSOU** (`4m 00s` release; `nexus-larp-launcher.exe` + NSIS `Nexus LARP Launcher_1.0.0_x64-setup.exe` `6.55 MiB`) |
| Auditoria de Saneamento GitHub | Varredura regex em `launcher/src`, `launcher/src-tauri/src`, `README.md`, `ARCHITECTURE.md` e `docs/` | **PASSOU (`SANITIZATION_CLEAN=True`, 0 vazamentos)** |
| Pacote `dist's/v1.0.0-release/` | Cópias + SHA-256 | **GERADO** (`nexus-larp-launcher.exe`, `WebView2Loader.dll`, `Nexus LARP Launcher_1.0.0_x64-setup.exe`, `SHA256SUMS.txt`) — builds anteriores em `dist's/` preservados |
| Smoke Test Seguro (`v1.0.0`) | Execução direta isolada + Win32 `EnumWindows` + `WM_GETICON` + `GetClassLongPtr` | **PASSOU** (`SMOKE_PID=25012`, `ALIVE=True`, `HWND=3542408`, **`TITLE=Nexus LARP Launcher`**, **`ICON_SMALL=True`**, **`ICON_BIG=True`**, **`CLS_ICON=True`**) |

---

## 2. Itens para Validação Interativa em Gameplay pelo Usuário

- **Injeção visual do ícone `VI` na barra de tarefas da janela do jogo (`WM_SETICON`):** o carregamento do `game-icon.ico` multi-resolução foi validado via `LoadImageW` no teste unitário `embedded_game_icon_loads_as_valid_hicon`; confirme visualmente com sua sessão do jogo ativa.
- **Monitor de atualizações & aplicação sem travamento no próximo release:** na próxima atualização real do LARP, confirme o progresso fluido em segundo plano e o card dedicado na Tela Inicial.
