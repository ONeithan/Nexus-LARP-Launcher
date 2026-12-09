# Arquitetura Técnica — Nexus LARP Launcher v1.0.11

## 1. Visão Geral

O **Nexus LARP Launcher** é um aplicativo desktop independente para Windows baseado em **Tauri 2 + Rust (backend)** e **React 19 + TypeScript + Tailwind CSS v4 (frontend)**, localizado em `launcher/`. Ele gerencia instalações do **LARP**, canais experimentais isolados (`engines\nexus-larp-exp\`) e demais camadas compatíveis via **Nexus Universal Adapter** sem modificar os executáveis originais nem os arquivos proprietários dos jogos.

```text
Nexus LARP Launcher v1.0.11 (Tauri 2)
├── launcher/src/                        Frontend React 19 + TypeScript + Tailwind v4
│   ├── assets/                          gta-vi-hero.jpg + 4 controles oficiais transparentes (8BitDo, Xbox, DualSense, DS4)
│   ├── i18n/                            Suporte bilíngue 100% PT-BR + English (`pt-BR.ts`, `en-US.ts`, `index.tsx` + `scripts/check-i18n.mjs`)
│   ├── components/
│   │   ├── ui/                          ToggleSwitch, SegmentedControl, ChoiceButtons, RangeSlider, StatusBadge, TelemetryChart
│   │   └── TitleBar, Sidebar, Modal, Toast, StorageMigrationModal, WhatsNewModal, FirstRunWizard
│   ├── lib/                             tauri.ts (IPC assíncrono + background-job-progress) + labels.ts (PT-BR / EN)
│   └── pages/                           11 telas + GamePictureMode.tsx (gamepad fullscreen) + RoomMode
└── launcher/src-tauri/src/              Backend Rust (IPC Tauri async + Win32 + XInput + DXGI + PDH + SMBIOS + Filesystem)
    ├── adaptive_streaming.rs            Motor Adaptive Streaming: WDDM DXGI, matemática +77.78%/-43.75%, guarda NVMe >= 100 GB, limiar pager calibrado & LARP_WAIT_SPIN_US opt-in
    ├── atomic.rs                        Escrita atômica, caminhos Unicode, cópia rápida live (copy_dir_snapshot_live), Zip-Slip guard
    ├── config.rs                        Nexus-LARP\launcher\ + monitores (Launcher/Jogo/GamePicture) + always_start_maximized + dismissed_pager_log_signature
    ├── controller.rs                    Win32 XInput (slots 0..3), PnP VID, polling ao vivo e vibração
    ├── effective_settings.rs            Fonte Única de Verdade (EffectiveSettings + Adaptive Streaming + LaunchPreview + modos de execução)
    ├── mods.rs                          Mod Turbo Cache + Mod FPS Boost 30+ + Mod Qualidade & Alto FPS + pacotes .zip + sanitizador
    ├── project_manager.rs               Nexus Project Manager & Universal Adapter + autodescoberta engines\nexus-larp-exp\
    ├── storage_migration.rs             Assistente assíncrono em segundo plano (<PERSISTENT_DATA_DIR> / <PERSISTENT_CACHE_DIR> / <BACKUPS_DIR>)
    ├── hardware.rs                      CPU, SMBIOS Flex Mode, DXGI IDXGIAdapter3 c/ scope_note, PDH VRAM per-PID (>4 GB), PCIe Link, Win32 list_monitors + fallback primário
    ├── larp_install.rs                  Validação de BUILD.txt, SHA-256 de larp.exe, game_scarlett_master.exe e ttdb_graphics.ttpf
    ├── ini.rs                           Leitor/escritor INI preservando comentários, seções e chaves desconhecidas
    ├── graphics_schema.rs               Catálogo completo de opções (settings.ini, menu_style.ini, options.ini, F9/F10)
    ├── saves.rs                         XGameSave + cabeçalho ASAV v2 + hot-backup com jogo aberto
    ├── cache.rs                         Inspeção de caches, blobs por driver, limpeza seletiva e UAC pontual nv-profile
    ├── profiles.rs                      Presets integrados + CRUD/exportação/importação JSON
    ├── updater.rs                       GitHub Releases API (LarpCity NVIDIA/AMD & Fork), verificação SHA-256, staging, rollback e Desinstalar 3 modos
    ├── diagnostics.rs                   FPS Base vs FG, P50/P95/P99/1% low, render interno vs swap chain, play_log_signature, LARP_CARD_TIMES & Failure Intelligence
    └── process.rs                       Spawn fora da GUI, route_game_window_to_monitor_and_focus (foco único sem roubar Pause), WM_SETICON e backup pós-sessão
```

## 2. Princípios de Integridade e Segurança
1. **Zero privilégios globais de Administrador:** Apenas `larp.exe nv-profile` usa `ShellExecuteExW("runas")`.
2. **Fonte Única de Verdade (`effective_settings.rs`):** A resolução efetiva de Console, FPS, Resolução, Upscaling, Frame Gen e Budgets é idêntica em Início, Gráficos, Perfis, Prévia Técnica e Execução real.
3. **Escrita Atômica e Preservação de INI:** Arquivo temporário + `sync_all()` + substituição segura.
4. **Proteção contra Condições de Corrida:** Bloqueio automático de alterações quando `larp.exe` / `game_scarlett_master.exe` está ativo.
5. **Backups Versionados + Política de Retenção:** Nunca sobrescreve saves sem backup prévio verificado e nunca remove dados de origem na migração.
6. **Honestidade Técnica Total:** Nenhuma telemetria estimada, nenhum nome de hardware inventado, nenhum "100% compatível" falso em saves não testados em gameplay.
