# Arquitetura Técnica — Nexus LARP Launcher v1.0.0

## 1. Visão Geral

O **Nexus LARP Launcher** é um aplicativo desktop independente para Windows baseado em **Tauri 2 + Rust (backend)** e **React 19 + TypeScript + Tailwind CSS v4 (frontend)**, localizado em `launcher/`. Ele gerencia instalações do LARP (`<LARP_DIR>`) sem modificar os executáveis do LARP nem os arquivos proprietários do jogo.

```text
Nexus LARP Launcher v1.0.0 (Tauri 2)
├── launcher/src/                        Frontend React 19 + TypeScript + Tailwind v4
│   ├── assets/                          gta-vi-hero.jpg + 4 controles oficiais transparentes (8BitDo, Xbox, DualSense, DS4)
│   ├── i18n/                            Suporte bilíngue completo PT-BR + English (`pt-BR.ts`, `en-US.ts`, `index.tsx`)
│   ├── components/
│   │   ├── ui/                          ToggleSwitch, SegmentedControl, ChoiceButtons, RangeSlider, StatusBadge, TelemetryChart
│   │   └── TitleBar, Sidebar, Modal, Toast, StorageMigrationModal
│   ├── lib/                             tauri.ts (IPC assíncrono + background-job-progress) + labels.ts (PT-BR / EN)
│   └── pages/                           10 telas + RoomMode (Home sem scroll, Gráficos AAA, Controles 4 modelos, Mods & Boost, Perfis, Saves, Cache, Updates, Diagnóstico, Configurações)
└── launcher/src-tauri/src/              Backend Rust (IPC Tauri async + Win32 + XInput + DXGI + Filesystem)
    ├── atomic.rs                        Escrita atômica, caminhos Unicode, cópia rápida live (copy_dir_snapshot_live), Zip-Slip guard
    ├── config.rs                        Nexus-LARP\launcher\ (via NEXUS_LARP_ROOT / fallback AppData) + flags de mods + operations.json
    ├── controller.rs                    Win32 XInput (slots 0..3), PnP VID, polling ao vivo e vibração
    ├── effective_settings.rs            Fonte Única de Verdade (EffectiveSettings + env vars reais de mods + LaunchPreview)
    ├── mods.rs                          Mod Turbo Cache + Mod FPS Boost 30+ + Mod Qualidade & Alto FPS + pacotes .zip
    ├── storage_migration.rs             Assistente assíncrono em segundo plano (<PERSISTENT_DATA_DIR> / <PERSISTENT_CACHE_DIR> / <BACKUPS_DIR>)
    ├── hardware.rs                      CPU, RAM, DXGI VRAM (>4 GB), NVMe/SATA/HDD por unidade, resolução do monitor
    ├── larp_install.rs                  Validação de BUILD.txt, SHA-256 de larp.exe, game_scarlett_master.exe e ttdb_graphics.ttpf
    ├── ini.rs                           Leitor/escritor INI preservando comentários, seções e chaves desconhecidas
    ├── graphics_schema.rs               Catálogo completo de opções (settings.ini, menu_style.ini, options.ini, F9/F10)
    ├── saves.rs                         XGameSave + cabeçalho ASAV v2 (progresso offset 344..348 / slot / GUID) + hot-backup com jogo aberto
    ├── cache.rs                         Inspeção de caches, blobs por driver, limpeza seletiva e UAC pontual nv-profile
    ├── profiles.rs                      6 presets integrados + CRUD/exportação/importação JSON
    ├── updater.rs                       GitHub Releases API, verificação SHA-256, staging temporário, backup e rollback
    ├── diagnostics.rs                   Série temporal real de play.log.err, métricas INFO pipeline/pager, áudio ao vivo, timeline
    └── process.rs                       Execução isolada baseada em EffectiveSettings, dry-run, injetor WM_SETICON e backup pós-sessão
```

## 2. Princípios de Integridade e Segurança
1. **Zero privilégios globais de Administrador:** Apenas `larp.exe nv-profile` usa `ShellExecuteExW("runas")`.
2. **Fonte Única de Verdade (`effective_settings.rs`):** A resolução efetiva de Console, FPS, Resolução, Upscaling, Frame Gen e Budgets é idêntica em Início, Gráficos, Perfis, Prévia Técnica e Execução real.
3. **Escrita Atômica e Preservação de INI:** Arquivo temporário + `sync_all()` + substituição segura.
4. **Proteção contra Condições de Corrida:** Bloqueio automático de alterações quando `larp.exe` / `game_scarlett_master.exe` está ativo.
5. **Backups Versionados + Política de Retenção:** Nunca sobrescreve saves sem backup prévio verificado e nunca remove dados de origem na migração.
6. **Honestidade Técnica Total:** Nenhuma telemetria estimada, nenhum nome de hardware inventado, nenhum "100% compatível" falso em saves não testados em gameplay.
