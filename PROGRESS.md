# PROGRESS — Nexus LARP Launcher

## 2026-12-08 — v1.0.1 (Auto-Update, Dualidade de Shaders, Discord RPC, RawInput & Anti-Flicker em `dist's/v1.0.1/` — Concluída)

### Entregas e Verificações Reais
- **Auto-Atualizador (`launcher_updater.rs`):** checa `ONeithan/Nexus-LARP-Launcher/releases/latest`, baixa e valida `PE/MZ` + `SHA-256`, substitui o exe principal e reinicia.
- **Dualidade de Shaders (`cache.rs`, `config.rs`, `process.rs`):** hardlink NTFS entre versões + pré-semeadura e botões na UI.
- **Discord Rich Presence (`discord_rpc.rs`, `HomePage.tsx`, `SettingsPage.tsx`):** pipes IPC nativos + toggle na Tela Inicial.
- **Controles & Texturas (`controller.rs`, `mods.rs`):** RawInput HID + XInput (`classifies_raw_hid_gamepads_by_vid_and_path`), orçamentos corrigidos para `stream_budget=2560` / `card_budget=6144` (sem pisca-pisca), suporte a `LARP_TRAINER` / `LARP_HDR`.
- **Artefato em `dist's/v1.0.1/`:** `Nexus-LARP-Launcher.exe` (`8.560.128` bytes · SHA-256 `62fe943b1847c5bec4d13d6a579f2536ce524ef4b9149ef35a4f1d9c43d368da`).
- **Verificações:** `cargo test` (`33/33 passed` em `0.74s`), `tsc && vite build` (`1631` módulos, `3.00s`), smoke test isolado Zero-AppData (`SMOKE_PID=16524`, `APPDATA_NEW_WEBVIEW2_COUNT=0`, `CFG_ISOLATE=False`, `CFG_AUTO_UPDATE_LAUNCHER=True`, `TITLE='Nexus LARP Launcher'`, `CLS_ICON=True`).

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
