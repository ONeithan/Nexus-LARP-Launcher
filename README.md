# Nexus LARP Launcher

<p align="center">
  <img src="docs/screenshots/01-home.png" alt="Nexus LARP Launcher — Tela Inicial" width="100%" />
</p>

> 🇧🇷 **Guia em Português abaixo** · 🇺🇸 **English version at the bottom of this page** — [Jump to English README](#english-version)

**Nexus LARP Launcher** é um launcher desktop leve e moderno para Windows (Tauri 2 + Rust + React) feito para configurar, otimizar e jogar usando a camada de compatibilidade **LARP** — **sem instalar nada no PC e sem editar `.ini` ou `.cmd` manualmente.**

> **Aviso de propriedade e segurança:** Este repositório contém apenas o código-fonte do Nexus LARP Launcher. Ele **não** inclui binários compilados do LARP nem arquivos proprietários de jogos. O projeto upstream **LARP** pertence aos seus respectivos autores sob licença `GPL-3.0-or-later`.

---

## Como Baixar e Usar (Para Jogadores — Sem Código!)

Você **não precisa compilar nada nem instalar Python/Rust/Node**. Siga os 3 passos:

1. Vá na aba [**Releases**](../../releases) aqui ao lado no GitHub e baixe o único arquivo:
   - **`Nexus-LARP-Launcher.exe`** — Executável único e independente (**não instala nada e não grava arquivos pesados em `AppData`**).
2. **Na primeira abertura, escolha onde criar a pasta `Nexus-LARP`:**
   - Logo ao dar dois cliques no `.exe`, o Windows abre a janela pedindo **em qual disco/pasta** você quer criar **`Nexus-LARP`** (coloque **no mesmo HD/SSD onde está o jogo**!).
   - Tudo fica guardado ali dentro — zero arquivos espalhados pelo sistema:
     - `Nexus-LARP\larp\` — Binários da versão do LARP que você escolher
     - `Nexus-LARP\data\` — Seus **saves** e configurações persistentes (nunca perdidos ao atualizar!)
     - `Nexus-LARP\cache\` — Shaders e pipelines (isolados por versão do LARP)
     - `Nexus-LARP\backups\` — Backups automáticos versionados
     - `Nexus-LARP\launcher\` — Configurações, logs e runtime do próprio launcher
   - Das próximas vezes, basta clicar em `Nexus-LARP-Launcher.exe` e ele abre direto!
3. Selecione a **pasta do jogo**, clique em **Baixar e Instalar** para instalar a versão oficial do LARP desejada (com verificação SHA-256 automática), ajuste **FPS/Resolução** se quiser, e clique em **JOGAR**!

> **Dica de Portabilidade:** Se mover a pasta `Nexus-LARP` para outro disco ou PC, basta colocar `Nexus-LARP-Launcher.exe` dentro ou ao lado dela que tudo continua funcionando automaticamente.  
> **Aviso do Windows SmartScreen:** Como este é um projeto open-source sem certificado pago, o Windows pode exibir *"O Windows protegeu o computador"* na primeira execução. Clique em **Mais informações → Executar assim mesmo**.

---

## Principais Recursos

- **Interface Bilíngue (`PT` / `EN`) Completa + Modal "O que há de novo":** Tradução 100% nas abas (`Graphics`, `Diagnostics`, `Controls`, `Profiles`, `Saves`, `Cache`, `Updates`, `TitleBar`) sem textos misturados e modal automático **"O que há de novo"** ao atualizar o launcher.
- **4 Projetos Unificados (`LARP NVIDIA/AMD` + `Doomsday NVIDIA/AMD`):** Alternância rápida na **Tela Inicial** entre os runtimes **LARP** e **Doomsday (`0.7.1+`)** e os canais **NVIDIA** e **AMD**, mantendo saves, cache e `settings.ini` compartilhados + importação de `.zip`/pasta do Doomsday em **Atualizações** e pré-compilação de pipelines.
- **Nexus Turbo Booster Unificado (`NVIDIA & AMD`) + Modo `Ultra 40+ FPS` (Zero Flicker) + Doomsday 1-Clique na Home:** Modo **`Ultra 40+ FPS`** calibrado para **8 GB+** sem pisca-pisca (`stream_budget = default`, `texture_detail = 1 level down`, zero chaves agressivas de VRS/culling/async-compute) + flags estáveis (`LARP_CORES=fast`, `LARP_DSP_REVERB=0`, `LARP_AUDIO_LOCK=1`, `LARP_OPT_RELEASE_HELD=1`, `LARP_XMA_PRIORITY=1`, `LARP_DSTORAGE_STAGING_MB=64`) e flags Doomsday (`DOOMSDAY_CORES=fast`, `DOOMSDAY_FEED_MERGE=1`, `DOOMSDAY_SEND_ONCE=1`, `DOOMSDAY_WC_KEEP_MB`, `DOOMSDAY_DSTORAGE_CACHE_GB=8`, `DOOMSDAY_STREAMLINE_DIR`), importação 1-clique do Doomsday direto na Tela Inicial, suporte a `doomsday.exe nvprofile`, paralelismo multi-fila nativo na NVIDIA, Escudo AMD automático e redirecionamento `dlss -> fsr`.
- **Perfis Contextuais (Series S vs Series X) & Gráficos Completos:** Presets separados por console (`Qualidade gráfica — Series S` no Series S; `Series X Padrão` e `Qualidade gráfica — Series X` no Series X), toggle em lote de **Ray Tracing**, **Motion Blur** e botão **"Verificar novamente"** funcional no aviso de controle.
- **Detecção Real de Builds `larp-amd` / `Doomsday`:** Lê `BUILD.txt`, `CHANGELOG.md`, `VERSION.txt`, `README.md`, nome da pasta e `--version`, exibindo todas as releases AMD diretamente na lista de atualizações.
- **Auto-Atualização do Próprio Launcher (`ONeithan/Nexus-LARP-Launcher`):** Verifica automaticamente novas versões no GitHub, baixa com verificação SHA-256 e reinicia o `Nexus-LARP-Launcher.exe` sem precisar baixar manualmente do navegador.
- **Dualidade Inteligente de Shaders & Pipelines:** Compartilha/unifica por hardlink NTFS (`0` espaço extra) shaders e blobs compatíveis entre versões do LARP, evitando recompilações desnecessárias ao atualizar ou testar pré-releases.
- **Alternância `NVIDIA | AMD` (`iceboerg00/larp-amd`) com 1 Clique:** Troque direto pela **Tela Inicial**, **Assistente Inicial** ou **Atualizações** entre o canal oficial **NVIDIA (`gamingwithhomie/larp`)** e o fork otimizado para **AMD Radeon (`iceboerg00/larp-amd`)**, já deixando `settings.ini` (`FSR`/`XeSS`), `LARP_COMPILER_GUARD=1`, `LARP_PIPELINE_HOLD=drawn` e `LARP_ANTILAG2` pré-configurados.
- **Discord Rich Presence Automático:** Exibe `Jogando Grand Theft Auto VI` no Discord **sem precisar criar App ID manualmente** (usa o ID oficial integrado, mantendo campo opcional para arte customizada) e com botão liga/desliga direto na **Tela Inicial**.
- **Padrão Xbox Series S & Escudo VRAM Anti-Flicker:** Assume `series-s` por padrão e, em GPUs de `<= 8,5 GB` de VRAM, utiliza `stream_budget = default` sem `--card-budget 6144` (evitando redução automática para `2048 MB`), mantém o cache de mipmaps adaptativo nativo do LARP (sem forçar `LARP_KEPT_MIPS_MB=0`) e aplica redução segura de textura com Frame Generation + limpeza automática de INIs antigos na abertura para evitar tanto travamentos de VRAM quanto texturas/luzes piscando.
- **Mods Reais Integrados (`Mods & Boost`):**
  - **Mod Qualidade + Alto FPS (Todas as Resoluções):** Preserva 720p/1080p/1440p/4K/ultrawide com DLSS otimizado por resolução, **Frame Generation `2×` a `6×`**, `Qualidade + Fluidez` / `Alto FPS Real` e snapshot automático reversível.
  - **Mod FPS Boost 30+ (720p):** Preset focado em máxima folga de GPU/CPU com snapshot reversível.
  - **Mod Turbo Shaders & Suporte `v1.2.6+`:** Boot rápido (`LARP_KEEP_GRAPHICS_PIPELINES=0` por padrão para pular blobs já em cache), `LARP_KEEP_DRAWN_PIPELINES=1`, `LARP_KEEP_WORLD_LOAD=1`, `LARP_PRELOAD_THREADS=max`, `LARP_TRAINER=1` e `LARP_HDR=1` opcional.
- **Controles Sem Falso-Desconectado (Win32 RawInput + XInput) & Modo TV (`F11`):** Detecta instantaneamente controles ativos e em standby/HID (8BitDo Ultimate, Xbox Series, DualSense, DualShock 4) + teste de vibração ao vivo.
- **Atualizador Completo (NVIDIA, `larp-amd` e Linux):** Suporte nativo ao repositório **`iceboerg00/larp-amd`** com extração inteligente, detecção automática de versão via `CHANGELOG.md`, verificação SHA-256 e rollback automático ao trocar de versão.

---

## Galeria de Telas

| Configurações Gráficas | Controles & XInput |
| :---: | :---: |
| ![Gráficos](docs/screenshots/02-graphics.png) | ![Controles](docs/screenshots/03-controls.png) |
| **Mods & Otimizações Reais** | **Perfis de Execução** |
| ![Mods](docs/screenshots/04-mods.png) | ![Perfis](docs/screenshots/05-profiles.png) |
| **Gerenciador de Saves & Backups** | **Cache, Pipelines & Shader Heap** |
| ![Saves](docs/screenshots/06-saves.png) | ![Cache](docs/screenshots/10-cache.png) |
| **Central de Atualizações do LARP** | **Diagnóstico & Telemetria Real** |
| ![Atualizações](docs/screenshots/07-updates.png) | ![Diagnóstico](docs/screenshots/08-diagnostics.png) |
| **Configurações do Launcher** | **Tela Inicial Compacta** |
| ![Configurações](docs/screenshots/09-settings.png) | ![Início](docs/screenshots/01-home.png) |

---

<details>
<summary><strong>Para Desenvolvedores: Como Compilar a partir do Código-Fonte</strong> (jogadores comuns não precisam fazer isso)</summary>

Se você é programador e quer alterar o código-fonte do launcher e gerar seu próprio `.exe` único:

### Pré-requisitos
- Windows 10/11 (x64)
- [Node.js](https://nodejs.org/) 20+ e `npm`
- [Rust toolchain](https://rustup.rs/) (`stable-x86_64-pc-windows-gnu` ou `msvc`) + Microsoft Edge WebView2 Runtime

### Comandos
```powershell
cd launcher
npm install
powershell -ExecutionPolicy Bypass -File scripts\build-standalone.ps1
```

Para rodar a suíte de testes unitários do backend Rust:
```powershell
cd launcher\src-tauri
cargo test
```

</details>

---

## English Version

> 🇧🇷 [Voltar para o topo em Português](#nexus-larp-launcher)

**Nexus LARP Launcher** is a lightweight, modern Windows desktop launcher (Tauri 2 + Rust + React 19 + TypeScript + Tailwind CSS v4) made to configure, optimize, and launch **LARP** — **no installation needed and no manual `.ini` or `.cmd` editing.**

> **Legal & Integrity Notice:** This repository contains launcher source code only. It does **not** distribute LARP binaries or proprietary game files. Upstream **LARP** belongs to its respective authors under `GPL-3.0-or-later`.

### Quick Start (For Players — No Coding Needed)

1. Go to the [**Releases**](../../releases) page on GitHub and download the single file:
   - **`Nexus-LARP-Launcher.exe`** — Self-contained single executable (**zero installer and zero heavy files in `AppData`**).
2. **On your very first double-click, choose where to create `Nexus-LARP`:**
   - Pick **which drive/folder** will hold **`Nexus-LARP`** (choose the **same SSD/HDD as your game**!).
   - Everything lives cleanly inside that single folder:
     - `Nexus-LARP\larp\` — Selected LARP version binaries
     - `Nexus-LARP\data\` — Persistent **saves** and `settings.ini` (untouched across LARP updates)
     - `Nexus-LARP\cache\` — Shaders and PSO pipeline caches (isolated per LARP version)
     - `Nexus-LARP\backups\` — Automatic versioned save backups
     - `Nexus-LARP\launcher\` — Launcher config, logs, and extracted runtime
   - Every launch after that opens straight away with zero prompts!
3. Select your **game folder**, install any official LARP release inside the wizard (or **Updates**), pick your resolution/mod profile, and click **PLAY**.

> **Portability Tip:** If you move `Nexus-LARP` to another drive or PC, place `Nexus-LARP-Launcher.exe` inside or right next to it and everything works automatically without setup.  
> **Windows SmartScreen Notice:** Because this is an unsigned open-source binary, Windows may prompt *"Windows protected your PC"* on first launch. Click **More info → Run anyway**.

### Key Features

- **Complete Bilingual UI (`PT` / `EN`) + "What's New" Modal:** Full English translations across `Graphics`, `Diagnostics`, `Controls`, `Profiles`, `Saves`, `Cache`, `Updates`, and `TitleBar` (zero `desconhecida`/mixed Portuguese strings), plus an automatic **"What's New"** modal on launcher upgrades.
- **Unified 4-Runtime Switcher (`LARP NVIDIA/AMD` + `Doomsday NVIDIA/AMD`):** Quick-switch on **Home** between **LARP** and **Doomsday (`0.7.1+`)** and between **NVIDIA** & **AMD** channels while sharing saves, caches, and `settings.ini` — plus local Doomsday `.zip`/folder import and pipeline pre-compilation in **Updates**.
- **Unified Nexus Turbo Booster (`NVIDIA & AMD`) + Flicker-Free `Ultra 40+ FPS` + 1-Click Doomsday Import on Home:** Calibrates 8 GB+ GPUs with **`stream_budget = default`** + `1 level down` textures (zero texture streaming starvation or VRS/culling/shadow flicker) + verified flicker-free flags (`LARP_CORES=fast`, `LARP_DSP_REVERB=0`, `LARP_AUDIO_LOCK=1`, `LARP_OPT_RELEASE_HELD=1`, `LARP_XMA_PRIORITY=1`, `LARP_DSTORAGE_STAGING_MB=64`) and Doomsday flags (`DOOMSDAY_CORES=fast`, `DOOMSDAY_FEED_MERGE=1`, `DOOMSDAY_SEND_ONCE=1`, `DOOMSDAY_WC_KEEP_MB`, `DOOMSDAY_DSTORAGE_CACHE_GB=8`, `DOOMSDAY_STREAMLINE_DIR`), 1-click Doomsday folder/`.zip` import directly on Home, `doomsday.exe nvprofile` support, native NVIDIA multi-queue parallelism, automatic AMD Safe Queues, and `dlss -> fsr` safety fallback.
- **Console-Contextual Profiles (Series S vs Series X) & Graphics Controls:** Separate presets (`Qualidade gráfica — Series S` on Series S; `Series X Padrão` and `Qualidade gráfica — Series X` on Series X), **Ray Tracing** & **Motion Blur** quick toggles, and a live **"Check again"** controller button.
- **Self-Auto-Update & Cross-Version Shader Duality:** Checks `ONeithan/Nexus-LARP-Launcher` releases and updates `Nexus-LARP-Launcher.exe` in place (SHA-256 verified), while NTFS-hardlinking compatible shader/pipeline caches across versions so upgrades do not force full shader rebuilds.
- **1-Click `NVIDIA | AMD` (`iceboerg00/larp-amd`) Switcher:** Switch directly on the **Home** screen, **First-Run Wizard**, or **Updates** between **NVIDIA (`gamingwithhomie/larp`)** and **AMD Radeon (`iceboerg00/larp-amd`)**, pre-loading `FSR`/`XeSS` in `settings.ini`, `LARP_COMPILER_GUARD=1`, `LARP_PIPELINE_HOLD=drawn`, and optional `LARP_ANTILAG2`.
- **Out-of-the-Box Discord Rich Presence:** Automatically broadcasts `Grand Theft Auto VI` via native Discord IPC named pipes **with zero manual App ID setup**, plus a 1-click Home toggle.
- **Xbox Series S Default & 8 GB VRAM Anti-Flicker Shield:** Automatically configures `series-s`, `stream_budget = default` without `--card-budget 6144` (preventing automatic `2048 MB` clamping), leaves LARP's native adaptive mipmap cache active (never forcing `LARP_KEPT_MIPS_MB=0`), and auto-sanitizes stale legacy INIs on startup so textures and lighting stay rock-solid.
- **Real Toggleable Mods & Instant RawInput Controller Detection:** Quality + High FPS (`2×`–`6×` FG + resolution-aware DLSS), FPS Boost 30+, Fast Shader Cache + `LARP_TRAINER`/`LARP_HDR`, and Win32 RawInput + XInput controller detection preventing false standby disconnect warnings.
- **Live Background Backups & Save Manager:** Real `ASAV` inspection, autosave-vs-manual conflict resolution, and non-blocking background snapshots even while playing.
- **Controllers, Updates & Real Telemetry:** Live XInput testing (8BitDo Ultimate, Xbox Series, DualSense, DualShock 4), TV Mode (`F11`), NVIDIA Shader Heap management, `iceboerg00/larp-amd` + AMD/Linux release switcher, and real `play.log.err` frame/VRAM telemetry charts.

<details>
<summary><strong>For Developers: Building from Source</strong></summary>

#### Prerequisites
- Windows 10/11 (x64)
- Node.js 20+ & `npm`
- Rust (`stable-x86_64-pc-windows-gnu` or `msvc`) + WebView2 Runtime

```powershell
cd launcher
npm install
powershell -ExecutionPolicy Bypass -File scripts\build-standalone.ps1
```

Run Rust unit tests:
```powershell
cd launcher\src-tauri
cargo test
```

</details>
