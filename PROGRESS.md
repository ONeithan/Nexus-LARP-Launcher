# PROGRESS — Nexus LARP Launcher

## 2026-12-09 — v1.0.11 (Canal Experimental `v1.3.0-exp.1`, Auditoria Técnica V1.0.10, Game Picture, Multi-Monitor & 100% `en-US`)
- **Toolchain & Build Experimental Isolada (`v1.3.0-exp.1`):** configurada toolchain oficial isolada (`stable-x86_64-pc-windows-msvc 1.100.1`, `DXC v1.10.2611`, `LLVM 23.1.7`, `xwin 0.10.0` SDK `10.0.26100`, `PresentMon 2.6.1`) e compilado `larp.exe` (`18.168.320` bytes, SHA-256 `ac72f575f54c5b3b79d3414ad0eb2c0b3a06a3c5d14ab933ebed22b29d1186bb`) + `155` arquivos `shader-replace` no commit `1243a7b0` (PR `#2811` `038c34ec` + correções upstream pós-`v1.3.0`) em `engines\nexus-larp-exp\v1.3.0-exp.1\` sem alterar `v1.3.0` original. Testes unitários upstream aprovados.
- **Auditoria Técnica & Documentação ([`AUDIT_V10_TRACEABILITY.md`](docs/AUDIT_V10_TRACEABILITY.md), [`BENCHMARK_PROTOCOL_V11.md`](docs/BENCHMARK_PROTOCOL_V11.md), [`scripts/run-benchmark-matrix.ps1`](scripts/run-benchmark-matrix.ps1)):**
  - Confirmado em `play.log` real V1.0.10: `--stream-budget 3200` reduziu recusas de `21.871.167` para `2.200`, porém mundo aberto manteve `18.2–23.2 FPS` (`43.1–54.8 ms/frame`, `preparing 8.1–14.7 ms`, `79–82%` GPU busy) — por isso o benchmark A/B `v1.3.0` vs `v1.3.0-exp.1` sem FG permanece pendente de execução no jogo.
  - Corrigida medição de VRAM em 2º plano via PDH `\GPU Process Memory(*)\Local Usage` (`non_game_vram_mb > 4096 MB`), matemática exata de pixels (`+77.78%` / `-43.75%`), `auto_clamp_oversized_resolution = false` padrão, `LARP_WAIT_SPIN_US` opt-in (`0` padrão) e limiar calibrado do pager.
- **UX `v1.0.11`:** Modo **Game Picture** 100% controlável via gamepad (`GamePictureMode.tsx`), seletores independentes de monitor (Launcher/Jogo/Game Picture) c/ fallback primário, abertura sempre maximizada (`always_start_maximized`), spawn fora da GUI + foco único no jogo (sem conflito de cursor no Pause), cards de atualização LARP + Launcher na Home, banner de texturas confirmável por assinatura do log, escopo visual limpo AMD vs NVIDIA em Mods e **100% `en-US`** validado por `check-i18n.mjs --strict`.
- **Verificações:** `cargo test --lib` (`60 passed; 0 failed; 1 ignored`), `npx tsc --noEmit && npm run build` (`1635` módulos), `check-i18n.mjs --strict` (`exit 0`, `MISSING_IN_EN=0`, `UNTRANSLATED_TSX_HITS=0`), pacote final `dist's/v1.0.11/Nexus-LARP-Launcher.exe` (`9.017.344` bytes · `SHA256: f5ac69404b04b3baa8995121d2380d9868d0131db39640c3bfdf5475b01daff3`) e smoke test Zero-AppData aprovado (`WORKSPACE_CREATED=True`, `PORTABLE_WEBVIEW2=True`, `APPDATA_NEW_WEBVIEW2_COUNT=0`).

## 2026-12-09 — v1.0.10 (Nexus Adaptive Streaming, Hardware Intelligence, Failure Forensics & Nexus Project Manager — Concluída)
- **Diagnóstico real (`play.log`):** confirmadas **21.871.167 recusas do `larp_gpu::pager` em 60s** com `stream_budget` automático rebaixado para `2376 MB` (`auto_stream_budget = min(process, physical) / 3`) e `swap chain 2560x1440 on a 1920x1080 monitor` (+44% pixels extras, `6809 / 6870 MB` VRAM, ~21 FPS).
- **Hardware Intelligence (`hardware.rs`):** snapshot DXGI WDDM ao vivo (`IDXGIAdapter3::QueryVideoMemoryInfo` Local + Não-Local), topologia SMBIOS `Win32_PhysicalMemory` com detecção de Flex Mode assimétrico, link PCIe real (`nvidia-smi`), correção do contador pós-`taskkill` em `close_allowlisted_background_apps()` e aviso para `NVIDIA Overlay` que reabre automaticamente.
- **Nexus Adaptive Streaming & Modos (`adaptive_streaming.rs`, `config.rs`, `effective_settings.rs`, `mods.rs`):** 3 modos (`original`, `nexus_optimized`, `nexus_research`), 6 perfis de memória (`original`, `balanced`, `high_capacity`, `texture_integrity`, `max_native_perf`, `adaptive_x3d`), guarda de `>= 100 GB` livres no NVMe, ajuste adaptativo de `LARP_STREAM_BUDGET_MB` (`3000–3200 MB` em 8 GB saudável), clamp opcional de resolução para o monitor e flags de pesquisa (`LARP_CARD_TIMES=1`, `LARP_D3D12_DEBUG=1`).
- **Failure Forensics & Telemetria (`diagnostics.rs`, `DiagnosticsPage.tsx`):** separação estrita entre FPS Base Real e FPS Apresentado Estimado (FG), `P50/P95/P99/1% low`, `fg_requested` vs `fg_effective`, parser de `LARP_CARD_TIMES=1`, detectores de saturação do pager / supersampling mismatch e correlação de falhas (`0x887A0005`, `0x887A0006`, `0xC0000005`, IDs D3D12 `1047/1328/1356/1380/1417`).
- **Nexus Project Manager (`project_manager.rs`, `ProjectsPage.tsx`):** cadastro via URL GitHub/GitLab/Codeberg/Release ou diretório local, classificação binária real (`native_larp`, `adapted`, `independent`, `unknown`), cache de releases (15 min + fallback `403`/`429`), verificação SHA-256 + extração Zip-Slip-safe em `engines/<id>/<tag>/`, múltiplas versões/rollback sem afetar saves e manifests JSON declarativos.
- **Build, Testes & Smoke Test:** `cargo test --lib` (`58 passed; 0 failed; 1 ignored`), `npx tsc --noEmit && npm run build` (0 erros), `dist's/v1.0.10/Nexus-LARP-Launcher.exe` gerado com `8.971.776` bytes (`SHA256: b37861cb6804e98567750015b734fdc0c569a53ac0fc3ad65a087b2cc327d91b`) e smoke test isolado `--root` aprovado (`APPDATA_NEW_WEBVIEW2_COUNT=0`, `PORTABLE_WEBVIEW2=True`).
- **Limitação documentada (`Nexus Engine Experimental`):** compilação local de forks do `larp.exe` exige `dxc.exe` (Windows SDK) e `clang`/LLVM (ausentes no host); além disso, a correção upstream PR `#2811` (`038c34ec` para texturas pretas/piscando em NVIDIA) reside na branch `main` fora da tag `v1.3.0`. Documentado em `docs/ENGINE_CAPABILITIES.md` e `docs/RENDERING_INTEGRITY.md`.

## 2026-12-09 — v1.0.9 (Fix `object_detail_distance`, DLSS Preset E/K/M, Liberador VRAM 2º Plano, Desinstalar LARP, Inspetor Cruzado & Fix UI em `dist's/v1.0.9/` — Concluída)

### Entregas e Verificações Reais
- **+FPS Real & Qualidade (`mods.rs`, `effective_settings.rs`, `config.rs`, `hardware.rs`, `ModsPage.tsx`, `HomePage.tsx`):** corrigido `object_detail_distance` de `"0.85"` inválido para `"0.75"` / `"0.5"`; adicionado **`LARP_DLSS_PRESET=E`** automático em `<= 8.5 GB` para `Alto FPS Real` e `Ultra 40+ FPS` (com seletor `Auto | E | K | M`); criado **Monitor & Liberador de VRAM em 2º Plano** (via `nvidia-smi` + `sysinfo` com allowlist segura de apps gráficos pesados) em **Mods** + alerta rápido na **Home**.
- **Desinstalar / Instalação Limpa do LARP (`updater.rs`, `commands.rs`, `UpdatesPage.tsx`):** 3 modos seguros (`binaries_only`, `binaries_and_cache`, `full_reset`) sempre com backup prévio automático de saves e preservação de `storage/`.
- **Inspetor Dinâmico Cruzado & Correções Visuais (`GraphicsPage.tsx`, `StatusBadge.tsx`, `CachePage.tsx`, `ModsPage.tsx`):** barras **GPU / VRAM / CPU / Latência** recalculam dinamicamente pelo valor selecionado cruzando com GPU e `play.log`; corrigido selo espremido `1024 MiB ativo`, largura dos blobs e textos com markdown literal.
- **Artefato em `dist's/v1.0.9/`:** `Nexus-LARP-Launcher.exe` (`8.768.000` bytes · SHA-256 `1223cb72ada9b53b3e5ba93a1c6613a0f808d3921565036d789c9fe195876d8e`) + `SHA256SUMS.txt`.
- **Verificações:** `cargo test` (`48 passed / 0 failed / 1 ignored`, zero warnings, `0.81s`), `tsc && vite build` (`1633` módulos, `exit 0`), smoke test isolado Zero-AppData (`PRODUCT_VERSION=1.0.9`, `WORKSPACE_CREATED=True`, `PORTABLE_WEBVIEW2=True`, `APPDATA_NEW_WEBVIEW2_COUNT=0`, `CONFIG_HAS_DLSS_PRESET=True`).

---

## 2026-12-09 — v1.0.8 (Escudo Anti-2FPS 8 GB VRAM, 3 Canais Separados em Atualizações, Fix Loop Wizard Inicial & Splash Dinâmico em `dist's/v1.0.8/` — Concluída)

### Entregas e Verificações Reais
- **Escudo Anti-2FPS para GPUs `<= 8.5 GB` (`effective_settings.rs`, `mods.rs`, `commands.rs`, `ModsPage.tsx`):** diagnosticada em `play.log` a causa do travamento a `2.3 FPS` (`433–525 ms`) ao abrir o celular, dirigir ou entrar em 1ª pessoa (`5898 MB` no limite WDDM -> spill PCIe de `1203 MB` + `LARP_ONE_QUEUE=1` ativo em NVIDIA). Fixado `LARP_KEPT_MIPS_MB=128` em `<= 8.5 GB`, adicionado `bvh_quality=low` ao perfil `Qualidade + Fluidez`, aplicado `2 levels down` com FG `3×`–`6×`, desativado `LARP_ONE_QUEUE` em NVIDIA na migração `v1.0.8` e exibido aviso na aba `Mods`.
- **3 Canais Separados em Atualizações (`updater.rs`, `config.rs`, `commands.rs`, `UpdatesPage.tsx`, `FirstRunWizard.tsx`):** separados **`LarpCity (NVIDIA)`**, **`LarpCity (AMD Oficial)`** (`larpcity/larp`) e **`Fork larp-amd (iceboerg00)`** (`iceboerg00/larp-amd`) com caches individuais em disco e badges de origem.
- **Fix do Assistente Inicial & Splash Dinâmico (`config.rs`, `commands.rs`, `App.tsx`, `FirstRunWizard.tsx`, `WhatsNewModal.tsx`, `Sidebar.tsx`, `TitleBar.tsx`, `SettingsPage.tsx`):** persistido `initial_setup_completed`, espelhado `config.json` no workspace + Registro Windows (`HKCU\Software\NexusLARPLauncher\WorkspaceRoot`), corrigido splash `v1.0.5` -> `CURRENT_LAUNCHER_VERSION` (`1.0.8`) e incluído `WebView2Loader.dll` junto ao core no `payload.zip`.
- **Artefato em `dist's/v1.0.8/`:** `Nexus-LARP-Launcher.exe` (`8.723.456` bytes · SHA-256 `234b9d0195153201dc327c9d67d224654a6a5ba8fc27aa9d38a11678ae26d777`) + `SHA256SUMS.txt`.
- **Verificações:** `cargo test` (`46 passed / 0 failed / 1 ignored`, zero warnings), `tsc && vite build` (`1633` módulos, `exit 0`), smoke test isolado Zero-AppData (`PRODUCT_VERSION=1.0.8`, `WORKSPACE_CREATED=True`, `PORTABLE_WEBVIEW2=True`, `APPDATA_NEW_WEBVIEW2_COUNT=0`, `CONFIG_HAS_INIT_FLAG=True`).

---

## 2026-12-08 — v1.0.7 (LARP `v1.3.0` Ready NVIDIA/AMD, Limpeza LARP-Only, Zero-403 Cache GitHub, Perguntar antes de Atualizar & Discord 2 Estados em `dist's/v1.0.7/` — Concluída)

### Entregas e Verificações Reais
- **Análise `LARP v1.3.0` & Remoção UI Doomsday:** validado pacote `larp-v1.3.0-windows-FULL` (Defender `DEFENDER_EXIT=0`, SHA-256 `486050ec...4115c`); removida interface Doomsday mantendo o launcher 100% LARP (`NVIDIA & AMD`) e trazendo os novos flags nativos para o Booster (`LARP_OPT_SKIP_UNTOUCHED_LISTS=1`, `LARP_DSTORAGE_CACHE_GB`, `LARP_ONE_QUEUE=1` opt-in).
- **Canais Oficiais `larpcity/larp` + Cache Zero-403:** suporte a releases NVIDIA & AMD oficiais da `v1.3.0+` + fork `iceboerg00/larp-amd`, parser SHA-256 de blocos texto plano, cache em disco de 30 min com ETag `304`, fallback silencioso em `HTTP 403/429`, checagem automática saudável a cada 60 min e confirmação antes de atualizar o launcher.
- **Pause Seguro, Migração `profiles.json` & Discord 2 Estados:** `40+ FPS` sem chaves `When::Reset`, limpeza automática de `card_budget=6144`/`stream_budget=2000/2560` dentro do `profiles.json`, `Desempenho máximo` em `1664x936`, alerta Series X em 8 GB VRAM e Discord RPC diferenciando `"No Nexus LARP Launcher"` vs `"Jogando Grand Theft Auto VI"`.
- **Artefato em `dist's/v1.0.7/`:** `Nexus-LARP-Launcher.exe` (`8.718.848` bytes · SHA-256 `9c43bcf27cd6895f5e615b70dd69a87b7cfe01a353245f58609d192da5da6d29`) + `SHA256SUMS.txt`.
- **Verificações:** `cargo test` (`46 passed / 0 failed / 1 ignored`, zero warnings), `tsc && vite build` (`1633` módulos, `exit 0`), smoke test isolado Zero-AppData (`PRODUCT_VERSION=1.0.7`, `WORKSPACE_CREATED=True`, `PORTABLE_WEBVIEW2=True`, `APPDATA_NEW_WEBVIEW2_COUNT=0`).

---

## 2026-12-08 — v1.0.6 (Fim Definitivo de Texturas & Luz/Sombra Piscando + Auto-Limpeza em `dist's/v1.0.6/` — Concluída)

### Entregas e Verificações Reais
- **Causas-raiz comprovadas em `larp-main/` (`pager.rs:187`, `mips.rs:1742`, `settings.rs`) e logs reais:** `--card-budget 6144` forçava `auto_stream_budget = 6144 / 3 = 2048 MB` (gerando `9.330` recusas em 40 s); `LARP_KEPT_MIPS_MB=0` desligava o cache de mipmaps mesmo com Booster OFF; 5 chaves centrais de iluminação/GI/sombras geravam flicker; `grass_quality` era chave inválida e `bvh_quality=medium` elevava o padrão `low` do Series S; além disso, INIs/snapshots antigos da `v1.0.4`/`v1.0.5` persistiam após auto-update.
- **Correções (`mods.rs`, `effective_settings.rs`, `profiles.rs`, `commands.rs`, `ModsPage.tsx`, `WhatsNewModal.tsx`, `build.rs`):** `safe_card_budget_for_vram -> None`, `safe_kept_mips_mb_for_vram -> Option<u32>` (`None` em `<= 8.5 GB` para cache nativo adaptativo do LARP), remoção das 5 chaves de flicker + `grass_quality -> grass_lod` + `bvh_quality=medium`, e limpeza automática `sanitize_legacy_preset_artifacts` na abertura.
- **Artefato em `dist's/v1.0.6/`:** `Nexus-LARP-Launcher.exe` (`8.676.352` bytes · SHA-256 `5cc942d7ee8e95b7db57bb4873b895373e0c9f2499cd8a35d00ea2d73fb35e76`) + `SHA256SUMS.txt`.
- **Verificações:** `cargo test` (`44 passed / 0 failed / 1 ignored`, zero warnings), `tsc && vite build` (`1633` módulos, `exit 0`), smoke test isolado Zero-AppData (`PRODUCT_VERSION=1.0.6`, `WORKSPACE_CREATED=True`, `PORTABLE_WEBVIEW2=True`, `APPDATA_NEW_WEBVIEW2_COUNT=0`).

---

## 2026-12-08 — v1.0.5 (Zero Flicker `stream_budget = default`, Import Doomsday na Home & `doomsday.exe nvprofile` em `dist's/v1.0.5/` — Concluída)

### Entregas e Verificações Reais
- **Causa raiz real do pisca-pisca (`play.log.err` + `larp-main`):** `stream_budget=2048` gerou `60.359.725` recusas/min (~9 TB acumulados) mesmo com 2.77 GB livres, somado a 5 flags experimentais e 7 chaves `[untested]` agressivas.
- **Correções (`effective_settings.rs`, `mods.rs`, `cache.rs`, `HomePage.tsx`, `ModsPage.tsx`):** restaurado `stream_budget=default` (`1 level down` em 8 GB), removidas as 5 flags instáveis e as 7 chaves agressivas (resetadas para `"default"`), adicionado `doomsday.exe nvprofile` e banner 1-clique para importar Doomsday direto na Tela Inicial.
- **Artefato em `dist's/v1.0.5/`:** `Nexus-LARP-Launcher.exe` (`8.668.672` bytes · SHA-256 `415b078acf19c595f636c0f301f99606f5c676d700a73df33ffb76c58583f70f`) + `SHA256SUMS.txt`.
- **Verificações:** `cargo test` (`43 passed / 0 failed / 1 ignored`), `tsc && vite build` (`1633` módulos, `exit 0`), smoke test isolado Zero-AppData (`PRODUCT_VERSION=1.0.5`, `WORKSPACE_CREATED=True`, `PORTABLE_WEBVIEW2=True`, `APPDATA_NEW_WEBVIEW2_COUNT=0`).

---

## 2026-12-08 — v1.0.4 (Fix 8 GB VRAM Spill 30–45+ FPS Reais, Flags `v1.2.6-rc.2`, Doomsday NVIDIA Paralelo & Fix FSR/XeSS AMD em `dist's/v1.0.4/` — Concluída)

### Entregas e Verificações Reais
- **Causa raiz real de `15 (45) FPS` no `play.log.err` (GPU NVIDIA de 8 GB VRAM):** identificado spill de `1073 MB` para RAM compartilhada via PCIe + `43.9M/min` recusas de streaming por uso de `nv-profile 2048 MiB`, `texture_detail=1 level down`, `stream_budget=2560`, `3x FG` e tier `"quality"` em vez de `Ultra 40+ FPS`.
- **Correções VRAM 8 GB & Doomsday NVIDIA (`mods.rs`, `HomePage.tsx`, `CachePage.tsx`, `config.rs`, `effective_settings.rs`):** `Ultra 40+ FPS` em `<= 8.5 GB` passa a usar `2 levels down` + `stream_budget=2048` + FG inicial `Off`; **Cache & Shaders** destaca **`1024 MiB`** como recomendado oficial para 8 GB; `doomsday_audio_fix` e `doomsday_safe_queues` passam a opt-in na NVIDIA (mantidos automáticos em AMD); Booster atualizado com `LARP_WAIT_SPIN_US=50`, `LARP_PIPELINE_WAIT_MS=8`, `LARP_DSP_REVERB=0`, `LARP_NO_TEARING=1`.
- **Correção AMD FSR vs XeSS (`Az0uss`) & `save_graphics_settings` (`effective_settings.rs`, `commands.rs`, `config.rs`):** `amd_fg_backend` padrão alterado para `"fsr"`, `frame_generator = fsr` no INI não sofre override para `xess`, e `save_graphics_settings` usa `active_runtime_dir`.
- **Artefato em `dist's/v1.0.4/`:** `Nexus-LARP-Launcher.exe` (`8.668.160` bytes · SHA-256 `c7f310ae4078c10613d2e95be0a0fab239b2c0fea293f0cc1e41804b232ccae1`) + `SHA256SUMS.txt`.
- **Verificações:** `cargo test` (`43 passed / 0 failed / 1 ignored`), `tsc && vite build` (`1633` módulos, `exit 0`), smoke test isolado Zero-AppData (`PRODUCT_VERSION=1.0.4`, `WORKSPACE_CREATED=True`, `PORTABLE_WEBVIEW2=True`, `APPDATA_NEW_WEBVIEW2_COUNT=0`).

---

## 2026-12-08 — v1.0.3 (4 Runtimes, Modo Ultra 40+ FPS, Correções dos 10 Bug Reports Doomsday/AMD, Tradução EN 100%, Perfis S/X & "O que há de novo" em `dist's/v1.0.3/` — Concluída)

### Entregas e Verificações Reais
- **Auditoria de Segurança & 10 Bug Reports:** Windows Defender em `docs\Doomsday` (`DEFENDER_EXIT=0`, 0 ameaças), validação `Bonjour\mdnsNSP.dll` (`Valid`, `CN=Apple Inc.`), análise de `crashes*.log` + 10 `report*.zip` (`0x887A0006` copy queue, `0x887A0005` async compute/multi-queue, `amdxc64.dll` `0xc0000005`, `dlss` em AMD) e extração real de variáveis de ambiente em `doomsday.exe` / `larp-main`.
- **4 Projetos Unificados + Escudo Anti-Crash (`config.rs`, `effective_settings.rs`, `hardware.rs`, `diagnostics.rs`):** seletor na Home (`LARP | Doomsday` + `NVIDIA | AMD`), `doomsday_safe_queues` (`DOOMSDAY_COPIES_ON_GRAPHICS=1` + `DOOMSDAY_ONE_QUEUE=1`), `DOOMSDAY_STREAMLINE_DIR`, redirecionamento `dlss -> fsr` em GPU AMD, e detecção em `diagnostics.rs` de `doomsday-copy-queue-hang` e `amdxc64-access-violation`.
- **Modo `Ultra 40+ FPS` & Nexus Turbo Booster (`mods.rs`, `HomePage.tsx`, `ModsPage.tsx`):** tier `ultra_40fps` aliviando 36+ chaves pesadas (`async_compute_enabled=off`, `motion_blur=off`, RT, sombras, água, volumetria) + ativação automática do **Nexus Turbo Booster** (`LARP_CORES=fast`, `LARP_COPY_MEMO=1`, `LARP_QUAD_PREWARM=1`, `LARP_WAIT_SPIN_US=150`, `DOOMSDAY_CORES=fast`, `DOOMSDAY_FEED_MERGE=1`, `DOOMSDAY_SEND_ONCE=1`, `DOOMSDAY_WC_KEEP_MB`, `DOOMSDAY_DSTORAGE_CACHE_GB=8`, `DOOMSDAY_RECORD_SIDE=off`) e `active_runtime_dir` corrigido para mods funcionarem também no Doomsday.
- **Correções Feedback (`Az0uss`):** tradução 100% EN, **AMD Anti-Lag 2**, **Intel XeSS Frame Gen**, **Motion Blur**, **Ray Tracing** em lote, perfis contextuais (`Series S` vs `Series X`), botão live de rechecagem de controle e modal **"O que há de novo"**.
- **Artefato em `dist's/v1.0.3/`:** `Nexus-LARP-Launcher.exe` (`8.666.624` bytes · SHA-256 `f8fda92d6e265a2f659c1a40a45dcbc6f3383943523b7b6744a22ac61e74634a`) + `SHA256SUMS.txt`.
- **Verificações:** `cargo test` (`42 passed / 0 failed / 1 ignored`), `tsc && vite build` (`1633` módulos, `exit 0`), smoke test isolado Zero-AppData (`PRODUCT_VERSION=1.0.3`, `WORKSPACE_CREATED=True`, `PORTABLE_WEBVIEW2=True`, `APPDATA_NEW_WEBVIEW2_COUNT=0`, log `Nexus LARP Launcher v1.0.3 iniciado.`).

---

## 2026-12-08 — v1.0.2 (`iceboerg00/larp-amd`, Switcher `NVIDIA | AMD` & Otimizações Radeon em `dist's/v1.0.2/` — Concluída)

### Entregas e Verificações Reais
- **Canal Dual NVIDIA (`gamingwithhomie/larp`) vs AMD Radeon (`iceboerg00/larp-amd`):** `updater.rs`, `larp_install.rs`, `config.rs`, `commands.rs` com extração de subpasta aninhada, cópia de `xess/`, detecção via `CHANGELOG.md`/`.nexus-larp-release.json` e tratamento de HTTP 403 rate-limit.
- **Switcher `NVIDIA | AMD` & Pré-carregamento (`HomePage.tsx`, `UpdatesPage.tsx`, `FirstRunWizard.tsx`, `ModsPage.tsx`, `effective_settings.rs`, `mods.rs`):** alternância direta na Tela Inicial pré-configurando `settings.ini` (`fsr` vs `dlss`), `LARP_COMPILER_GUARD=1`, `LARP_PIPELINE_HOLD=drawn`, `LARP_XESS_PATH` + `LARP_XESS_FG`, `LARP_FRAME_GENERATOR=fsr` e `LARP_ANTILAG2=1`.
- **Artefato em `dist's/v1.0.2/`:** `Nexus-LARP-Launcher.exe` (`8.595.456` bytes · SHA-256 `5b208c35ded66443ed0eadb04e31186a7d94f66a05b3e4a875e961c283ee3423`).
- **Verificações:** `cargo test` (`38 passed / 0 failed / 1 ignored`), `tsc && vite build` (`1631` módulos), smoke test isolado Zero-AppData (`SMOKE_PID=37048`, `PRODUCT_VERSION=1.0.2`, `APPDATA_NEW_WEBVIEW2_COUNT=0`, `TITLE='Nexus LARP Launcher'`, `CLS_ICON=True`).

---

## 2026-12-08 — v1.0.1 Rebuild Limpo (Correções `Stop Session`, `JOGAR`, Discord RPC + Recursos v1.0.1 em `dist's/v1.0.1/` — Concluída)

### Entregas e Verificações Reais
- **Correções Críticas no Rebuild:** `is_larp_game_process` ignorando `larp.exe config`/`nv-profile` (`process.rs`) + cache 60s (`larp_install.rs`); `recover_game_dir_from_larp_dir` (`config.rs`, `commands.rs`) + banner explicativo e barra `FPS Mod` sem corte (`HomePage.tsx`); `DEFAULT_DISCORD_APP_ID = "1445160676522856458"` automático com checagem real de `ERROR` no pipe IPC (`discord_rpc.rs`, `live_discord_ipc_handshake_and_set_activity` passou em `0.44s`).
- **Auto-Atualizador (`launcher_updater.rs`):** checa `ONeithan/Nexus-LARP-Launcher/releases/latest`, baixa e valida `PE/MZ` + `SHA-256`, substitui o exe principal e reinicia.
- **Dualidade de Shaders (`cache.rs`, `config.rs`, `process.rs`):** hardlink NTFS entre versões + pré-semeadura e botões na UI.
- **Controles & Texturas (`controller.rs`, `mods.rs`):** RawInput HID + XInput (`classifies_raw_hid_gamepads_by_vid_and_path`), orçamentos corrigidos para `stream_budget=2560` / `card_budget=6144` (sem pisca-pisca), suporte a `LARP_TRAINER` / `LARP_HDR`.
- **Artefato em `dist's/v1.0.1/`:** `Nexus-LARP-Launcher.exe` (`8.573.440` bytes · SHA-256 `a559e73c79a6398cec6aadbc3a3382a8c730fda8ad2ff5b04dfe098804decfc4`).
- **Verificações:** `cargo test` (`35/35 passed` + `1/1 live Discord IPC`), `tsc && vite build` (`1631` módulos, `2.88s`), smoke test isolado Zero-AppData (`SMOKE_PID=39192`, `PRODUCT_VERSION=1.0.1`, `APPDATA_NEW_WEBVIEW2_COUNT=0`, `WORKSPACE_CREATED=True`, `TITLE='Nexus LARP Launcher'`, `CLS_ICON=True`).

---

## 2026-12-08 — v1.0.0-r6 (Zero-AppData & Criação Imediata de `Nexus-LARP` em `dist's/v1.0.0-r6/` — Concluída)

### Entregas e Verificações Reais
- **Bootstrapper Zero-AppData (`launcher/standalone-exe/src/main.rs`):**
  - Na primeira execução abre seletor nativo (`IFileOpenDialog`) pedindo onde criar `Nexus-LARP`; extrai o runtime e grava tudo (`larp\`, `data\`, `cache\`, `backups\`, `launcher\`) lá dentro sem usar `%LOCALAPPDATA%`.
  - Artefato em `dist's/v1.0.0-r6/`: `Nexus-LARP-Launcher.exe` (`8.502.272` bytes · SHA-256 `a4f05d9dcd6f7ead18331fb838651487ddf7bac73c3c855701b9f4f8de8fbd24`).
- **Verificações:** `cargo test` (`26/26 passed` em `0.72s`), `tsc && vite build` (`1631` módulos, `2.70s`), smoke test isolado Zero-AppData (`SMOKE_PID=19848`, `APPDATA_NEW_WEBVIEW2_COUNT=0`, `LOCAL_WEBVIEW2_COUNT=1`, `TITLE='Nexus LARP Launcher'`, `CLS_ICON=True`).

---

## 2026-12-08 — v1.0.0-r5 (Standalone Single-EXE & Limpeza de Marca em `dist's/v1.0.0-r5/` — Concluída)

### Entregas e Verificações Reais
- **Executável Único Standalone (`launcher/standalone-exe/`):**
  - `Nexus-LARP-Launcher.exe` (`8.476.160` bytes · SHA-256 `545b590f693ee1615a36318a60bc78f9e13d9b0c75c75320148f857e6089fbda`) — arquivo único sem instalador e sem DLLs externas, com extração atômica em `%LOCALAPPDATA%\NexusLARPLauncher\runtime\<hash>\`.
- **Remoção Total de Marca/Empresa Secundária (`0` ocorrências):** UI, metadados, `LICENSE`, `README.md`, código Rust/TS e docs limpos; configurações locais migradas para `%LOCALAPPDATA%\NexusLARPLauncher`.
- **Git Repo Inicializado (`main`) & Verificações:** `cargo test` (`25/25 passed` em `0.69s`), `tsc && vite build` (`1631` módulos, `2.68s`), smoke test em pasta isolada vazia (`SMOKE_PID=21956`, `HWND=4981412`, `TITLE='Nexus LARP Launcher'`, `CLS_ICON=True`).

---

## 2026-12-08 — v1.0.0-r4 (GitHub Public Release Final em `dist's/v1.0.0-r4/` — Concluída)

### Entregas e Verificações Reais
- **Assistente Guiado `Nexus-LARP` & Instalação Limpa (`FirstRunWizard.tsx`, `commands.rs`, `updater.rs`):**
  - Na 1ª execução sem config prévia, cria `<Raiz>\Nexus-LARP\{larp, data, cache, backups}` e permite baixar/instalar qualquer versão oficial `FULL` do LARP direto pelo launcher mantendo saves/caches/backups separados.
- **Filtro "Mostrar AMD/Linux" Corrigido (`UpdatesPage.tsx`, `version.ts`):**
  - Releases AMD e Linux marcados como pré-lançamento no upstream agora aparecem imediatamente ao ativar o filtro.
- **Ícone `N` Corrigido (`launcher/src-tauri/icons/`):**
  - Ícone regenerado e verificado visualmente com `N` orientado corretamente (`icon.ico` + PNGs).
- **README com Galeria de 10 Prints (`docs/screenshots/`) & Saneamento Total:**
  - `FULL_REPO_LEAKS=0` em todos os arquivos rastreáveis pelo GitHub.
- **Artefatos em `dist's/v1.0.0-r4/`**:
  - `Nexus LARP Launcher_1.0.0_x64-setup.exe` (`6.883.216` bytes · SHA-256 `fb8697fe64b5b3e5cf62a7edef8b96424b5b237631a6859d2d67cd9adf571fcb`)
  - `Nexus-LARP-Launcher-v1.0.0-windows-portable.zip` (`7.967.912` bytes · SHA-256 `eb8ec35eb32b9190d6ed572abe167063fe5411ca0f9c5a748ee1c0e2491667fc`)
  - `nexus-larp-launcher.exe` (`14.586.368` bytes · SHA-256 `ae136dce60f3dbd7c25eeb3c6293c094789dab6699d37cf22aab309a3841ad3a`)
  - `WebView2Loader.dll` (`160.880` bytes · SHA-256 `86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5`)
  - `SHA256SUMS.txt`
- **Verificações:** `cargo test` (`25/25 passed` em `1.27s`), `tsc && vite build` (`1631` módulos, 0 erros), `npm run tauri build` (`exit 0`), `FULL_REPO_LEAKS=0` e smoke test isolado (`SMOKE_PID=41460`, `TITLE=Nexus LARP Launcher`, `CLS_ICON=True`).

---

## 2026-12-07 — v1.0.0-r3 (Release Update em `dist's/v1.0.0-r3/` — Concluída)

### Entregas e Verificações Reais
- **Escudo VRAM Anti-2FPS (`effective_settings.rs`, `mods.rs`, `ModsPage.tsx`):**
  - Corrigido `LARP_KEPT_MIPS_MB` (que aloca **VRAM**, não RAM): travado automaticamente em **`0` MB** em GPUs `<= 8.5 GB`.
  - Mods de FPS em GPUs `<= 8.5 GB` agora aplicam **`card_budget = 5632`** (`--card-budget 5632`) + **`stream_budget = 1792`** (`--stream-budget 1792`) + `1 level down` com FG para evitar eviction permanente do WDDM (~2 FPS) em cenas pesadas e minigames.
- **Qualidade 720p & Nitidez Válida (`mods.rs`, `ModsPage.tsx`):**
  - Corrigido `upscaler_sharpening = "0.25"` (ignorado pelo LARP) para `"0.4"` em `1280x720` e `"0.3"` nas demais resoluções.
  - Em `1280x720`, o Mod 3 agora seleciona **`ultra quality`** (`quality`) ou **`quality`** (`high_fps`).
- **Ganhos Reais de GPU em `Alto FPS Real` & FG até `6×` (`mods.rs`, `ModsPage.tsx`):**
  - Adicionados ajustes reversíveis de `global_illumination_quality`, `directional_shadow_quality`, `local_shadow_quality`, `reflection_quality`, `lighting_quality`, `bvh_quality` e `volumetrics_quality` para reduzir carga de GPU.
  - Seletor Frame Generation expandido até **`5×` e `6×`** + painel explicativo no `ModsPage.tsx`.
- **Artefatos em `dist's/v1.0.0-r3/`** (`v1.0.0-r2/` e `v1.0.0-release/` preservadas intactas):
  - `nexus-larp-launcher.exe` (`14.578.176` bytes · SHA-256 `33fac106e82e63a0dd902a5e00204b1e57689662566e7685aeeed14643cb350f`)
  - `Nexus LARP Launcher_1.0.0_x64-setup.exe` (`6.882.601` bytes · SHA-256 `e5e015b83e03781dbb22eed2ec43e72d9682b6a9bc88cbfaf7175e51bc4385dd`)
  - `WebView2Loader.dll` (`160.880` bytes · SHA-256 `86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5`)
  - `SHA256SUMS.txt`
- **Verificações:** `cargo test` (`24/24 passed` em `1.00s`), `tsc && vite build` (`0` erros), `npm run tauri build` (`exit 0`), `CODE_AND_PUBLIC_DOCS_LEAKS=0` e smoke test isolado (`SMOKE_PID=12360`, `TITLE=Nexus LARP Launcher`, `CLS_ICON=True`).

---

## 2026-12-07 — v1.0.0-r2 (Release Update em `dist's/v1.0.0-r2/` — Concluída)

### Entregas e Verificações Reais
- **Poster `4:3` & Seletor de Mods (`HomePage.tsx`, `ModsPage.tsx`):**
  - Container da capa ajustado para `aspect-[4/3]` (`lg:w-[356px] xl:w-[384px]`) com `object-contain` para exibir 100% do poster sem cortar o topo.
  - Seletor único `FPS Mod: Off | FPS 30+ | Qual.+FPS` deixando clara a exclusividade mútua entre os dois presets FPS enquanto **Shaders** combina com ambos.
- **Correção da Queda a 3 FPS (`hardware.rs`, `mods.rs`):**
  - Adicionada detecção DXGI de VRAM (`detect_gpu_vram_mb`): em GPUs `<= 8.5 GB`, os mods mantêm `stream_budget = default` e `texture_detail = 1 level down` quando Frame Generation está ativo, evitando spill D3D12 para a RAM via PCIe.
- **Boot Rápido Real de Shaders & Cofre por Versão (`effective_settings.rs`, `mods.rs`):**
  - `Mod Turbo Shaders` agora mantém `LARP_KEEP_GRAPHICS_PIPELINES=0` / `keep_graphics_pipelines=default` por padrão (opt-in para pré-carga total dos ~89k PSOs), permitindo pular ~83k blobs em cache no boot sem abrir mão de `LARP_KEEP_DRAWN_PIPELINES=1` + `LARP_KEEP_WORLD_LOAD=1`.
  - Adicionado **Cofre de Cache por Versão** (`<cache>/versions/<ver>`) com `.nexus-cache-version.txt` para preservar caches separados ao trocar entre versões do LARP.
- **Ícone do Jogo via Shell Property Store (`process.rs`, `lib.rs`):**
  - Aplicado `SHGetPropertyStoreForWindow` (`PKEY_AppUserModel_RelaunchIconResource` + `AUMID`), `LoadImageW(..., LR_SHARED)` e validação `WM_GETICON`; pasta WebView2 isolada por hash do executável (`WebView2-<sha256>`).
- **Saves Automáticos & Botão Priorizar (`config.rs`, `commands.rs`, `SavesPage.tsx`):**
  - `backup_on_change = true` por padrão, `prioritize_manual_slot_cmd` / `import_external_save_cmd` assíncronos em `spawn_blocking`, e estado desabilitado visível com aviso quando o jogo está aberto.
- **Artefatos em `dist's/v1.0.0-r2/`** (`dist's/v1.0.0-release/` preservada intacta):
  - `nexus-larp-launcher.exe` (`14.575.104` bytes · SHA-256 `35d76f32178c3669600c9493823424c24f73a872a80d6a92f62c7d30b6091054`)
  - `Nexus LARP Launcher_1.0.0_x64-setup.exe` (`6.883.092` bytes · SHA-256 `8fe7bc9cdaebc2feb54e0aed697823c42cd2a743e8cfad317b7617447447675a`)
  - `WebView2Loader.dll` (`160.880` bytes · SHA-256 `86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5`)
  - `SHA256SUMS.txt`
- **Verificações:** `cargo test` (`24/24 passed`), `tsc && vite build` (`0` erros), `npm run tauri build` (`exit 0`), `.gitignore` auditado, e smoke test isolado (`SMOKE_PID=35856`, `TITLE=Nexus LARP Launcher`, `CLS_ICON=True`).

---

## 2026-12-07 — v1.0.0 (Public GitHub-Ready Release — Concluída)

### Entregas e Verificações Reais
- **Visual & Bilíngue (`HomePage.tsx`, `TitleBar.tsx`, `SettingsPage.tsx`, `i18n/`):**
  - Banner Vice City `4:3` (`gta-vi-hero.jpg`) exibido inteiro sem corte ao lado do painel de lançamento + switches rápidos dos 3 Mods.
  - Internacionalização completa `pt-BR` / `en-US` com alternador instantâneo `PT / EN` no topo e em Configurações.
- **Atualizador Assíncrono & Monitor Contínuo (`updater.rs`, `commands.rs`, `version.ts`, `App.tsx`, `HomePage.tsx`, `UpdatesPage.tsx`):**
  - Extração ZIP, backup pré-update, rollback e troca de binários movidos para `tokio::task::spawn_blocking` sem congelar a UI; staging seguro para pacotes incrementais `UPDATE` (preservando `dlss/`, `fsr/`, `D3D12/`, `SDL3.dll`) e `FULL`.
  - Comparação estrita via SemVer (`isNewerVersion`), verificação automática contínua (abertura, foco após 2 min e a cada 5 min, configurável em **Configurações**) e **campo dedicado na Tela Inicial**.
- **Ícone do Jogo na Barra de Tarefas (`process.rs`, `icons/game-icon.ico`):**
  - Gerado `game-icon.ico` transparente em 7 resoluções (`16..256 px`, `95.110` bytes) a partir do logo neon `VI`, aplicado automaticamente via Win32 `WM_SETICON` às janelas abertas do jogo.
- **Mods & Startup Pipeline (`mods.rs`, `ModsPage.tsx`, `effective_settings.rs`):**
  - Adicionado **Mod Qualidade + Alto FPS (Todas as Resoluções)** mantendo **Mod FPS Boost 30+** intacto, com perfis `quality` / `high_fps`, FG `2×/3×/4×` e `LARP_MFG_UNLOCKER=1`.
  - Turbo Cache ajustado com `LARP_PIPELINE_HOLD_PRIORITY=normal` e `LARP_PRELOAD_THREADS=max` (sem `LARP_QUAD_PREWARM=1`).
- **Migração ao Vivo & Saneamento GitHub:**
  - Migração de armazenamento liberada com o jogo aberto (`storage_migration.rs`), `series-s` padronizado globalmente, zero referências pessoais (`SANITIZATION_CLEAN=True`), `.gitignore` e `README.md` bilíngue (PT com aviso e seção EN no final).
- **Artefatos em `dist's/v1.0.0-release/`:**
  - `nexus-larp-launcher.exe` (`14.524.416` bytes · SHA-256 `b84482f4b49690c99c6b8b9f026a66dd80f132bef18ce868f835071d482ca121`)
  - `Nexus LARP Launcher_1.0.0_x64-setup.exe` (`6.870.118` bytes · SHA-256 `778f16397b646904eec99105c354f2b0ca2ac9213ad2ad374ba2859fc2361bf3`)
  - `WebView2Loader.dll` (`160.880` bytes · SHA-256 `86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5`)
  - `SHA256SUMS.txt` (`284` bytes)
- **Verificações:** `cargo test` (`21/21 passed`), `tsc && vite build` (`0` erros), `npm run tauri build` (`exit 0`), auditoria de saneamento (`0 leaks`) e smoke test (`SMOKE_PID=25012`, `TITLE=Nexus LARP Launcher`, `ICON_SMALL=True`, `ICON_BIG=True`, `CLS_ICON=True`).
