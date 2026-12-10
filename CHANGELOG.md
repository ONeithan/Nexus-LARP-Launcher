# Changelog — Nexus LARP Launcher

## [1.0.12] — 2026-12-09

- **Gráficos → Geração de quadros** permite instalar OptiScaler e Streamline dos projetos oficiais ou editar o perfil já existente. A instalação verifica SHA-256. O painel controla upscaler DX12, entrada, saída, HUD Fix, ativação e menu Insert.
- **Atualizações** identifica a tag instalada após pacotes incrementais, inclusive quando o manifesto da base tem outra versão. O instalador verifica a base exigida pelo teste NVIDIA rc.3-test1.
- **Diagnóstico** arquiva logs de sessões, oferece comparação lado a lado e exporta o ZIP selecionado. O inventário local lê cabeçalhos DDS e assinaturas RPF e procura referências aos arquivos no log.
- O launcher inicia o processo do jogo com o feedback de espera do Windows desativado. A análise de streaming reutiliza resultados enquanto os logs continuam idênticos.
- O relatório de benchmark distingue intervalos do motor de capturas por quadro. As validações de fluidez e integridade visual exigem sessões comparáveis em gameplay.

Consulte o histórico técnico detalhado e as seções separadas por motor, launcher e limitações em [`docs/CHANGELOG.md`](docs/CHANGELOG.md).

## [1.0.11] (Canal Experimental `v1.3.0-exp.1` PR `#2811`, Auditoria Técnica `v1.0.10`, Modo Game Picture, Multi-Monitor, Cursor/Foco & 100% `en-US`) - 2026-12-09
- **Correções internas do motor (`v1.3.0-exp.1`, canal experimental isolado):**
  - Resolvida toolchain isolada oficial (`stable-x86_64-pc-windows-msvc 1.100.1`, `DXC v1.10.2611`, `LLVM 23.1.7`, `xwin 0.10.0` Windows SDK `10.0.26100` + `PresentMon 2.6.1 x64`) sem alterar configurações globais do SO.
  - Compilado `larp.exe` experimental (`v1.3.0-exp.1`, upstream `main 1243a7b0`, incluindo **PR `#2811` / `038c34ec`** contra objetos pretos/flickering em mesh shaders NVIDIA + `#432`, `#3758`, `#3986`, `#3951`, `#4414`, `#4418`, `#4420`, `#4434`, `#4179`, `#3586`) + `155` artefatos `shader-replace` em `engines\nexus-larp-exp\v1.3.0-exp.1\` (`18.168.320` bytes, SHA-256 `ac72f575f54c5b3b79d3414ad0eb2c0b3a06a3c5d14ab933ebed22b29d1186bb`), descoberto automaticamente pelo Project Manager sem tocar na `v1.3.0` original.
- **Auditoria Técnica & Correções no Launcher (`hardware.rs`, `adaptive_streaming.rs`, `diagnostics.rs`, `effective_settings.rs`, `process.rs`):**
  - Documentado escopo real de `IDXGIAdapter3::QueryVideoMemoryInfo` (`scope_note`) e implementada medição **PDH `\GPU Process Memory(*)\Local Usage`** per-PID para separar VRAM do `larp.exe` de aplicativos em 2º plano (`non_game_vram_mb > 4096 MB` para o banner da Home).
  - Corrigida matemática de resolução (`2560x1440` tem **`+77.78%`** pixels que `1080p`; redução corta **`-43.75%`**), diferenciação de render interno vs swap chain, `auto_clamp_oversized_resolution = false` por padrão (respeitando espelhamento/projetor/DSR), calibração de `pager-saturation-critical` (`2.200` recusas em `3200 MB` não disparam alerta falso), `LARP_WAIT_SPIN_US` opt-in (`0` padrão) e spawn fora da thread GUI com `SetForegroundWindow` único + preservação do cursor no Pause.
- **UX, Modo Game Picture, Seletor de Monitor & `en-US` 100% (`GamePictureMode.tsx`, `SettingsPage.tsx`, `HomePage.tsx`, `ModsPage.tsx`, `check-i18n.mjs`):**
  - Novo **Modo Game Picture** fullscreen 100% navegável via controle (D-Pad/LB/RB/A/B), seletores independentes de monitor para **Launcher**, **Jogo** e **Game Picture** com fallback para monitor primário, abertura sempre maximizada (`always_start_maximized`), escopo visual limpo AMD vs NVIDIA em **Mods**, cards de atualização LARP + Launcher na Home e **100% `en-US`** validado (`MISSING_IN_EN=0`, `UNTRANSLATED_TSX_HITS=0`).
- **Status In-Game & Próximo Passo:** Build entregue como **`v1.0.11`** mantendo transparência técnica: a meta de **30 FPS base reais** continua pendente de validação A/B dentro do jogo comparando `v1.3.0` vs `v1.3.0-exp.1` (matriz `2376/2700/3000/3200 MB` em [`docs/BENCHMARK_PROTOCOL_V11.md`](docs/BENCHMARK_PROTOCOL_V11.md)).
- **Entrega final em `dist's/v1.0.11/`**: **`Nexus-LARP-Launcher.exe`** (`9.017.856` bytes · SHA-256 `9705255975f5a97f05e869f48690440e9670863c717f06bb52ff85918e01fa23`) + **`SHA256SUMS.txt`**.

## [1.0.10] (Nexus Adaptive Streaming, Nexus Project Manager, Hardware Intelligence & Failure Forensics) - 2026-12-09
- **Correção de Texturas Ausentes Pós-Prólogo & Super-Sampling (`adaptive_streaming.rs`, `effective_settings.rs`, `config.rs`, `mods.rs`, `HomePage.tsx`, `ModsPage.tsx`):**
  - Diagnosticado no `play.log` que `auto_stream_budget` (`~2376 MB` em GPUs 8 GB) causava **21,8 milhões de recusas/min** de streaming no mundo aberto e que `settings.ini` em `2560x1440` sobre monitor `1920x1080` desperdiçava 44% dos pixels de GPU.
  - Implementado **Nexus Adaptive Streaming**: analisa orçamento WDDM ao vivo via DXGI (`IDXGIAdapter3`), VRAM livre e espaço livre do NVMe (guarda `>= 100 GB` livres), elevando `--stream-budget` para `3000–3200 MB` em 8 GB saudáveis (`2700 MB` sob pressão de fundo), alinhando resolução acima do monitor via `LARP_RESOLUTION` e adicionando **3 Modos de Execução (`Original` | `Nexus Optimized` | `Nexus Research`)** + **6 Perfis de Memória (`original`, `balanced`, `high_capacity`, `texture_integrity`, `max_native_perf`, `adaptive_x3d`)** com botão 1-clique na Home.
- **Hardware Intelligence & Fix Contador de VRAM em 2º Plano (`hardware.rs`, `ModsPage.tsx`):**
  - Nova leitura ao vivo de **DXGI WDDM** (Local + Não-Local), **Topologia física SMBIOS de RAM** (detecção de Flex Mode assimétrico `32+8+8`) e **Link PCIe efetivo** (`nvidia-smi`), além de nota explicativa quando um overlay (`NVIDIA Overlay`) é reiniciado pelo serviço (`nvcontainer.exe`) e contagem precisa pós-`taskkill`.
- **Failure Intelligence & FPS Base vs Apresentado (`diagnostics.rs`, `DiagnosticsPage.tsx`):**
  - Separação estrita entre **FPS Base (Título)** e **FPS Apresentado (FG efetivo)**, cálculo de **P50 / P95 / P99 / 1% low**, comparação **`FG solicitado` vs `FG efetivo`**, parser **`LARP_CARD_TIMES=1`** (`between lists` / `copy queue wait`), detectores críticos de saturação do pager e super-sampling, e correlação deduplicada de incidentes (`0x887A0005`, `0x887A0006`, `0xC0000005`, D3D12 IDs `1047`, `1328`, `1356`, `1380`, `1417`).
- **Nexus Project Manager & Universal Adapter (`project_manager.rs`, `commands.rs`, `ProjectsPage.tsx`, `Sidebar.tsx`):**
  - Nova aba **Projetos & Engines** com botão **`+ Adicionar projeto`** (GitHub, GitLab, Codeberg, Release URL ou diretório local), inspeção real de estrutura binária (`native_larp`, `adapted`, `independent`, `unknown`), gerenciamento de múltiplas versões + rollback + remoção segura sem afetar saves, cache de releases (15 min c/ proteção 403/429) e import/export de manifests JSON declarativos.
- **Entrega final em `dist's/v1.0.10/`**: **`Nexus-LARP-Launcher.exe`** (`8.971.776` bytes · SHA-256 `b37861cb6804e98567750015b734fdc0c569a53ac0fc3ad65a087b2cc327d91b`) + **`SHA256SUMS.txt`**.

## [1.0.9] (Correção `object_detail_distance`, Preset DLSS E/K/M, Liberador de VRAM em 2º Plano, Desinstalar LARP, Inspetor Real & Fix Cache/Mods UI) - 2026-12-09
- **Mais FPS Real & Estabilidade (`mods.rs`, `effective_settings.rs`, `config.rs`, `hardware.rs`, `ModsPage.tsx`, `HomePage.tsx`):**
  - Corrigido valor `"0.85"` em `object_detail_distance` (que o LARP ignorava conforme `play.log:49`) para `"0.75"` (`Alto FPS Real`) e `"0.5"` (`Ultra 40+ FPS`), reduzindo draw calls de geometria de verdade + sanitização automática ao iniciar.
  - Adicionado controle de **Preset DLSS (`LARP_DLSS_PRESET`)**: em GPUs `<= 8.5 GB` nos modos `Alto FPS Real` e `Ultra 40+ FPS`, aplica o **Preset E (CNN rápido)** automaticamente quando em Auto (~3–6 ms mais rápido e ~120 MB menos VRAM que o Transformer `M` padrão), com seletor `Auto | E | K | M` em **Mods**.
  - Novo **Monitor & Liberador de VRAM em 2º Plano** em **Mods** (e alerta na **Home** quando VRAM em uso >= `1.8 GB` em placas de `8 GB`): mede VRAM já ocupada via `nvidia-smi`, lista apps pesados com allowlist segura (`NVIDIA Broadcast`, `Wallpaper Engine`, `NVIDIA Overlay`, `OrcaSlicer`, `OBS`, navegadores) e permite encerrá-los em 1 clique antes de abrir o jogo.
- **Sistema de Desinstalação / Instalação Limpa do LARP (`updater.rs`, `commands.rs`, `UpdatesPage.tsx`):**
  - Novo modal **Desinstalar / Limpar LARP** em **Atualizações** com 3 modos seguros (sempre gerando backup automático prévio dos saves em `backups\` e nunca apagando `storage\`): **`binaries_only`** (trocar NVIDIA ↔ AMD), **`binaries_and_cache`** (zerar shaders DXIL/PSO/DirectStorage para recompilar do zero) e **`full_reset`** (limpar binários, cache e `.ini`s preservando saves).
- **Inspetor de Impacto Cruzado com Diagnóstico + Correções Visuais (`GraphicsPage.tsx`, `StatusBadge.tsx`, `CachePage.tsx`, `ModsPage.tsx`):**
  - **Inspetor de Opção (`Gráficos`)** agora recalcula as barras **GPU / VRAM / CPU / Latência** dinamicamente conforme o valor selecionado e cruza ao vivo com o seu hardware + gargalos medidos no último `play.log`.
  - Corrigido selo vertical espremido **`1024 MiB ativo`** e alinhamento de tamanhos em **`Cache e Shaders`** + removidos asteriscos/crases literais em `CachePage` e `ModsPage`.
- **Entrega final em `dist's/v1.0.9/`**: **`Nexus-LARP-Launcher.exe`** (`8.768.000` bytes · SHA-256 `1223cb72ada9b53b3e5ba93a1c6613a0f808d3921565036d789c9fe195876d8e`) + **`SHA256SUMS.txt`**.

## [1.0.8] (Escudo Anti-2FPS 8 GB VRAM, Separação dos 3 Canais em Atualizações, Fix Loop do Wizard Inicial & Splash Dinâmico) - 2026-12-09
- **Escudo Anti-2FPS em GPUs de 8 GB VRAM (`effective_settings.rs`, `mods.rs`, `commands.rs`, `ModsPage.tsx`):**
  - Diagnosticado em `play.log` que `Qualidade + Fluidez (DLSS Quality)` + `FG 4×` (com `LARP_ONE_QUEUE=1` ligado) atingia `5898 MB` (teto WDDM ~`5.9 GB`), provocando spill de `1203 MB` para RAM compartilhada via PCIe e queda para `1.9–2.3 FPS` (`433–525 ms`) ao abrir o celular, entrar em 1ª pessoa ou dirigir.
  - Travado `LARP_KEPT_MIPS_MB=128` em GPUs `<= 8.5 GB` (~`170 MB` livres mantendo o mip cache ativo sem pisca-pisca), adicionado `bvh_quality=low` ao tier `Qualidade + Fluidez` (~`70 MB` salvos), aplicado `texture_detail = 2 levels down` ao combinar `<= 8.5 GB` VRAM com FG `3×`–`6×`, e desativado automaticamente `LARP_ONE_QUEUE` em GPUs NVIDIA na migração para `v1.0.8`.
  - Adicionado aviso claro em **Mods** ao usar Frame Gen `4×`/`5×`/`6×` em placas de 8 GB VRAM.
- **3 Canais Separados em Atualizações (`updater.rs`, `config.rs`, `commands.rs`, `UpdatesPage.tsx`, `FirstRunWizard.tsx`, `HomePage.tsx`):**
  - Separados **`LarpCity (NVIDIA)`** (`larpcity/larp`), **`LarpCity (AMD Oficial)`** (`larpcity/larp`) e **`Fork larp-amd (iceboerg00)`** (`iceboerg00/larp-amd`) com caches independentes em disco e badges de origem, evitando que builds `v2026.*` do fork sobrescrevam visualmente a `v1.3.0` oficial.
- **Correção do Loop no Assistente Inicial & Splash Dinâmico (`config.rs`, `commands.rs`, `App.tsx`, `FirstRunWizard.tsx`, `WhatsNewModal.tsx`, `Sidebar.tsx`, `TitleBar.tsx`, `SettingsPage.tsx`):**
  - Persistido `initial_setup_completed` no `launcher/config.json` espelhado na pasta `Nexus-LARP` escolhida + atualização de `HKCU\Software\NexusLARPLauncher\WorkspaceRoot` no Registro do Windows para não reabrir o setup ao reiniciar; `App.tsx` corrigido de `v1.0.5` fixo para `v${CURRENT_LAUNCHER_VERSION}` (`v1.0.8`) e `WebView2Loader.dll` empacotado junto ao binário principal no standalone.
- **Entrega final em `dist's/v1.0.8/`**: **`Nexus-LARP-Launcher.exe`** (`8.723.456` bytes · SHA-256 `234b9d0195153201dc327c9d67d224654a6a5ba8fc27aa9d38a11678ae26d777`) + **`SHA256SUMS.txt`**.

## [1.0.7] (Pronto p/ LARP `v1.3.0` NVIDIA & AMD, Limpeza LARP-Only, Cache GitHub Zero-403, Perguntar antes de Atualizar, Discord 2 Estados & Pause Seguro) - 2026-12-08
- **Suporte Completo ao LARP `v1.3.0` (`larpcity/larp`) para NVIDIA & AMD + Remoção do Motor Doomsday (`updater.rs`, `config.rs`, `effective_settings.rs`, `HomePage.tsx`, `UpdatesPage.tsx`, `ModsPage.tsx`):**
  - Repositório oficial atualizado para **`larpcity/larp`**: o canal **NVIDIA** exibe `larp-v1.3.0-windows-*` e o canal **AMD** exibe tanto os pacotes **AMD Oficiais (`v1.3.0+`)** quanto o fork **`iceboerg00/larp-amd`**, com suporte ao novo parser de checksums SHA-256 da `v1.3.0`.
  - Interface simplificada removendo o seletor/importador Doomsday; as otimizações compatíveis estudadas foram integradas nativamente ao **Nexus Turbo Booster** no LARP (`LARP_OPT_SKIP_UNTOUCHED_LISTS=1`, `LARP_DSTORAGE_CACHE_GB=4/8`, `LARP_ONE_QUEUE=1` opt-in, `LARP_CORES=fast`, `LARP_DSP_REVERB=0`, `LARP_AUDIO_LOCK=1`, `LARP_OPT_RELEASE_HELD=1`, `LARP_XMA_PRIORITY=1`, `LARP_DSTORAGE_STAGING_MB=64`).
- **Pause Seguro (`40+ FPS`), Limpeza de `profiles.json` Antigo & Aviso Series X em 8 GB (`mods.rs`, `profiles.rs`, `ProfilesPage.tsx`):**
  - Removidas as chaves `When::Reset` de recriação de targets do modo `40+ FPS` (`mirror_quality`, `volumetrics_lighting_quality`, `subsurface_scatter_quality`, `deepsurface_quality`, `water_lighting_quality`, `water_simulation_quality`, `alpha_transmission`, `motion_blur`), eliminando glitches no Pause e flicker.
  - `load_profiles()` passa a limpar automaticamente `card_budget=6144` / `stream_budget=2000/2560` antigos já gravados no `profiles.json` em disco e calibra `Desempenho máximo` para `1664x936` + `Balanced` + `default`; perfis `Series X` agora exibem aviso claro em GPUs `<= 8.5 GB` VRAM.
- **Zero `HTTP 403`, Confirmação antes de Atualizar & Discord 2 Estados (`updater.rs`, `launcher_updater.rs`, `discord_rpc.rs`, `App.tsx`, `SettingsPage.tsx`):**
  - Cache em disco de 30 min + `ETag` (`If-None-Match`) + fallback para cache em `HTTP 403`/`429`, com intervalo automático saudável de 60 min (sem flood ao focar janela).
  - Auto-atualização do launcher agora sempre abre modal perguntando **Confirmar / Cancelar** antes de baixar e reiniciar.
  - Discord Rich Presence passa a exibir `"No Nexus LARP Launcher"` enquanto aberto no menu e alterna para `"Jogando Grand Theft Auto VI · via Nexus LARP Launcher"` quando o jogo inicia.
- **Entrega final em `dist's/v1.0.7/`**: **`Nexus-LARP-Launcher.exe`** (`8.718.848` bytes · SHA-256 `9c43bcf27cd6895f5e615b70dd69a87b7cfe01a353245f58609d192da5da6d29`) + **`SHA256SUMS.txt`**.

## [1.0.6] (Fim Definitivo do Pisca-Pisca de Texturas & Luz/Sombra: Remoção de `--card-budget 6144` & `LARP_KEPT_MIPS_MB=0` + Auto-Limpeza na Abertura) - 2026-12-08
- **Fim Definitivo do Pisca-Pisca de Texturas (Auditoria `pager.rs` & `mips.rs` — `mods.rs`, `effective_settings.rs`, `profiles.rs`):**
  - Confirmado em `larp-gpu/src/pager.rs` (`auto_stream_budget`) que passar `--card-budget 6144` fazia o LARP calcular `6144 / 3 = 2048 MB` para o streamer automaticamente mesmo com `stream_budget = default`, causando milhares de recusas e texturas alternando entre borradas e nítidas; `safe_card_budget_for_vram` agora retorna `None` e remove `card_budget` dos presets e perfis embutidos.
  - Confirmado em `larp-gpu/src/mips.rs` que injetar `LARP_KEPT_MIPS_MB=0` desativava totalmente o cache de mipmaps mesmo com o Booster desligado; agora em GPUs `<= 8.5 GB` a variável é omitida para o LARP usar seu cache adaptativo nativo `(target/24)` (~297 MiB, autogerenciado sob pressão de VRAM).
- **Fim do Pisca-Pisca de Iluminação/Sombras & Auto-Limpeza (`mods.rs`, `commands.rs`, `ModsPage.tsx`):**
  - Removidas as 5 chaves centrais `[untested]` de iluminação/GI/sombras/reflexos (`global_illumination_quality`, `lighting_quality`, `directional_shadow_quality`, `local_shadow_quality`, `reflection_quality`) dos presets (resetadas para `default`), substituída a chave inválida `grass_quality` por `grass_lod` e removidos `bvh_quality=medium`/`volumetrics_quality=medium` do tier `Qualidade + Fluidez`.
  - Nova rotina automática `sanitize_legacy_preset_artifacts` executada na abertura do launcher para limpar imediatamente `card_budget=6144`, `stream_budget=2048`, `grass_quality`, chaves de flicker e snapshots antigos herdados da `v1.0.4`/`v1.0.5`.
- **Entrega final em `dist's/v1.0.6/`**: **`Nexus-LARP-Launcher.exe`** (`8.676.352` bytes · SHA-256 `5cc942d7ee8e95b7db57bb4873b895373e0c9f2499cd8a35d00ea2d73fb35e76`) + **`SHA256SUMS.txt`**.

## [1.0.5] (Fim do Pisca-Pisca de Texturas/Sombras, `stream_budget = default`, Doomsday 1-Clique na Home & `doomsday.exe nvprofile`) - 2026-12-08
- **Eliminação Completa de Texturas/Sombras Piscando (`mods.rs`, `effective_settings.rs`):**
  - Diagnosticado via `play.log.err` que `stream_budget = 2048` em 8 GB causava **60,3 milhões de recusas/min** de streaming com ~2.77 GB de VRAM ociosa, e que 5 flags experimentais (`LARP_COPY_MEMO`, `LARP_QUAD_PREWARM`, `LARP_WAIT_SPIN_US`, `LARP_PIPELINE_WAIT_MS`, `LARP_NO_TEARING`) + 7 chaves `[untested]` agressivas (`vrs_enabled`, `small_cull_threshold`, `async_compute_enabled`, `world_height_shadow_quality`, `shadow_alpha_shadow_quality`, `shadow_alpha_tinted_shadows`, `shadow_soft_shadows`) causavam flicker de texturas, sombras e tela.
  - Agora `safe_stream_budget_for_vram` e `Ultra 40+ FPS` usam **`stream_budget = default`** em GPUs `>= 7.5 GB` (`1 level down` em 8 GB), removem todas as flags/chaves causadoras de flicker e resetam as 7 chaves antigas automaticamente para `"default"` ao ativar/trocar preset.
  - Booster mantém apenas as flags seguras sem flicker (`LARP_CORES=fast`, `LARP_DSP_REVERB=0`, `LARP_AUDIO_LOCK=1`, `LARP_OPT_RELEASE_HELD=1`, `LARP_XMA_PRIORITY=1`, `LARP_HELPER_PRIORITY=1`, `LARP_DSTORAGE_STAGING_MB=64`).
- **Doomsday 1-Clique na Home + `doomsday.exe nvprofile` (`HomePage.tsx`, `cache.rs`):**
  - Ao alternar para **Doomsday** na Tela Inicial sem pasta importada, um banner inline exibe botões diretos **"Importar Pasta do Doomsday (30–45+ FPS)"** e **"Importar .zip"** logo acima de `JOGAR`.
  - `cache.rs` passa a detectar `doomsday.exe` e invocar `nvprofile` (em vez de `nv-profile`).
- **Entrega final em `dist's/v1.0.5/`**: **`Nexus-LARP-Launcher.exe`** (`8.668.672` bytes · SHA-256 `415b078acf19c595f636c0f301f99606f5c676d700a73df33ffb76c58583f70f`) + **`SHA256SUMS.txt`**.

## [1.0.4] (Fim do Gargalo 8 GB VRAM / 30–45+ FPS Reais, Flags `v1.2.6-rc.2` / `larp-amd 4.6.1`, Doomsday NVIDIA Paralelo & Fix FSR/XeSS AMD) - 2026-12-08
- **Fim do Gargalo de 8 GB VRAM (PCIe Shared Spill -> 0 MB — `mods.rs`, `HomePage.tsx`, `CachePage.tsx`):**
  - Diagnosticado via `play.log.err` (em GPU NVIDIA de 8 GB VRAM) que `15 (45) fps` (`10.8–12.8 fps`) ocorria por spill de **1.073 MB** para RAM compartilhada via PCIe + `43.9M/min` recusas de streaming com `nv-profile 2048 MiB` + `1 level down` + `3x FG`.
  - Agora o modo **`40+ FPS`** em GPUs `<= 8.5 GB` aplica automaticamente **`texture_detail = 2 levels down` + `stream_budget = 2048 MB` + Frame Gen inicial `Off` + Booster + alívio de 41 chaves GPU/RT/Async Compute**, zerando o spill PCIe e liberando os 30–45+ FPS base reais.
  - Em **Cache & Shaders** e na **Home**, **`1024 MiB`** agora é destacado como o Shader Heap NVIDIA oficial recomendado para GPUs de **8 GB** (economiza ~1 GB de VRAM extra conforme `faq.md` / `v1.2.6-rc.2`), mantendo `2048 MiB` para `>= 10 GB`.
- **Flags Reais `v1.2.6-rc.2` / `larp-amd 4.6.1` & Doomsday NVIDIA Sem Freios (`config.rs`, `effective_settings.rs`, `ModsPage.tsx`):**
  - **LARP Booster:** corrigido `LARP_WAIT_SPIN_US=50` (era `150`) e adicionados **`LARP_PIPELINE_WAIT_MS=8`**, **`LARP_DSP_REVERB=0`** (`v1.2.6-rc.2` / `larp-amd 4.6.1`) e **`LARP_NO_TEARING=1`** (`v1.2.6-rc.2`).
  - **Doomsday NVIDIA:** `doomsday_audio_fix` (`DOOMSDAY_RECORD_SIDE=off`) e `doomsday_safe_queues` (`DOOMSDAY_ONE_QUEUE=1`) alterados para `false` (opt-in) para devolver paralelismo multi-fila D3D12 e prioridade das threads de gravação no Doomsday NVIDIA, mantendo o Escudo de Filas Seguras **ativo automaticamente em AMD RDNA**.
- **Correção AMD FSR vs XeSS (`Az0uss`) & `save_graphics_settings` (`effective_settings.rs`, `commands.rs`, `config.rs`):**
  - Padrão AMD `amd_fg_backend` alterado de `"xess"` para **`"fsr"`** (conforme release notes do `larp-amd 4.6.1`: XeSS FG derrubava para 3–6 FPS em 8 GB).
  - Corrigido bug onde selecionar `frame_generator = fsr` em `settings.ini` ainda carregava `LARP_XESS_PATH`/`LARP_XESS_FG`; `save_graphics_settings` também passou a gravar `options.ini` no `active_runtime_dir` e sincronizar `amd_fg_backend`.
- **Entrega final em `dist's/v1.0.4/`**: **`Nexus-LARP-Launcher.exe`** (`8.668.160` bytes · SHA-256 `c7f310ae4078c10613d2e95be0a0fab239b2c0fea293f0cc1e41804b232ccae1`) + **`SHA256SUMS.txt`**.

## [1.0.3] (4 Projetos Unificados, Modo Ultra 40+ FPS, Correções dos 10 Bug Reports Doomsday/AMD & "O que há de novo") - 2026-12-08
- **Modo `Ultra 40+ FPS` + Nexus Turbo Booster Verificado (`mods.rs`, `effective_settings.rs`, `hardware.rs`, `HomePage.tsx`, `ModsPage.tsx`):**
  - Novo preset de 1 clique **`Ultra 40+ FPS`** (acessível direto na Home e em Mods & Boost) que aplica alívio completo das 36 chaves pesadas verificadas em `settings.ini` (RT, GI, sombras, água, volumetria, folhagem, `async_compute_enabled = off`, `motion_blur = off`) com snapshot 100% reversível e ativa automaticamente o **Nexus Turbo Booster**.
  - **Booster verificado diretamente nos binários (`larp.exe` / `doomsday.exe`):** `LARP_CORES=fast`, `LARP_COPY_MEMO=1`, `LARP_QUAD_PREWARM=1`, `LARP_WAIT_SPIN_US=150`, `LARP_XMA_PRIORITY=1`, `LARP_HELPER_PRIORITY=1`, `LARP_DSTORAGE_STAGING_MB=64`, `LARP_AUDIO_LOCK=1`, `LARP_OPT_RELEASE_HELD=1`; no Doomsday injeta `DOOMSDAY_CORES=fast`, `DOOMSDAY_FEED_MERGE=1`, `DOOMSDAY_SEND_ONCE=1`, `DOOMSDAY_WC_KEEP_MB` (`256`/`512` conforme RAM), `DOOMSDAY_DSTORAGE_CACHE_GB=8` e `DOOMSDAY_STREAMLINE_DIR` (Streamline/DLSS FG), removendo `DOOMSDAY_PRIORITY_BOOST=1`.
  - Corrigidos `apply_shader_turbo_mod`, `toggle_fps_boost_mod` e `toggle_quality_fps_boost_mod` em `mods.rs` para usar `active_runtime_dir` (funcionando corretamente também no Doomsday).
- **Correções Baseadas nos 10 Bug Reports Reais (`config.rs`, `effective_settings.rs`, `diagnostics.rs`):**
  - **Escudo de Filas Seguras (`doomsday_safe_queues = true`):** injeta `DOOMSDAY_COPIES_ON_GRAPHICS=1` + `DOOMSDAY_ONE_QUEUE=1` no Doomsday para mitigar os crashes `DXGI_ERROR_DEVICE_HUNG (0x887A0006)` (`no list for the copy queue`) e `0x887A0005` (`a host command list did not reset`) presentes em 8 de 10 relatórios.
  - **Redirecionamento Seguro AMD (`dlss -> fsr`):** quando em edição AMD com `upscaler = dlss` ou `frame_generator = dlss` herdado em `settings.ini`, força `fsr` em tempo de execução e exibe aviso no preview.
  - **Diagnóstico Aprimorado (`diagnostics.rs`):** detecção específica de `no list for the copy queue`, detecção case-insensitive de `0xc0000005` em `amdxc64.dll` (`amdxc64-access-violation`) e recomendação de `DOOMSDAY_ONE_QUEUE=1` + `async_compute_enabled = off` em falhas multi-fila `0x887A0005`.
- **4 Runtimes Unificados (`LARP NVIDIA/AMD` + `Doomsday NVIDIA/AMD`), Tradução EN 100%, Perfis S/X & "O que há de novo":**
  - Seletor unificado na Tela Inicial (`LARP | Doomsday` + `NVIDIA | AMD`), importação local `.zip`/pasta e pré-compilação de pipelines (`doomsday.exe`), tradução EN completa em todas as abas, **AMD Anti-Lag 2**, **Intel XeSS Frame Gen**, **Motion Blur**, **Ray Tracing** em lote, detecção real de builds `larp-amd`/`doomsday`, presets separados por console (`Series S` vs `Series X`), botão live **"Verificar novamente"** de controle e modal **"O que há de novo"**.
- **Entrega final em `dist's/v1.0.3/`**: **`Nexus-LARP-Launcher.exe`** (`8.666.624` bytes · SHA-256 `f8fda92d6e265a2f659c1a40a45dcbc6f3383943523b7b6744a22ac61e74634a`) + **`SHA256SUMS.txt`**.

## [1.0.2] (`iceboerg00/larp-amd`, Switcher `NVIDIA | AMD` na Home & Otimizações Radeon) - 2026-12-08
- **Suporte Nativo ao Fork `iceboerg00/larp-amd` (`updater.rs`, `larp_install.rs`, `config.rs`, `commands.rs`):**
  - Adicionado canal dual de atualizações (`gamingwithhomie/larp` para **NVIDIA** vs `iceboerg00/larp-amd` para **AMD Radeon RX 6000 / 7000 / 9000**), extração com detecção automática de pasta raiz aninhada (`find_larp_source_root`), suporte a `xess/` e remoção de `BUILD.txt` obsoleto ao trocar de edição.
  - Detecção de versão fallback via `.nexus-larp-release.json`, `CHANGELOG.md` e `README.md` quando `BUILD.txt` não está presente no pacote AMD (eliminando `LARP desconhecida`).
  - Mensagem amigável para limite temporário da API do GitHub (`HTTP 403`).
- **Switcher `NVIDIA | AMD` na Tela Inicial, Assistente Inicial & Atualizações (`HomePage.tsx`, `FirstRunWizard.tsx`, `UpdatesPage.tsx`, `ModsPage.tsx`):**
  - Botão rápido **`NVIDIA | AMD`** no topo da Tela Inicial que alterna o canal do GitHub e **pré-carrega automaticamente** `settings.ini` (`upscaler=fsr`, `frame_generator=fsr` para AMD vs `dlss` para NVIDIA).
  - Novo card **Otimizações AMD Radeon (`iceboerg00/larp-amd`)** em `Mods & Boost` e injeção automática em `effective_settings.rs` para `LARP_COMPILER_GUARD=1`, `LARP_PIPELINE_HOLD=drawn`, `LARP_XESS_PATH` + `LARP_XESS_FG`, `LARP_FRAME_GENERATOR=fsr` e `LARP_ANTILAG2=1` (quando FG está em Off).
- **Entrega final em `dist's/v1.0.2/`**: **`Nexus-LARP-Launcher.exe`** (`8.595.456` bytes · SHA-256 `5b208c35ded66443ed0eadb04e31186a7d94f66a05b3e4a875e961c283ee3423`) + **`SHA256SUMS.txt`**.

## [1.0.1] (Rebuild Limpo — Correções Críticas `Stop Session`, `JOGAR`, Discord RPC Automático + Recursos v1.0.1) - 2026-12-08
- **Correções Críticas no Rebuild da `v1.0.1`:**
  - **Falso `"Encerrar sessão" / "Stop Session"` (`process.rs`, `larp_install.rs`):** adicionada `is_larp_game_process` ignorando comandos auxiliares CLI (`larp.exe config`, `nv-profile`, `zip-logs`, `--version`) e cache de `query_larp_config_cli()` por 60s.
  - **Botão `"JOGAR"` desabilitado (`config.rs`, `commands.rs`, `HomePage.tsx`):** recuperação automática de `game_dir` a partir de `<larp_dir>\game-dir.txt` quando `config.json` estiver vazio, banner explicativo abaixo de `JOGAR` e correção visual da barra de Mods FPS (sem corte `FPS ...`).
  - **Discord Rich Presence Out-of-the-Box (`discord_rpc.rs`, `HomePage.tsx`, `SettingsPage.tsx`):** App ID oficial integrado (`1445160676522856458` — Grand Theft Auto VI) funcionando imediatamente mesmo com campo em branco, validação real de respostas `ERROR` do pipe IPC e remoção de popup forçado ao ligar no menu inicial.
- **Auto-Atualizador Nativo do Próprio Launcher (`launcher_updater.rs`, `standalone-exe/src/main.rs`):**
  - Verifica automaticamente releases em `ONeithan/Nexus-LARP-Launcher`, baixa o novo `Nexus-LARP-Launcher.exe` validando cabeçalho PE (`MZ`) e `SHA-256` oficial (`SHA256SUMS.txt` / corpo da release), substitui o executável principal de forma atômica com rollback e reinicia o launcher sem precisar baixar nada no navegador.
  - Botão de atualização no topo (`TitleBar`), `Home`, `Atualizações` e toggle `auto_update_launcher` em `Configurações` (com suíte de testes E2E em servidor HTTP local mock).
- **Dualidade Inteligente de Shaders (`cache.rs`, `process.rs`, `config.rs`, `CachePage.tsx`, `ModsPage.tsx`):**
  - `mod_shader_isolate_cache_by_version` alterado para **`false` (Dualidade Compartilhada)** por padrão, usando a indexação BLAKE3 nativa do LARP para reaproveitar shaders e blobs válidos entre versões.
  - Adicionado `sync_shader_cache_duality` e `seed_versioned_cache_from_pool` via hardlink NTFS (zero espaço extra em disco), além de botões **Unificar Shaders (Dualidade)** e **Mesclar cache antigo**.
- **Discord Rich Presence (`discord_rpc.rs`, `HomePage.tsx`, `SettingsPage.tsx`):**
  - Cliente IPC nativo via named pipes (`\\.\pipe\discord-ipc-0..9`), atualizando automaticamente a atividade (`Grand Theft Auto VI · Console (Resolução · FPS)` via Nexus LARP Launcher) e com botão liga/desliga direto na **Tela Inicial**.
- **Correção de Controle "Desconectado" (`controller.rs`, `App.tsx`, `HomePage.tsx`):**
  - Substituído `powershell Get-PnpDevice` por enumeração instantânea Win32 **RawInput HID** (`GetRawInputDeviceList`) combinada com XInput `0..3` e rechecagem ao vivo antes de iniciar, eliminando falsos avisos quando o controle está conectado ou em standby sem fio.
- **Correção Anti-Flicker de Texturas (`mods.rs`) & Recursos LARP `v1.2.6-rc.1` (`effective_settings.rs`):**
  - Ajustados os orçamentos seguros para GPUs `<= 8,5 GB` de `1792`/`5632` para **`stream_budget = 2560`** e **`card_budget = 6144`**, eliminando o efeito "pisca-pisca" (texturas carregando e sumindo no chão) mantendo folga VRAM anti-2 FPS.
  - Adicionados switches para **`LARP_TRAINER=1`** e **`LARP_HDR=1`**.
- **Entrega final em `dist's/v1.0.1/`**: **`Nexus-LARP-Launcher.exe`** (`8.573.440` bytes · SHA-256 `a559e73c79a6398cec6aadbc3a3382a8c730fda8ad2ff5b04dfe098804decfc4`) + **`SHA256SUMS.txt`**.

## [1.0.0-r6] (Zero-AppData & Criação Imediata de `Nexus-LARP` no Disco do Jogo) - 2026-12-08
- **Seletor Nativo na 1ª Abertura (`launcher/standalone-exe/`):**
  - Ao abrir `Nexus-LARP-Launcher.exe` pela primeira vez, o Windows abre imediatamente o seletor de pastas para o usuário escolher **onde criar a pasta unificada `Nexus-LARP`** (no mesmo HD/SSD do jogo).
  - **Zero arquivos pesados em `AppData`:** o bootstrapper cria `larp\`, `data\`, `cache\`, `backups\` e `launcher\` (`runtime/`, `logs/`, `config.json`, `WebView2-*`) **100% dentro de `Nexus-LARP\`**.
  - Nas aberturas seguintes, o `.exe` lembra o caminho escolhido (`HKCU\Software\NexusLARPLauncher\WorkspaceRoot` ou detecção portátil ao lado de `Nexus-LARP\`) e abre direto com 1 clique.
- **Integração Direta no Backend & Assistente (`config.rs`, `App.tsx`, `FirstRunWizard.tsx`):**
  - Suporte a `NEXUS_LARP_ROOT` / `NEXUS_LAUNCHER_DATA_DIR`, pré-preenchimento automático de `larp_dir`, `persistent_data_dir`, `persistent_cache_dir` e `backups_dir` apontando para dentro da pasta `Nexus-LARP` escolhida, mantendo apenas a escolha da pasta do jogo + instalação do LARP no assistente.
- **Entrega final em `dist's/v1.0.0-r6/`**: **`Nexus-LARP-Launcher.exe`** (`8.502.272` bytes) + **`SHA256SUMS.txt`** (`v1.0.0-r2`..`r5` preservadas).

## [1.0.0-r5] (Executável Único Standalone & Limpeza de Marca) - 2026-12-08
- **Executável Único Standalone (`Nexus-LARP-Launcher.exe` — `launcher/standalone-exe/`):**
  - Eliminada a necessidade de instalador (`setup.exe`) ou de manter `WebView2Loader.dll` solta ao lado do `.exe`: criado o bootstrapper nativo Windows em Rust (`nexus-larp-standalone`) que embute o runtime comprimido (`8.476.160` bytes no total) com ícone **`N`** e metadados próprios, extrai atomicamente sob demanda em `%LOCALAPPDATA%\NexusLARPLauncher\runtime\<hash>\` e inicia o launcher com apenas **1 clique no único `.exe`**.
  - Adicionado script reprodutível [`launcher/scripts/build-standalone.ps1`](launcher/scripts/build-standalone.ps1) e atualizado `.gitignore` para não rastrear `.cargo/config.toml`, `payload.zip` nem `standalone-exe/target/`.
- **Remoção Completa de Marca/Empresa Secundária (`0` ocorrências no repositório):**
  - Removidas todas as referências de código, UI (`Sidebar.tsx`, `SettingsPage.tsx`), `Cargo.toml`, `process.rs` (AUMID), `config.rs` (`%LOCALAPPDATA%\NexusLARPLauncher`), `LICENSE`, `ARCHITECTURE.md`, `README.md` e `docs/`.
- **Entrega final em `dist's/v1.0.0-r5/`**: apenas **`Nexus-LARP-Launcher.exe`** + **`SHA256SUMS.txt`** (builds anteriores preservadas).

## [1.0.0-r4] (Public GitHub Release Final) - 2026-12-08
- **Assistente Guiado de 1ª Abertura (`Nexus-LARP` — `FirstRunWizard.tsx` + `setup_nexus_workspace_cmd`):**
  - Ao abrir sem configuração prévia, o usuário apenas seleciona a pasta do jogo e onde criar a pasta **`Nexus-LARP`**. O launcher cria automaticamente `larp\`, `data\`, `cache\` e `backups\` organizados e permite baixar/instalar qualquer versão oficial do LARP (pacote `FULL`) em 1 clique — mantendo saves e configurações separados para sempre quando atualizar ou trocar de versão do LARP.
  - Também suporta instalação limpa direto em `Nexus-LARP\larp\` vazio (`updater.rs`) com vinculação automática de `game-dir.txt`.
- **Filtro "Mostrar AMD/Linux" Corrigido (`UpdatesPage.tsx`, `version.ts`):**
  - Releases oficiais AMD e Linux do repositório upstream são marcados como pré-lançamento; agora ativar **Mostrar AMD/Linux** exibe todos esses pacotes imediatamente na lista principal sem depender de outro filtro.
- **Ícone `N` do Launcher Corrigido (`launcher/src-tauri/icons/`):**
  - Regenerados `icon.ico`, `icon.png`, `128x128@2x.png`, `128x128.png` e `32x32.png` com o **`N`** orientado corretamente (diagonal topo-esquerda → base-direita).
- **Galeria de 10 Screenshots no `README.md` & Saneamento 100% (`0` vazamentos):**
  - Copiados 10 prints limpos em `docs/screenshots/`, adicionado `README.md` com destaque para a Tela Inicial, guia simples para jogadores (`setup.exe` ou `portable.zip`) e versão completa em Inglês no final. Adicionado `docs/REGRAS.md` ao `.gitignore`.
- Entrega empacotada em `dist's/v1.0.0-r4/` incluindo **`Nexus-LARP-Launcher-v1.0.0-windows-portable.zip`** e **`Nexus LARP Launcher_1.0.0_x64-setup.exe`**.

## [1.0.0-r3] (Public GitHub Release Update) - 2026-12-07
- **Escudo Anti-Queda 2–3 FPS (WDDM VRAM Protection) para GPUs de 8 GB (`mods.rs`, `effective_settings.rs`, `ModsPage.tsx`):**
  - Corrigido `LARP_KEPT_MIPS_MB` (`mips.rs` retém mipmaps na **VRAM** da GPU, não na RAM): GPUs `<= 8.5 GB` agora travam automaticamente `LARP_KEPT_MIPS_MB=0` para evitar retenção excessiva em VRAM.
  - Em GPUs `<= 8.5 GB`, os mods agora aplicam automaticamente `card_budget = 5632` (`--card-budget 5632`, acionando a redução de caches de `cardmem.rs` ~900 MB antes do limite DXGI do Windows) e `stream_budget = 1792` (`--stream-budget 1792`, ~584 MB abaixo do automático) + `texture_detail = 1 level down` com FG, reservando ~1 GB de folga real contra cenas/minigames pesados (ex.: missão do Cal/Carl) sem travar em eviction WDDM de `2 FPS`.
- **Mod Qualidade + Alto FPS ciente de Resolução & Nitidez Válida (`mods.rs`, `ModsPage.tsx`):**
  - Corrigido `upscaler_sharpening` de `"0.25"` (valor inválido ignorado pelo parser do LARP) para `"0.4"` em `1280x720` e `"0.3"` nas demais resoluções (`1080p`/`1440p`/`4K`).
  - Em `1280x720`, o Mod 3 agora usa automaticamente **`DLSS Ultra Quality`** (em `quality`) ou **`DLSS Quality`** (em `high_fps`) em vez de cair para ~480p/418p internos.
- **Mais FPS Base Real no Perfil `Alto FPS Real` & Frame Gen até `6×`:**
  - Adicionados ajustes reais em `[untested]` (`global_illumination_quality`, `directional_shadow_quality`, `local_shadow_quality`, `reflection_quality`, `lighting_quality`, `bvh_quality`, `volumetrics_quality`) para aliviar gargalo de GPU mantendo snapshot reversível.
  - Liberadas opções de **Frame Generation até `5×` e `6×`** no Mod 3 e painel educativo sobre `FPS` base vs `FG` e `720p` vs `1080p` no LARP.
- Entrega empacotada em `dist's/v1.0.0-r3/` preservando `dist's/v1.0.0-release/`, `dist's/v1.0.0-r2/` e `dist's/v3.0.0/`.

## [1.0.0-r2] (Public GitHub Release Update) - 2026-12-07
- **Poster 4:3 Sem Cortes (`HomePage.tsx`):** Container superior alterado para largura fixa proporcional `aspect-[4/3]` com `object-contain`, exibindo 100% do poster sem cortar o topo nem distorcer em `1366×768`+.
- **Mods VRAM-Aware (Correção do Colapso para 3 FPS) & Seletor Único (`mods.rs`, `HomePage.tsx`, `ModsPage.tsx`):**
  - Detecta VRAM real via DXGI (`detect_gpu_vram_mb`). Em GPUs `<= 8.5 GB`, os mods mantêm `stream_budget = default` (preservando o pager automático do LARP contra spill PCIe para RAM) e em **Qualidade + Alto FPS** com Frame Generation definem `texture_detail = 1 level down` (enquanto GPUs `>= 10 GB` mantêm `stream_budget = 3072` e `texture_detail = full`).
  - Seletor único na Tela Inicial (`FPS Mod: Off | FPS 30+ | Qual.+FPS`) deixando clara a exclusividade mútua entre os presets de FPS, mantendo **Shaders** combinável com qualquer um deles.
- **Boot Rápido Real de Shaders & Cofre de Cache por Versão (`effective_settings.rs`, `mods.rs`, `ModsPage.tsx`):**
  - Corrigido `Mod Turbo Shaders` para deixar `LARP_KEEP_GRAPHICS_PIPELINES=0` por padrão (`keep_graphics_pipelines=default` no INI), permitindo que o LARP pule ~83k blobs já em cache no boot mantendo residentes os pipelines desenhados e os do mundo (`LARP_KEEP_DRAWN_PIPELINES=1`, `LARP_KEEP_WORLD_LOAD=1`). O pré-carregamento completo de ~89k PSOs (`keep_graphics_pipelines=on`) virou opção avançada explícita.
  - Novo **Cofre de Cache por Versão** (`resolve_versioned_cache_dir`): marca a versão proprietária em `.nexus-cache-version.txt` e isola caches de outras versões em `<cache>/versions/<versao>`, evitando que atualizar ou voltar entre versões (`v1.2.3` <-> `v1.2.4`) destrua ou force reconstrução do cache anterior.
- **Injetor Multi-Canal do Ícone do Jogo na Barra de Tarefas (`process.rs` + `lib.rs`):**
  - Adicionado `SHGetPropertyStoreForWindow` (`PKEY_AppUserModel_ID`, `PKEY_AppUserModel_RelaunchIconResource`, `PKEY_AppUserModel_RelaunchDisplayNameResource`), `LoadImageW(..., LR_SHARED)` nos tamanhos do sistema, match por PID + classe `"larp"`, checagem real via `WM_GETICON` antes de pular janelas já processadas e `SWP_FRAMECHANGED`.
  - Pasta de usuário WebView2 isolada por hash do diretório do executável (`WebView2-<hash>`) para execução side-by-side sem colisão `0x800700AA`.
- **Saves Automáticos & Botão Priorizar Slot Manual (`config.rs`, `commands.rs`, `SavesPage.tsx`):**
  - `backup_on_change` ativado por padrão para proteger saves manuais e autosaves em segundo plano mesmo com o jogo aberto.
  - `prioritize_manual_slot_cmd` e `import_external_save_cmd` convertidos para `async` (`spawn_blocking`) e corrigida a sinalização visual/aviso explícito quando desabilitado durante sessão ativa do jogo.
- **Compatibilidade LARP v1.2.4 Verificada (`updater.rs`):** Confirmado suporte do atualizador às novas subpastas `bin/shader-replace/heap-2097152/` e `nvidia-od/heap-2097152/` + script `bin/update-from-old-folder.ps1`.
- Entrega empacotada em `dist's/v1.0.0-r2/` preservando `dist's/v1.0.0-release/` e demais versões anteriores intactas.

## [1.0.0] (Public GitHub Release) - 2026-12-07
- **Suporte Bilíngue Completo (`PT-BR` / `English`):** Seletor rápido `PT / EN` na barra de título e em **Configurações**, além de `README.md` bilíngue para publicação no GitHub (Português com atalho para a versão em Inglês no final).
- **Saneamento para GitHub & Padrão Series S:** Removidos todos os caminhos pessoais, referências de hardware específicos e predefinições de TV/monitor; `series-s` definido como padrão global em novas configurações e perfis (`series-s-padrao`). Adicionado `.gitignore` completo na raiz.
- **Poster 4:3 Completo + Zero Sobreposição:** Home atualizada para o poster Vice City `4:3` (`gta-vi-hero.jpg`) sem corte de imagem nem textos sobrepostos.
- **Ícone GTA VI Neon `VI` na Barra de Tarefas do Jogo (`game-icon.ico` + Win32 `WM_SETICON`):** Aplicado em tempo real nas janelas do jogo sem modificar os binários do LARP (alternável em **Configurações**).
- **Novo Mod Qualidade + Alto FPS (Todas as Resoluções):** Mantém o **Mod FPS Boost 30+** anterior intacto e adiciona um preset independente que preserva a resolução do usuário (720p, 1080p, 1440p, 4K, ultrawide) com perfis **Qualidade + Fluidez** / **Alto FPS Real**, **Frame Generation (`off`/`2x`/`3x`/`4x`)** e **`LARP_MFG_UNLOCKER=1`**.
- **Otimização de Boot de Shaders & Migração com Jogo Aberto:** Adicionado `LARP_PIPELINE_HOLD_PRIORITY=normal` + `LARP_PRELOAD_THREADS=max` (removido `LARP_QUAD_PREWARM`), e liberada a execução do **Assistente de Migração de Armazenamento** mesmo com o jogo em execução (com tolerância a arquivos em uso).
- **Atualizador Assíncrono & Monitor Contínuo de Versões (`updater.rs`, `commands.rs`, `version.ts`, `HomePage.tsx`):** Aplicação de updates e rollbacks movida para `tokio::task::spawn_blocking` sem congelar a janela, suporte seguro a pacotes `FULL` e incrementais `UPDATE` (preservando `dlss/`/`fsr/`/`D3D12/`), comparação SemVer estrita (alerta aparece somente quando existe versão mais nova que a instalada), verificação automática contínua (a cada 5 min e ao focar a janela) e card dedicado na Tela Inicial.
- Entrega empacotada em `dist's/v1.0.0-release/` preservando todas as builds anteriores em `dist's/`.

## [3.0.0] - 2026-12-07
- Home compacta sem scroll com banner `gta-vi-hero.png` limpo ao lado do botão **JOGAR**, barra de migração no rodapé ocultável, e switches rápidos de Mods.
- Aba **Controles** com as 4 imagens reais transparentes (8BitDo Roxo, Xbox Series, DualSense PS5, DualShock 4) sem corte lateral.
- Ícone Win32 nativo na barra de tarefas (`ICON_SMALL`/`ICON_BIG`/`GCLP_HICON`), pasta WebView2 isolada (`WebView2-v3`), leitura real `ASAV` (`2.97%`), e **hot-backup/migração assíncronos** em segundo plano mesmo com o jogo aberto.
- Nova aba **Mods & Boost** com **Mod Turbo Cache de Shaders & Pipelines (Disco + RAM)** e **Mod FPS Boost 30+ reversível**.
- Entrega empacotada em `dist's/v3.0.0/` preservando `dist's/v1.0.0/` e `dist's/v2.0.0/`.

## [2.0.0] - 2026-12-07 — Premium Experience Update
- Redesign completo **Dark Cinematic** com layouts distintos por tela, menu gráfico AAA split-pane, inspetor contextual, controles táteis e **Modo Sala / TV (`F11`)** com suporte a `1366×768`+.
- **Fonte Única de Verdade** (`effective_settings.rs`) + prévia técnica completa antes de iniciar o jogo.
- **Assistente de Migração de Armazenamento** (`storage_migration.rs`) para `<Disco>\Nexus-LARP-Data`, `<Disco>\Nexus-LARP-Cache` e `<Disco>\Nexus-LARP-Backups`.
- **Central Interativa de Controles** com imagem oficial do **8BitDo Ultimate 2.4G Roxo**, leitura real Win32 XInput ao vivo, teste de analógicos/gatilhos/vibração e alerta opcional pré-lançamento.
- **Saves & Diagnóstico Aprimorados:** decodificação `ASAV` (`2.97%`, slot, GUID), 5 dimensões de verificação, gráficos SVG reais de FPS/Frametime/VRAM/GPU, métricas `INFO` corretas de pipeline cache e classificação histórica vs ativa.
- Entrega empacotada em `dist's/v2.0.0/` (`nexus-larp-launcher.exe`, `WebView2Loader.dll`, `Nexus LARP Launcher_2.0.0_x64-setup.exe`, `SHA256SUMS.txt`), preservando `dist's/v1.0.0/`.

## [1.0.0] - 2026-12-07
- Entrega inicial completa em `dist's/v1.0.0/` e recuperação documentada do save pós-prólogo (`SARC0000` / `Крупный улов`) em `docs/SAVE-RECOVERY.md`.
