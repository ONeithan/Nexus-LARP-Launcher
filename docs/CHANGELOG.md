# Changelog — Nexus LARP Launcher

Todas as alterações relevantes deste projeto estão documentadas em ordem cronológica reversa.

## [1.0.11] (Canal Experimental `v1.3.0-exp.1`, Auditoria V1.0.10, Modo Game Picture, Multi-Monitor & 100% `en-US`) - 2026-12-09

### Correções internas do motor (canal experimental isolado `v1.3.0-exp.1`)
- **Toolchain isolada configurada sem alteração global do SO**: `stable-x86_64-pc-windows-msvc 1.100.1`, Microsoft `DXC v1.10.2611`, `LLVM 23.1.7` (`clang-cl`, `lld-link`, `llvm-lib`), `xwin 0.10.0` (Windows SDK `10.0.26100` + MSVC CRT) e `PresentMon 2.6.1 x64`.
- **Build experimental `v1.3.0-exp.1` (`engines\nexus-larp-exp\v1.3.0-exp.1\`)**: compilada a partir do upstream `larpcity/larp main` (`commit 1243a7b09f00129114726d15fea8db49b944b666`), incorporando **PR `#2811` (`038c34ec` — correção de objetos pretos / flickering em mesh shaders NVIDIA)** e correções pós-`v1.3.0` (`#432`, `#3758`, `#3986`, `#3951`, `#4414`, `#4418`, `#4420`, `#4434`, `#4179`, `#3586`), além de `155` artefatos `bin\shader-replace\*` (`86 .dxil`, `64 .views`, `5 .interface`). Instalação `v1.3.0` original preservada intacta e cache invalidado seletivamente por hash BLAKE3 / driver sem tocar em saves.

### Otimizações externas do launcher & Auditoria Técnica (`hardware.rs`, `adaptive_streaming.rs`, `effective_settings.rs`, `diagnostics.rs`, `process.rs`)
- **Telemetria VRAM corrigida**: adicionado `scope_note` em `DxgiMemorySnapshot` esclarecendo o escopo de `IDXGIAdapter3::QueryVideoMemoryInfo` no processo chamador + leitura **PDH `\GPU Process Memory(*)\Local Usage`** para separar `game_process_vram_mb` de `non_game_vram_mb`; alerta da Home agora dispara apenas quando `non_game_vram_mb > 4096 MB` (> 4 GB fora do jogo).
- **Matemática de resolução & Swap Chain vs Render Interno**: corrigida documentação e cálculos (`2560x1440` tem **`+77.78%` pixels** vs `1920x1080`; reduzir para `1080p` corta **`-43.75%`** pixels); adicionado `internal_render_resolution` em `diagnostics.rs`; `auto_clamp_oversized_resolution` agora inicia `false` para não bloquear espelhamento, projetor ou DSR/DLDSR; banner do pager calibrado para não gerar alarme em sessões saudáveis (`2.200` recusas @ `3200 MB`) e desacoplado do clamp de resolução.
- **`LARP_WAIT_SPIN_US` opt-in & Handoff de Foco/Cursor**: mantido em `0` por padrão (`experimental_wait_spin_us: Option<u32>`) até medição A/B; spawn do jogo movido para fora da thread GUI (elimina cursor ocupado prolongado) e posicionamento/foco via `route_game_window_to_monitor_and_focus` (sem roubo contínuo de foco no Pause/Config).

### Interface, Game Picture, Multi-Monitor & 100% `en-US`
- **Seletor Multi-Monitor c/ Fallback Primário (`hardware.rs`, `SettingsPage.tsx`, `lib.rs`, `process.rs`)**: seleção independente de monitor para **Launcher**, **Jogo** e **Game Picture** via `list_monitors` / `resolve_target_monitor`, retornando automaticamente ao monitor primário do Windows se o display salvo estiver desconectado; launcher configurado para iniciar sempre maximizado (`always_start_maximized: true` padrão).
- **Modo Game Picture (`GamePictureMode.tsx`, `TitleBar.tsx`, `App.tsx`)**: interface fullscreen estilo console navegável 100% via gamepad XInput e teclado (`Play`, `Profiles & Mods`, `Engines`, `Displays & Screen`, `Updates`).
- **Home, Mods & `en-US` 100% (`HomePage.tsx`, `ModsPage.tsx`, `WhatsNewModal.tsx`, `check-i18n.mjs`)**: cards de atualização LARP + Launcher agrupados na Home; banner de texturas ocultado/confirmado por assinatura do `play.log`; escopo visual limpo AMD vs NVIDIA em `ModsPage`; tradução completa `pt-BR` ↔ `en-US` verificada automaticamente (`PT_KEYS=27`, `EN_KEYS=27`, `MISSING_IN_EN=0`, `EXTRA_IN_EN=0`, `UNTRANSLATED_TSX_HITS=0`).

### Melhorias comprovadas (por testes automatizados & auditoria de logs)
- Em `play.log` real pós-prólogo (`v1.0.10`), `--stream-budget 3200` reduziu recusas do `larp_gpu::pager` de **`21.871.167`** para **`2.200`** (`288,2 MB` livres no pool).
- Build upstream `v1.3.0-exp.1` aprovou os testes unitários upstream (`user_zero_is_for_nvidia_graphics_stages_only`, `legacy_windows_blobs_are_ignored_and_incomplete_identity_reuses_only_memory`) e compilou limpo (`larp.exe` `18.168.320` bytes, `SHA-256: ac72f575f54c5b3b79d3414ad0eb2c0b3a06a3c5d14ab933ebed22b29d1186bb`).
- Suíte backend Rust (`60 passed; 0 failed; 1 ignored`), `npx tsc --noEmit`, `npm run build` (`1635` módulos), `check-i18n.mjs --strict` e smoke test isolado Zero-AppData (`CONFIG_FILE=config.json`, `PORTABLE_WEBVIEW2=True`, `APPDATA_NEW_WEBVIEW2_COUNT=0`) todos aprovados.

### Funcionalidades experimentais
- Canal local `engines\nexus-larp-exp\v1.3.0-exp.1\` (upstream `main 1243a7b0` + PR `#2811`).
- Controle `LARP_WAIT_SPIN_US` (`0 / 25 / 50`) em *Mods & Boost* / Config (`default = 0`).
- Protocolo e script de matriz comparativa (`docs/BENCHMARK_PROTOCOL_V11.md` + `scripts/run-benchmark-matrix.ps1`).

### Problemas conhecidos & Limitações restantes
- **Meta de 30 FPS base reais em mundo aberto ainda NÃO atingida/validada:** em sessão real `v1.0.10` pós-prólogo (`1920x1080` + `DLSS Preset E`, render `960x544`, FG OFF no cálculo base), o motor ainda operou em **`18.2–23.2 FPS` (`43.1–54.8 ms/frame`, CPU `preparing 8.1–14.7 ms`, GPU `79–82%` busy, `4748–11107` draws/frame)**.
- Alterações internas no algoritmo de retry/eviction de `larp-gpu::pager` e otimização direta do tempo `preparing` de CPU permanecem **pendentes**, dependendo primeiramente da medição A/B real de `v1.3.0-exp.1` vs `v1.3.0` original e capturas `LARP_CARD_TIMES=1` + `PresentMon`.
- A validação A/B controlada in-game (`v1.3.0` original vs `v1.3.0-exp.1` com `2376/2700/3000/3200 MB`, `FG OFF`) ainda precisa ser executada no jogo para comprovar estabilidade, integridade visual e eventual avanço rumo aos 30 FPS base reais.

### Empacotamento `dist's/v1.0.11/`
- **`Nexus-LARP-Launcher.exe`**: `9.017.344` bytes · `SHA-256: f5ac69404b04b3baa8995121d2380d9868d0131db39640c3bfdf5475b01daff3` · `FileVersion/ProductVersion: 1.0.11` + `SHA256SUMS.txt`.

## [1.0.10] (Nexus Adaptive Streaming, Nexus Project Manager, Hardware Intelligence & Failure Forensics) - 2026-12-09

### Adicionado / Corrigido
- **Nexus Adaptive Streaming & Perfis RAM/VRAM/NVMe (`adaptive_streaming.rs`, `config.rs`, `effective_settings.rs`, `mods.rs`, `ModsPage.tsx`, `HomePage.tsx`)**: cálculo dinâmico de `--stream-budget` (`3000–3200 MB` em 8 GB c/ WDDM saudável, `2700 MB` sob pressão, `auto` em `>= 10 GB`), `auto_clamp_oversized_resolution` (`LARP_RESOLUTION` alinhado ao monitor para evitar super-sampling `1440p > 1080p`), guarda NVMe preservando `>= 100 GB` livres (`LARP_DSTORAGE_CACHE_GB`), 3 modos (`original`, `nexus_optimized`, `nexus_research`), 6 perfis de memória (`original`, `balanced`, `high_capacity`, `texture_integrity`, `max_native_perf`, `adaptive_x3d`), flags opcionais `LARP_CARD_TIMES=1` / `LARP_D3D12_DEBUG=1` e alerta 1-clique na **Home**.
- **Hardware Intelligence (`hardware.rs`)**: `query_dxgi_memory_snapshot` (`IDXGIAdapter3`), `analyze_memory_topology` (SMBIOS Flex Mode assimétrico), `detect_pcie_link_nvidia`, `auto_respawns_note` para `nvidia overlay.exe` e contagem precisa em `close_allowlisted_background_apps` após `taskkill`.
- **Failure Intelligence (`diagnostics.rs`, `DiagnosticsPage.tsx`)**: separação estrita FPS Base vs FPS Apresentado c/ FG, P50/P95/P99/1% low, `fg_requested` vs `fg_effective`, parser `LARP_CARD_TIMES`, achados `pager-saturation-critical` / `resolution-overshoot-monitor` / `fg-mismatch-warning` / `card-times-bottleneck` e tabela `correlate_failure_incidents`.
- **Nexus Project Manager (`project_manager.rs`, `commands.rs`, `lib.rs`, `ProjectsPage.tsx`, `Sidebar.tsx`, `App.tsx`)**: descoberta via URL (GitHub/GitLab/Codeberg/Release) ou diretório local, classificação por inspeção binária real (`native_larp`/`adapted`/`independent`/`unknown`), múltiplas versões em `engines/<id>/<tag>/`, verificação SHA-256 + proteção Zip-Slip, rollback e import/export de manifests JSON declarativos.
- **Documentação Técnica**: criados [`docs/FAILURE_INTELLIGENCE.md`](FAILURE_INTELLIGENCE.md), [`docs/RENDERING_INTEGRITY.md`](RENDERING_INTEGRITY.md), [`docs/ENGINE_CAPABILITIES.md`](ENGINE_CAPABILITIES.md) e [`07_v1.0.10-adaptive-streaming-project-manager-forensics.md`](planejamentos/Ajustes%20Rapidos/07_v1.0.10-adaptive-streaming-project-manager-forensics.md).
- **Empacotamento `dist's/v1.0.10/`**: `Nexus-LARP-Launcher.exe` (`8.971.776` bytes · SHA-256 `b37861cb6804e98567750015b734fdc0c569a53ac0fc3ad65a087b2cc327d91b`) + `SHA256SUMS.txt`.

## [1.0.9] (Correção `object_detail_distance`, Preset DLSS E/K/M, Liberador de VRAM em 2º Plano, Desinstalar LARP, Inspetor Real & Fix Cache/Mods UI) - 2026-12-09

### Adicionado / Corrigido
- **Mais FPS Real (`mods.rs`, `effective_settings.rs`, `config.rs`)**: substituído `"0.85"` inválido em `object_detail_distance` por `"0.75"` (`high_fps`) e `"0.5"` (`ultra_40fps`) + migração automática em `sanitize_legacy_preset_artifacts`; adicionado campo `dlss_preset` e `effective_dlss_preset()` aplicando **`LARP_DLSS_PRESET=E`** automaticamente em GPUs `<= 8.5 GB` nos modos `high_fps`/`ultra_40fps` (ou seleção manual `E`/`K`/`M`) com seletor em `ModsPage.tsx`.
- **Monitor & Liberador de VRAM em 2º Plano (`hardware.rs`, `commands.rs`, `lib.rs`, `ModsPage.tsx`, `HomePage.tsx`)**: implementados `inspect_background_vram` (`nvidia-smi` + `sysinfo`) e `close_allowlisted_background_apps` (allowlist restrita a apps pesados de GPU/VRAM, nunca sistema/launcher/jogo) + UI interativa em **Mods** e aviso rápido na **Home**.
- **Desinstalar / Instalação Limpa do LARP (`updater.rs`, `commands.rs`, `lib.rs`, `UpdatesPage.tsx`)**: adicionado `uninstall_larp_at` nos modos `binaries_only`, `binaries_and_cache` e `full_reset`, sempre criando backup prévio `pre-uninstall` e mantendo `storage/` intacto, exposto em modal próprio na tela de **Atualizações**.
- **Inspetor Cruzado & UI (`GraphicsPage.tsx`, `StatusBadge.tsx`, `CachePage.tsx`, `ModsPage.tsx`)**: `computeDynamicImpact` cruza o valor selecionado com a VRAM da GPU e telemetria do último `play.log`; `StatusBadge` ganha `whitespace-nowrap shrink-0` corrigindo `1024 MiB ativo`; removidos asteriscos/crases literais em `CachePage` e `ModsPage`.
- **Empacotamento `dist's/v1.0.9/`**: `Nexus-LARP-Launcher.exe` (`8.768.000` bytes · SHA-256 `1223cb72ada9b53b3e5ba93a1c6613a0f808d3921565036d789c9fe195876d8e`) + `SHA256SUMS.txt`.

## [1.0.8] (Escudo Anti-2FPS 8 GB VRAM, 3 Canais Separados em Atualizações, Fix Loop do Wizard Inicial & Splash Dinâmico) - 2026-12-09

### Adicionado / Corrigido
- **Escudo Anti-2FPS em GPUs `<= 8.5 GB` (`effective_settings.rs`, `mods.rs`, `commands.rs`, `ModsPage.tsx`)**: `safe_kept_mips_mb_for_vram` agora fixa `LARP_KEPT_MIPS_MB=128` em `<= 8.5 GB` (~`170 MB` livres sem desligar o cache de mipmaps); `safe_texture_detail_for_quality_mod` e `ultra_40fps` aplicam `"2 levels down"` quando Frame Gen `3×`–`6×` é selecionado em `<= 8.5 GB`; adicionado `bvh_quality=low` a `QUALITY_FPS_TIER_QUALITY_UNTESTED`; `sanitize_legacy_preset_artifacts` desativa `doomsday_safe_queues` (`LARP_ONE_QUEUE=1`) em GPUs NVIDIA e ajusta presets `v1.0.7` ativos; `ModsPage.tsx` exibe aviso explícito em `4×`–`6×` no hardware de 8 GB VRAM.
- **3 Canais Separados em Atualizações (`updater.rs`, `config.rs`, `commands.rs`, `UpdatesPage.tsx`, `FirstRunWizard.tsx`, `HomePage.tsx`, `types/api.ts`, `lib/tauri.ts`)**: separação entre **`LarpCity (NVIDIA)`** (`larpcity/larp`), **`LarpCity (AMD Oficial)`** (`larpcity/larp` apenas releases AMD) e **`Fork larp-amd (iceboerg00)`** (`iceboerg00/larp-amd`) com caches individuais em disco (`github-releases-cache-{nvidia,amd,amd-fork}.json`) e badge de origem por release.
- **Fix do Loop de Configuração Inicial & Splash Dinâmico (`config.rs`, `commands.rs`, `App.tsx`, `FirstRunWizard.tsx`, `WhatsNewModal.tsx`, `Sidebar.tsx`, `TitleBar.tsx`, `SettingsPage.tsx`)**: adicionado campo persistido `initial_setup_completed` (com auto-migração em `load_config`), espelhamento de `config.json` + escrita de `HKCU\Software\NexusLARPLauncher\WorkspaceRoot` em `setup_nexus_workspace_cmd`, proteção contra reset de etapa via `prevOpenRef` em `FirstRunWizard.tsx` e substituição do texto fixo `v1.0.5` em `App.tsx:434` por `CURRENT_LAUNCHER_VERSION` (`1.0.8`).
- **Empacotamento `dist's/v1.0.8/`**: `Nexus-LARP-Launcher.exe` (`8.723.456` bytes · SHA-256 `234b9d0195153201dc327c9d67d224654a6a5ba8fc27aa9d38a11678ae26d777`, contendo `nexus-larp-launcher.exe` + `WebView2Loader.dll` no `payload.zip`) + `SHA256SUMS.txt`.

## [1.0.7] (Pronto p/ LARP `v1.3.0` NVIDIA & AMD, Remoção Doomsday, Cache GitHub Zero-403, Confirmação Update, Discord 2 Estados & Pause Seguro) - 2026-12-08

### Adicionado / Corrigido
- **Suporte `larpcity/larp` (`v1.3.0` NVIDIA & AMD) + Cache GitHub Zero-403 (`updater.rs`, `launcher_updater.rs`, `commands.rs`, `UpdatesPage.tsx`, `App.tsx`)**: `RELEASES_API` atualizado para `larpcity/larp`; novo parser SHA-256 suportando formato texto plano `v1.3.0+`; canal AMD exibindo builds oficiais `v1.3.0-amd` junto ao fork `iceboerg00/larp-amd`; cache em disco de 30 min + `If-None-Match` ETag + fallback silencioso em `403`/`429` e monitoramento espaçado para 60 min (sem polling em foco).
- **Remoção da UI Doomsday & Booster LARP `v1.3.0+` (`config.rs`, `effective_settings.rs`, `HomePage.tsx`, `ModsPage.tsx`, `TitleBar.tsx`)**: removidos switcher, banners e importador Doomsday; `effective_runtime_engine` fixado em `"larp"`; Booster passa a injetar `LARP_OPT_SKIP_UNTOUCHED_LISTS=1`, `LARP_DSTORAGE_CACHE_GB=4/8` (`16+`/`24+ GB RAM`) e `LARP_ONE_QUEUE=1` opt-in.
- **Pause Seguro (`40+ FPS`), Limpeza `profiles.json` & Aviso Series X (`mods.rs`, `profiles.rs`, `ProfilesPage.tsx`)**: removidas chaves `When::Reset` + `motion_blur` do tier `ultra_40fps`; `sanitize_builtin_profiles_list` corrige perfis embutidos antigos (`card_budget=6144`, `stream_budget=2000/2560`) dentro do `profiles.json`, ajusta `desempenho-maximo` para `1664x936` + `Balanced` + `default`, e exibe alerta de VRAM em perfis Series X para GPUs `<= 8.5 GB`.
- **Confirmação Obrigatória de Auto-Update & Discord 2 Estados (`App.tsx`, `SettingsPage.tsx`, `discord_rpc.rs`)**: modal perguntando antes de baixar/reiniciar o launcher; Discord diferencia `"No Nexus LARP Launcher v1.0.7 (Launcher aberto)"` de `"Jogando Grand Theft Auto VI"`.
- **Empacotamento `dist's/v1.0.7/`**: `Nexus-LARP-Launcher.exe` (`8.718.848` bytes · SHA-256 `9c43bcf27cd6895f5e615b70dd69a87b7cfe01a353245f58609d192da5da6d29`) + `SHA256SUMS.txt`.

## [1.0.6] (Fim Definitivo de Texturas & Luz/Sombra Piscando: Sem `--card-budget 6144`, Sem `LARP_KEPT_MIPS_MB=0` & Auto-Limpeza na Abertura) - 2026-12-08

### Adicionado / Corrigido
- **Correção Raiz de Texturas Piscando (`mods.rs`, `effective_settings.rs`, `profiles.rs`, `ModsPage.tsx`)**: `safe_card_budget_for_vram` agora retorna `None` e remove `card_budget = 6144` (que acionava `auto_stream_budget = 6144/3 = 2048 MB` em `larp-gpu/src/pager.rs` causando milhares de recusas); `safe_kept_mips_mb_for_vram` agora retorna `Option<u32>` (`None` em GPUs `<= 8.5 GB` para manter o cache adaptativo nativo `(target/24)` de `mips.rs` em vez de forçar `LARP_KEPT_MIPS_MB=0`); perfis `qualidade-series-s` e `estabilidade` limpos de `card_budget` forçado.
- **Correção Raiz de Iluminação/Sombras & Auto-Limpeza (`mods.rs`, `commands.rs`)**: removidas as 5 chaves centrais `[untested]` de iluminação/GI/sombras/reflexos dos presets (`global_illumination_quality`, `lighting_quality`, `directional_shadow_quality`, `local_shadow_quality`, `reflection_quality`), removida chave inválida `grass_quality` (substituída por `grass_lod`), removidos `bvh_quality=medium`/`volumetrics_quality=medium` do tier `quality`, e adicionada `sanitize_legacy_preset_artifacts` em `init_app_state()` para higienizar INIs e snapshots antigos da `v1.0.4`/`v1.0.5` automaticamente.
- **Empacotamento `dist's/v1.0.6/`**: `Nexus-LARP-Launcher.exe` (`8.676.352` bytes · SHA-256 `5cc942d7ee8e95b7db57bb4873b895373e0c9f2499cd8a35d00ea2d73fb35e76`) + `SHA256SUMS.txt`.

## [1.0.5] (Zero Flicker: `stream_budget = default`, Remoção de Flags/Chaves Instáveis, Import Doomsday na Home & `doomsday.exe nvprofile`) - 2026-12-08

### Adicionado / Corrigido
- **Correção Zero-Flicker de Texturas, Sombras e Tela (`effective_settings.rs`, `mods.rs`)**: removidas `LARP_COPY_MEMO`, `LARP_QUAD_PREWARM`, `LARP_WAIT_SPIN_US`, `LARP_PIPELINE_WAIT_MS` e `LARP_NO_TEARING` do Booster LARP mantendo apenas `LARP_AUDIO_LOCK=1`, `LARP_OPT_RELEASE_HELD=1`, `LARP_CORES=fast`, `LARP_DSP_REVERB=0`, `LARP_XMA_PRIORITY=1`, `LARP_HELPER_PRIORITY=1`, `LARP_DSTORAGE_STAGING_MB=64`; `safe_stream_budget_for_vram` e `ultra_40fps` restauram `stream_budget = "default"` em GPUs `>= 7.5 GB` (`texture_detail = "1 level down"` em 8 GB), removem as 7 chaves `[untested]` instáveis (`vrs_enabled`, `small_cull_threshold`, `async_compute_enabled`, `world_height_shadow_quality`, `shadow_alpha_*`, `shadow_soft_shadows`) dos presets e as resetam para `"default"`.
- **Doomsday 1-Clique na Home & `nvprofile` (`HomePage.tsx`, `ModsPage.tsx`, `cache.rs`)**: banner inline acima de `JOGAR` para importar pasta/`.zip` do Doomsday quando selecionado na Home sem instalação prévia; `cache.rs` suporta `doomsday.exe nvprofile` ao inspecionar/aplicar Shader Heap.
- **Empacotamento `dist's/v1.0.5/`**: `Nexus-LARP-Launcher.exe` (`8.668.672` bytes · SHA-256 `415b078acf19c595f636c0f301f99606f5c676d700a73df33ffb76c58583f70f`) + `SHA256SUMS.txt`.

## [1.0.4] (Fix 8 GB VRAM Spill 30–45+ FPS, Flags `v1.2.6-rc.2` / `larp-amd 4.6.1`, Doomsday NVIDIA Paralelo & Fix FSR/XeSS AMD) - 2026-12-08

### Adicionado / Corrigido
- **Fix Gargalo 8 GB VRAM em `Ultra 40+ FPS` (`mods.rs`, `HomePage.tsx`, `CachePage.tsx`)**: para GPUs `<= 8.5 GB`, `toggle_quality_fps_boost_mod_at` (`ultra_40fps`) passa a aplicar `texture_detail = "2 levels down"` e `stream_budget = "2048"` (`ms_doc` + `options.ini`), enquanto a Home envia `fgMode = 'off'` inicial em `<= 8.5 GB` para zerar o spill de VRAM para RAM compartilhada via PCIe (`1073 MB -> ~0 MB`). `CachePage.tsx` e chip da Home atualizados destacando `1024 MiB` como ideal oficial para 8 GB (`2048 MiB` para `>= 10 GB`).
- **Flags `v1.2.6-rc.2` / `larp-amd 4.6.1` & Defaults Doomsday NVIDIA (`effective_settings.rs`, `config.rs`, `ModsPage.tsx`)**: `LARP_WAIT_SPIN_US` ajustado para `"50"`, adicionados `LARP_PIPELINE_WAIT_MS="8"`, `LARP_DSP_REVERB="0"` e `LARP_NO_TEARING="1"`; `doomsday_audio_fix` e `doomsday_safe_queues` tornam-se opt-in (`false` por padrão) preservando paralelismo multi-fila e threads de gravação em NVIDIA enquanto AMD RDNA mantém proteção automática (`DOOMSDAY_ONE_QUEUE=1` + `DOOMSDAY_COPIES_ON_GRAPHICS=1`).
- **Correção AMD FSR vs XeSS (`Az0uss`) & `save_graphics_settings` (`effective_settings.rs`, `commands.rs`, `config.rs`)**: `amd_fg_backend` padrão alterado para `"fsr"`, `effective_settings.rs` respeita explicitamente `frame_generator = fsr` / `off` no `settings.ini` sem cair em `xess`, e `save_graphics_settings` escreve `options.ini` no `active_runtime_dir` sincronizando `amd_fg_backend`.
- **Empacotamento `dist's/v1.0.4/`**: `Nexus-LARP-Launcher.exe` (`8.668.160` bytes · SHA-256 `c7f310ae4078c10613d2e95be0a0fab239b2c0fea293f0cc1e41804b232ccae1`) + `SHA256SUMS.txt`.

## [1.0.3] (4 Runtimes, Modo Ultra 40+ FPS, Escudo Anti-Crash Bug Reports, Tradução EN 100% & "O que há de novo") - 2026-12-08

### Adicionado / Corrigido
- **4 Runtimes Unificados (`config.rs`, `larp_install.rs`, `process.rs`, `updater.rs`, `commands.rs`, `lib.rs`)**: suporte completo a **`LARP (NVIDIA + AMD)`** e **`Doomsday (NVIDIA + AMD)`** com `resolve_runtime_exe` (`doomsday.exe`/`larp.exe`), fallback multi-nível de versão, importação segura `import_doomsday_package` e `run_doomsday_compile_pipelines`.
- **Modo `Ultra 40+ FPS` & Nexus Turbo Booster Verificado (`mods.rs`, `effective_settings.rs`, `hardware.rs`, `ModsPage.tsx`, `HomePage.tsx`)**: tier `ultra_40fps` aliviando 36+ chaves pesadas (`async_compute_enabled=off`, `motion_blur=off`, RT, sombras, água, volumetria) com snapshot reversível e `active_runtime_dir`; Booster verificado nos binários (`LARP_CORES=fast`, `LARP_COPY_MEMO=1`, `LARP_QUAD_PREWARM=1`, `LARP_WAIT_SPIN_US=150`, `LARP_AUDIO_LOCK=1`, `DOOMSDAY_CORES=fast`, `DOOMSDAY_FEED_MERGE=1`, `DOOMSDAY_SEND_ONCE=1`, `DOOMSDAY_WC_KEEP_MB`, `DOOMSDAY_DSTORAGE_CACHE_GB=8`, `DOOMSDAY_STREAMLINE_DIR`), além do **Escudo de Filas Seguras (`doomsday_safe_queues`: `DOOMSDAY_COPIES_ON_GRAPHICS=1` + `DOOMSDAY_ONE_QUEUE=1`)**, redirecionamento `dlss -> fsr` em GPU AMD e fix de áudio (`DOOMSDAY_RECORD_SIDE=off`).
- **Diagnóstico & Correções UI/EN (`diagnostics.rs`, `graphicsI18n.ts`, `GraphicsPage.tsx`, `DiagnosticsPage.tsx`, `ControlsPage.tsx`, `ProfilesPage.tsx`, `SavesPage.tsx`, `CachePage.tsx`, `UpdatesPage.tsx`, `TitleBar.tsx`, `WhatsNewModal.tsx`, `profiles.rs`)**: detecção de `no list for the copy queue` (`doomsday-copy-queue-hang`) e `amdxc64.dll` `0xc0000005` case-insensitive (`amdxc64-access-violation`), tradução 100% EN, Anti-Lag 2 / XeSS Frame Gen / Motion Blur / Ray Tracing em lote, listagem imediata de releases `larp-amd`, botão live `"Verificar novamente"`, perfis separados por console (`Series S` vs `Series X`) e modal **"O que há de novo"**.
- **Empacotamento `dist's/v1.0.3/`**: `Nexus-LARP-Launcher.exe` (`8.666.624` bytes · SHA-256 `f8fda92d6e265a2f659c1a40a45dcbc6f3383943523b7b6744a22ac61e74634a`) + `SHA256SUMS.txt`.

## [1.0.2] (`iceboerg00/larp-amd`, Switcher `NVIDIA | AMD` & Otimizações Radeon) - 2026-12-08

### Adicionado / Corrigido
- **Suporte Dual NVIDIA / `iceboerg00/larp-amd` (`updater.rs`, `larp_install.rs`, `config.rs`, `commands.rs`)**: novo `LARP_AMD_RELEASES_API`, `classify_asset_for_edition`, `find_larp_source_root` para diretórios aninhados (`larp-amd-*`), cópia de `xess/`, remoção de `BUILD.txt` obsoleto em instalações completas sem `BUILD.txt`, detecção fallback de versão por `.nexus-larp-release.json`/`CHANGELOG.md`/`README.md` e tratamento amigável de HTTP 403 rate-limit.
- **Flags & Pré-carregamento AMD (`effective_settings.rs`, `mods.rs`, `commands.rs`)**: `switch_larp_edition_cmd` altera `larp_edition` e pré-configura `[picture] upscaler`/`frame_generator` (`fsr` vs `dlss`), injeta `LARP_COMPILER_GUARD`, `LARP_PIPELINE_HOLD=drawn`, `LARP_XESS_PATH` + `LARP_XESS_FG`, `LARP_FRAME_GENERATOR=fsr` e `LARP_ANTILAG2=1`, mantendo os mods `FPS Boost` e `Qualidade + Alto FPS` compatíveis com FSR/XeSS em AMD.
- **UI `NVIDIA | AMD` (`HomePage.tsx`, `UpdatesPage.tsx`, `ModsPage.tsx`, `FirstRunWizard.tsx`, `App.tsx`)**: switcher na Tela Inicial, Assistente Inicial e Atualizações + painel de otimizações AMD Radeon em `ModsPage`.
- **Empacotamento `dist's/v1.0.2/`**: `Nexus-LARP-Launcher.exe` (`8.595.456` bytes · SHA-256 `5b208c35ded66443ed0eadb04e31186a7d94f66a05b3e4a875e961c283ee3423`) + `SHA256SUMS.txt`.

## [1.0.1] (Rebuild Limpo — Correções `Stop Session`, `JOGAR`, Discord RPC + Recursos v1.0.1) - 2026-12-08

### Adicionado / Corrigido
- **Correção Falso `"Stop Session"` (`process.rs`, `larp_install.rs`)**: `is_larp_game_process` filtra subprocessos CLI (`config`, `nv-profile`, `zip-logs`, `--version`) e cache de 60s em `query_larp_config_cli`.
- **Recuperação de `game_dir` & Banner `JOGAR` (`config.rs`, `commands.rs`, `HomePage.tsx`)**: `recover_game_dir_from_larp_dir` restaura `game_dir` de `game-dir.txt`, exibe alerta explícito quando falta pasta e corrige truncamento `FPS ...`.
- **Discord Rich Presence Out-of-the-Box (`discord_rpc.rs`, `HomePage.tsx`, `SettingsPage.tsx`)**: `DEFAULT_DISCORD_APP_ID = "1445160676522856458"` funcionando imediatamente sem configuração manual, validação real de `"evt": "ERROR"` em `send_and_drain()` e remoção do popup obrigatório na Home.
- **Auto-Atualizador do Launcher (`launcher_updater.rs`)**: consulta `ONeithan/Nexus-LARP-Launcher/releases/latest`, baixa e valida `PE/MZ` + `SHA-256`, substitui `Nexus-LARP-Launcher.exe` via `.new`/`.bak` atômico e reinicia automaticamente (configurável em `auto_update_launcher`).
- **Dualidade de Shaders (`cache.rs`, `config.rs`, `process.rs`)**: pool compartilhado por padrão (`mod_shader_isolate_cache_by_version = false`) + unificação/semeadura via NTFS hardlink (`sync_shader_cache_duality`, `seed_versioned_cache_from_pool`).
- **Correção Controle Desconectado (`controller.rs`, `Cargo.toml`)**: enumeração direta Win32 `GetRawInputDeviceList` (`Win32_UI_Input`) + XInput `0..3` + rechecagem antes do lançamento.
- **Correção Anti-Flicker de Texturas (`mods.rs`) & Flags `v1.2.6-rc.1`**: `safe_stream_budget_for_vram` ajustado para `2560 MB` (`<= 8.5 GB`) e `safe_card_budget_for_vram` para `6144 MB`; adicionados toggles `LARP_TRAINER` e `LARP_HDR`.
- **Empacotamento `dist's/v1.0.1/`**: `Nexus-LARP-Launcher.exe` (`8.573.440` bytes · SHA-256 `a559e73c79a6398cec6aadbc3a3382a8c730fda8ad2ff5b04dfe098804decfc4`) + `SHA256SUMS.txt`.

## [1.0.0-r6] (Zero-AppData & Criação Imediata de `Nexus-LARP`) - 2026-12-08

### Adicionado / Alterado
- **Seletor Inicial Nativo & Zero-AppData (`launcher/standalone-exe/` + `config.rs`)**: substituída a dependência `dirs` por API nativa Win32 COM (`IFileOpenDialog` `FOS_PICKFOLDERS`) + Registro (`HKCU\Software\NexusLARPLauncher\WorkspaceRoot`) e detecção portátil por diretório. Na primeira execução, pergunta onde criar `Nexus-LARP`, estrutura `{larp, data, cache, backups, launcher}` e inicia `nexus-larp-launcher.exe` com `NEXUS_LARP_ROOT` e `NEXUS_LAUNCHER_DATA_DIR`.
- **Assistente Simplificado (`App.tsx`, `FirstRunWizard.tsx`, `SettingsPage.tsx`)**: detecta `Nexus-LARP\larp` já pré-criado e foca a etapa inicial na escolha da pasta do jogo + download do LARP.
- **Empacotamento `dist's/v1.0.0-r6/`**: **`Nexus-LARP-Launcher.exe`** (`8.502.272` bytes · SHA-256 `a4f05d9dcd6f7ead18331fb838651487ddf7bac73c3c855701b9f4f8de8fbd24`) e **`SHA256SUMS.txt`**.

## [1.0.0-r5] (Executável Único Standalone & Limpeza de Marca) - 2026-12-08

### Adicionado / Alterado
- **Executável Único Standalone (`launcher/standalone-exe/` + `launcher/scripts/build-standalone.ps1`)**: empacotador nativo Rust Windows (`#![windows_subsystem = "windows"]`, ícone **`N`** e `VERSIONINFO` via `windres`) que gera um único **`Nexus-LARP-Launcher.exe`** (`8.476.160` bytes) contendo o binário Tauri e `WebView2Loader.dll` comprimidos, extraindo em `%LOCALAPPDATA%\NexusLARPLauncher\runtime\<hash>\` de forma atômica sem exigir instalador nem DLL solta ao lado.
- **Remoção total de marca/empresa secundária**: atualizado `config.rs` (`%LOCALAPPDATA%\NexusLARPLauncher`), `process.rs` (`NexusLARPLauncher.GameSession`), `Sidebar.tsx` (`Nexus LARP`), `SettingsPage.tsx`, `Cargo.toml`, `LICENSE`, `README.md`, `ARCHITECTURE.md` e documentos em `docs/`.
- **Higiene Git (`.gitignore`)**: ignorados `**/.cargo/config.toml`, `launcher/standalone-exe/target/` e `launcher/standalone-exe/payload.zip`.
- **Empacotamento `dist's/v1.0.0-r5/`**: **`Nexus-LARP-Launcher.exe`** (`8.476.160` bytes) e **`SHA256SUMS.txt`**.

## [1.0.0-r4] (Public GitHub Release Final) - 2026-12-08

### Adicionado / Corrigido
- **Assistente `Nexus-LARP` & Instalação Limpa (`FirstRunWizard.tsx`, `commands.rs`, `updater.rs`)**: criado `setup_nexus_workspace_cmd` gerando `Nexus-LARP/{larp,data,cache,backups}`, fluxo guiado de primeira execução e suporte em `apply_prepared_update_with_progress` para instalar um pacote `FULL` em pasta vazia (`larp/`) sem exigência de instalação anterior.
- **Filtro "Mostrar AMD/Linux" (`UpdatesPage.tsx`, `version.ts`)**: adicionado `compareBaseSemver` e inclusão automática de pré-lançamentos com builds AMD/Linux quando o botão está ativo.
- **Ícone `N` Corrigido (`launcher/src-tauri/icons/`)**: regenerados `icon.ico` e PNGs multi-resolução com o monograma **`N`** corrigido.
- **Screenshots & Documentação GitHub (`docs/screenshots/`, `README.md`, `.gitignore`)**: adicionadas 10 capturas reais de tela no `README.md`, seção clara para jogadores (Instalador vs ZIP portátil), guia recolhível para desenvolvedores e `docs/REGRAS.md` adicionado ao `.gitignore` (`FULL_REPO_LEAKS=0`).
- **Empacotamento `dist's/v1.0.0-r4/`**: `Nexus LARP Launcher_1.0.0_x64-setup.exe`, `Nexus-LARP-Launcher-v1.0.0-windows-portable.zip`, `nexus-larp-launcher.exe`, `WebView2Loader.dll` e `SHA256SUMS.txt`.

## [1.0.0-r3] (Public GitHub Release Update) - 2026-12-07

### Adicionado / Corrigido
- **Escudo Anti-Queda 2–3 FPS para GPUs `<= 8.5 GB` (`effective_settings.rs`, `mods.rs`, `ModsPage.tsx`)**: identificado via `play.log.err` e `mips.rs`/`cardmem.rs`/`pager.rs` que `LARP_KEPT_MIPS_MB` aloca **VRAM** da GPU (não RAM) e que cenas com minigames ultrapassavam o teto WDDM (~6456 MB), travando a GPU em ~2 FPS por eviction permanente. Agora o launcher trava `LARP_KEPT_MIPS_MB=0` e aplica `card_budget=5632` (`--card-budget 5632`) + `stream_budget=1792` (`--stream-budget 1792`) + `texture_detail=1 level down` com FG em GPUs `<= 8.5 GB` (mantendo snapshot reversível ao desativar).
- **Escala DLSS e Nitidez Válida por Resolução (`mods.rs`)**: substituído `upscaler_sharpening = 0.25` (fora do enum aceito pelo LARP) por `0.4` em `1280x720` e `0.3` nas demais resoluções; em `720p`, `Mod Qualidade + Alto FPS` agora seleciona `upscaler_mode = ultra quality` (`quality`) ou `quality` (`high_fps`) para evitar subamostragem a ~480p.
- **Alívio Adicional de GPU/RT em `Alto FPS Real` & FG `5×`/`6×` (`mods.rs`, `ModsPage.tsx`)**: incluídas chaves `[untested]` de iluminação global/BVH/sombras/reflexos/volumetria no snapshot e preset `high_fps`, além de suporte a `5×` e `6×` no seletor de Frame Generation.
- **Empacotamento `dist's/v1.0.0-r3/`**: `nexus-larp-launcher.exe`, `WebView2Loader.dll`, `Nexus LARP Launcher_1.0.0_x64-setup.exe` e `SHA256SUMS.txt` (mantendo `v1.0.0-r2` e `v1.0.0-release` intactas).

## [1.0.0-r2] (Public GitHub Release Update) - 2026-12-07

### Adicionado
- **Cofre de Cache de Shaders por Versão do LARP (`effective_settings.rs`, `config.rs`, `ModsPage.tsx`)**: nova função `resolve_versioned_cache_dir` com marcador `.nexus-cache-version.txt`, mantendo o cache original intacto para a versão proprietária e isolando builds novas em `<cache>/versions/<versao>` (ativado por padrão via `mod_shader_isolate_cache_by_version`).
- **Proteção VRAM para GPUs `<= 8.5 GB` (`hardware.rs`, `mods.rs`)**: novo detector rápido DXGI `detect_gpu_vram_mb()`, `safe_stream_budget_for_vram` (`default` em `<= 8.5 GB`, `3072` em `>= 10 GB`) e `safe_texture_detail_for_quality_mod` (`1 level down` com Frame Generation em `<= 8.5 GB`, `full` em `>= 10 GB`), evitando o colapso para 3 FPS por transbordo VRAM -> RAM via PCIe.
- **Shell Property Store no Injetor de Ícone do Jogo (`process.rs` + `Cargo.toml`)**: além de `WM_SETICON` com `LR_SHARED`, aplica `PKEY_AppUserModel_ID`, `PKEY_AppUserModel_RelaunchIconResource` e `PKEY_AppUserModel_RelaunchDisplayNameResource` via `SHGetPropertyStoreForWindow` + `SWP_FRAMECHANGED`, checando via `WM_GETICON` antes de marcar a janela como concluída.
- **Teste v1.2.4 em `updater.rs`**: adicionado `full_v124_update_copies_nested_shader_replace_subdirs` validando cópia de `bin/shader-replace/nvidia-od/heap-2097152/` e `update-from-old-folder.ps1`.

### Corrigido / Alterado
- **Poster `4:3` Exato sem Cortes (`HomePage.tsx`)**: coluna do poster travada em `lg:w-[356px] xl:w-[384px] aspect-[4/3]` com `object-contain` e seletor único `FPS Mod: Off | FPS 30+ | Qual.+FPS`.
- **Boot Rápido Real do Mod Turbo Shaders (`effective_settings.rs`, `mods.rs`)**: `LARP_KEEP_GRAPHICS_PIPELINES=0` e `settings.ini [layer].keep_graphics_pipelines=default` por padrão (opt-in explícito via `mod_shader_preload_all_pso` para quem quiser forçar os ~89.320 PSOs no boot).
- **Saves Assíncronos & Monitor Automático Ligado por Padrão (`config.rs`, `commands.rs`, `SavesPage.tsx`)**: `backup_on_change` agora inicia `true`, `prioritize_manual_slot_cmd` e `import_external_save_cmd` executam via `tokio::task::spawn_blocking`, e os botões bloqueados com o jogo aberto agora exibem opacidade reduzida e aviso explícito.
- **Isolamento WebView2 por Executável (`lib.rs`)**: subpasta `WebView2-<sha256>` derivada do diretório do executável evita colisão `0x800700AA` em testes lado a lado.
- **Empacotamento `dist's/v1.0.0-r2/`**: `nexus-larp-launcher.exe`, `WebView2Loader.dll`, `Nexus LARP Launcher_1.0.0_x64-setup.exe` e `SHA256SUMS.txt` (mantendo `dist's/v1.0.0-release/` intacta).

## [1.0.0] (Public GitHub Release) - 2026-12-07

### Adicionado
- **Suporte Bilíngue Completo (`pt-BR` + `en-US`)**: `launcher/src/i18n/en-US.ts`, contexto `I18nProvider` (`i18n/index.tsx`), seletor instantâneo `PT / EN` no `TitleBar.tsx`, seletor em `SettingsPage.tsx` e `README.md` bilíngue para GitHub.
- **Mod Qualidade + Alto FPS (Todas as Resoluções) (`mods.rs` + `ModsPage.tsx`)**: mantém o Mod FPS Boost 30+ anterior intacto e adiciona novo módulo com snapshot reversível (`quality-fps-boost-snapshot.json`) que preserva a resolução escolhida pelo usuário, oferece perfis `quality` (`DLSS Quality`) e `high_fps` (`DLSS Balanced` + alívio de CPU/RT), `frame_generation` (`off`/`2x`/`3x`/`4x`) e opção `LARP_MFG_UNLOCKER=1`.
- **Injetor Win32 de Ícone na Barra de Tarefas do Jogo (`process.rs` + `icons/game-icon.ico`)**: emblema neon `VI` multi-resolução (`16..256 px`, transparente) aplicado via `LoadImageW` + `EnumWindows` + `SendMessageTimeoutW(WM_SETICON)` nas janelas visíveis do jogo sem modificar os executáveis do LARP.
- **`.gitignore` na raiz** excluindo `dist's/`, `larp-main/`, `larp-v*/`, `launcher/dist/`, `launcher/node_modules/` e `target/`.

### Alterado / Corrigido
- **Poster Home & Modo TV (`gta-vi-hero.jpg`)**: substituição para a arte Vice City `4:3` exibida sem cortes em container `aspect-[4/3]`.
- **Migração de Armazenamento com Jogo Aberto (`storage_migration.rs` + `commands.rs` + `StorageMigrationModal.tsx`)**: removida trava `ensure_not_running`, implementada cópia com retry e contagem segura de arquivos bloqueados (`skipped_locked_files`), além de aviso de reinício necessário (`restart_required`).
- **Aceleração do Carregamento Inicial de Shaders (`effective_settings.rs`)**: adicionado `LARP_PIPELINE_HOLD_PRIORITY=normal` + `LARP_PRELOAD_THREADS=max` e removido `LARP_QUAD_PREWARM=1` após verificação direta em `larp-main/crates/larp-gpu/src/pipeline/make.rs`.
- **Saneamento Completo para GitHub & Padrão Series S**: zero caminhos pessoais/hardware/usuário no código e docs; `series-s` (`series-s-padrao`) definido como padrão em `config.rs`, `profiles.rs`, `effective_settings.rs` e `graphics_schema.rs`.
- **Atualizador Assíncrono & Monitor Contínuo de Atualizações (`updater.rs`, `commands.rs`, `version.ts`, `App.tsx`, `HomePage.tsx`, `UpdatesPage.tsx`, `SettingsPage.tsx`)**: extração ZIP, criação de rollback/backup e aplicação movidas para `tokio::task::spawn_blocking` sem travar a interface (`apply_prepared_update_cmd` / `restore_rollback_cmd`), staging seguro para pacotes `UPDATE` preservando `dlss/`/`fsr/`/`D3D12/`, comparação SemVer estrita (`isNewerVersion`), verificação periódica automática (`auto_check_updates`, a cada 5 min e no foco), campo dedicado na Tela Inicial e versões antigas recolhíveis.
- **Empacotamento `dist's/v1.0.0-release/`**: `nexus-larp-launcher.exe`, `WebView2Loader.dll`, `Nexus LARP Launcher_1.0.0_x64-setup.exe` e `SHA256SUMS.txt` (preservando builds anteriores em `dist's/`).

## [3.0.0] - 2026-12-07

### Adicionado
- **Aba `Mods & Boost` (`ModsPage.tsx` + `mods.rs` + `docs/MODS-ARCHITECTURE.md`)**:
  - **Mod Turbo Cache de Shaders & Pipelines (Disco + RAM)**: ativa `keep_graphics_pipelines=on`, persistência local de blobs PSO (`LARP_PIPELINE_BLOBS=1`) e retenção em RAM (`LARP_KEEP_GRAPHICS_PIPELINES=1`, `LARP_KEEP_WORLD_LOAD=1`, `LARP_KEEP_DRAWN_PIPELINES=1`, `LARP_QUAD_PREWARM=1`, `LARP_PRELOAD_THREADS`, `LARP_KEPT_MIPS_MB`), além de exportação/importação de pacotes locais `.zip` de shaders/pipelines.
  - **Mod FPS Boost 30+**: redução de draw-calls pesados em CPU e streaming (`stream_budget=3072`, `DLSS Performance`, `lod_scale=0.75`, sombras RT/grama/tesselação reduzidas) com snapshot reversível em `fps-boost-snapshot.json` e opções de DLSS FG 2× ou trava em 30 FPS.
- **Execução Assíncrona com Progresso ao Vivo (`background-job-progress`)**: backup de saves e migração de armazenamento rodam em `tokio::task::spawn_blocking` sem congelar a interface, permitindo **backup em segundo plano mesmo com o jogo rodando** (`copy_dir_snapshot_live`).
- **4 Imagens Reais Transparentes na Aba Controles**: `8bitdo-ultimate-24g-purple.png`, `xbox-series.png`, `dualsense-ps5.png` e `dualshock4-ps4.png`.
- **Empacotamento `dist's/v3.0.0/`**: `nexus-larp-launcher.exe`, `WebView2Loader.dll`, `Nexus LARP Launcher_3.0.0_x64-setup.exe` e `SHA256SUMS.txt` (`v1.0.0` e `v2.0.0` preservados).

### Corrigido
- **Tela Inicial sem scroll e banner limpo**: imagem oficial `gta-vi-hero.png` exibida sem sobreposição de textos/botões, painel JOGAR posicionado ao lado e aviso de migração movido para o rodapé com opção permanente de ocultar.
- **Ícone real na Barra de Tarefas do Windows**: `icon.ico` multi-resolução (`16..256 px`) + registro Win32 `WM_SETICON` / `GCLP_HICON` verificado no smoke test (`ICON_SMALL=True`, `ICON_BIG=True`, `CLS_ICON=True`).
- **Isolamento WebView2 (`WebView2-v3`)**: pasta de usuário do WebView2 isolada em `%LOCALAPPDATA%\NexusLARPLauncher\WebView2-v3`, evitando erro `HRESULT(0x800700AA)` ao abrir side-by-side com versões anteriores.
- **Progresso real do cabeçalho `ASAV`**: leitura corrigida para o offset `344..348` (`2.97%` em `SARC0000`).
- **Corte lateral na aba Controles** e labels reais de Upscaler (`dlss`, `fsr`, `dittosr`, `off`).

## [2.0.0] - 2026-12-07 — Premium Experience Update

### Adicionado
- **Identidade Visual Nexus Dark Cinematic (`docs/DESIGN-SYSTEM.md`)**: paleta `#09090F` / `#11111B` / `#191927` / `#8B5CF6` / `#6366F1`, tipografia legível desde `1366×768` até telas ultrawide, barra lateral retrátil (`sidebar_collapsed`) e componentes reutilizáveis (`ToggleSwitch`, `SegmentedControl`, `ChoiceButtons`, `RangeSlider`, `StatusBadge`, `TelemetryChart`).
- **Fonte Única de Verdade (`effective_settings.rs`)**: resolução centralizada de configurações efetivas, detector de divergência entre perfil e INIs e painel expansível **Prévia Técnica** antes de iniciar.
- **Assistente de Migração de Armazenamento (`storage_migration.rs` + `StorageMigrationModal.tsx`)**: separação guiada para pastas persistentes (`<Disco>\Nexus-LARP-Data`, `<Disco>\Nexus-LARP-Cache` e `<Disco>\Nexus-LARP-Backups`) com análise de espaço livre, tratamento de conflitos, backup prévio, validação SHA-256 e confirmação real via `larp.exe config` (sem apagar arquivos originais).
- **Integração Real Win32 XInput & Palco 8BitDo (`controller.rs` + `ControlsPage.tsx`)**: detecção de slots XInput e assinaturas PnP (`VID_2DC8` / `045E` / `054C`), imagem transparente oficial do **8BitDo Ultimate 2.4G Roxo**, hotspots ao vivo, visualizador de analógicos XY, barras `LT`/`RT`, teste de vibração, aviso opcional de controle desconectado ao clicar em JOGAR e seletor explícito de `LARP_PROMPTS`.
- **Modo Sala / TV (`RoomMode.tsx`, atalho `F11`)**: interface Full-Bleed Big Picture adaptada de `1366×768` a 4K, navegável por controle XInput e teclado.
- **Decodificação `ASAV` & Automação de Backups (`saves.rs`)**: leitura real de progresso (`2.97%` em `SARC0000`), índice de slot e Schema GUID, verificação honesta em 5 dimensões (removendo `"100% compatível"`), backup pós-saída, monitoramento periódico por alteração e política de retenção.
- **Gráficos SVG Reais & Diagnóstico Preciso (`diagnostics.rs`)**: extração de série temporal real (`FPS`, `Frametime`, `VRAM vs Orçamento`, `GPU %`), métricas reais `INFO` de pipeline cache (`88.697` enfileirados / `6.223` carregados / `82.921` pulados / `0` sem blob), análise correta de *streamed memory throttling*, consulta ao vivo de dispositivos de áudio no Windows e linha do tempo cronológica com separação entre eventos históricos mitigados e erros ativos.
- **Empacotamento `dist's/v2.0.0/`**: `nexus-larp-launcher.exe`, `WebView2Loader.dll`, `Nexus LARP Launcher_2.0.0_x64-setup.exe` e `SHA256SUMS.txt` (preservando `dist's/v1.0.0/`).

### Alterado
- Diretório interno de preferências e logs migrado para `%LOCALAPPDATA%\NexusLARPLauncher` com cópia automática segura do legado `%APPDATA%\NexusLarpLauncher` na primeira execução.
- Separação explícita de versão na barra de título entre **Nexus LARP Launcher v2.0.0** e **LARP v1.2.3**.

---

## [1.0.0] - 2026-12-07

### Corrigido
- Incluída `WebView2Loader.dll` (`160.880` bytes) ao lado de `nexus-larp-launcher.exe` em `dist's/v1.0.0/` (o instalador NSIS já a empacotava), com `SHA256SUMS.txt` atualizado e abertura real da janela `Nexus LARP Launcher` verificada.

### Adicionado
- **Nexus LARP Launcher v1.0.0 (Windows x64 + Instalador NSIS)** em `dist's/v1.0.0/` e recuperação de save documentada em `docs/SAVE-RECOVERY.md`.
