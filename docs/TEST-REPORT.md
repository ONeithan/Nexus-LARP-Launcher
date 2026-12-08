# Relatório de Testes e Validação — Nexus LARP Launcher (`docs/TEST-REPORT.md`)

**Data:** 2026-12-08  
**Versão testada:** `1.0.1` (Auto-Update, Shader Duality, Discord RPC, RawInput & Anti-Flicker Release)  
**Toolchain:** `rustc 1.100.1` (`stable-x86_64-pc-windows-gnu`), `w64devkit GCC`, `Node v24.18.0`, `npm 11.16.0`

---

## 1. Resumo dos Resultados Executados na v1.0.1

| Suíte / Verificação | Comando / Método | Resultado Real Observado |
|---|---|---|
| Backend Rust (`cargo test`) | `cargo test` (`launcher/src-tauri`) | **33 passed / 0 failed** (`0.74s`) — inclui `end_to_end_local_http_mock_release_downloads_verifies_and_replaces_exe`, `rejects_sha256_mismatch_and_preserves_original_exe`, `shader_cache_duality_hardlinks_valid_blobs_and_rejects_corrupt`, `encodes_and_decodes_discord_ipc_frames`, `builds_valid_playing_and_idle_activity_payloads`, `classifies_raw_hid_gamepads_by_vid_and_path`, `mods::tests::*` (`2560`/`6144`) |
| TypeScript + Vite Build | `npx tsc --noEmit` + `npm run build` | **PASSOU** (`exit 0`, `1631` módulos, `3.00s`, zero erros TS) |
| Build Standalone `v1.0.1` | `npm run tauri build -- --no-bundle` + `cargo build --release` (`launcher/standalone-exe`) | **PASSOU** — gerado único **`Nexus-LARP-Launcher.exe`** (`8.560.128` bytes · `ProductName='Nexus LARP Launcher'`, `ProductVersion='1.0.1'`, `COMPANY_NAME=''`, ícone `32x32` embutido `True`) |
| Pacote `dist's/v1.0.1/` | Cópia + `SHA256SUMS.txt` | **GERADO** (`Nexus-LARP-Launcher.exe` SHA-256 `62fe943b1847c5bec4d13d6a579f2536ce524ef4b9149ef35a4f1d9c43d368da`) |
| Smoke Test Isolado Zero-AppData (`v1.0.1`) | Execução de `Nexus-LARP-Launcher.exe --root <tmp>\TestDrive` em pasta vazia | **PASSOU** — criou `Nexus-LARP\{larp, data, cache, backups, launcher, launcher\runtime, launcher\config.json, launcher\WebView2-0c240695}`, **`APPDATA_NEW_WEBVIEW2_COUNT=0`**, **`CFG_ISOLATE=False`**, **`CFG_AUTO_UPDATE_LAUNCHER=True`**, **`CFG_DISCORD_RPC_ENABLED=True`**, **`SMOKE_PID=16524`**, `RESPONDING=True`, **`HWND=7669672`**, **`TITLE='Nexus LARP Launcher'`**, **`CLS_ICON=True`** |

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
