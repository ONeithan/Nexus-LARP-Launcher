# Nexus LARP Launcher

[Compilar o Nexus Hydra e o launcher v1.0.13 no Windows](BUILD-v13.md)

<p align="center">
  <img src="docs/screenshots/01-home.png" alt="Nexus LARP Launcher — Tela Inicial" width="100%" />
</p>

> 🇧🇷 **Guia em Português abaixo** · 🇺🇸 **English version at the bottom of this page** — [Jump to English README](#english-version)

**Nexus LARP Launcher** é um launcher desktop leve e moderno para Windows (Tauri 2 + Rust + React) feito para configurar, otimizar e jogar usando a camada de compatibilidade **LARP** — **sem instalar nada no PC e sem editar `.ini` ou `.cmd` manualmente.**

> **Aviso de propriedade e segurança:** Este repositório contém apenas o código-fonte do Nexus LARP Launcher. Ele **não** inclui binários compilados do LARP nem arquivos proprietários de jogos. O projeto upstream **LARP** pertence aos seus respectivos autores sob licença `GPL-3.0-or-later`.

---

## Novidades da v1.0.12

Em **Gráficos → Geração de quadros**, use **OptiScaler** para controlar o perfil da instalação ativa. Em uma instalação nova, o botão baixa aproximadamente 349 MB dos repositórios oficiais e verifica os dois arquivos por SHA-256. Para usar o perfil OptiFG/XeFG, selecione entrada `upscaler`, saída `xefg` e geração ativada, com o FG interno do LARP desligado. A escolha de qualidade e resolução permanece no perfil gráfico do jogo.

Em **Diagnóstico**, selecione duas sessões para comparar métricas ou exportar o ZIP com logs e resumo. A Central de Atualizações identifica pré-releases instaladas por UPDATE. A versão base exigida pela test1 da NVIDIA é a rc.2.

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

- **Interface Bilíngue (`PT` / `EN`) 100% Verificada (`check-i18n.mjs`) + Modal "O que há de novo":** Tradução completa em todas as abas, modais e no **Modo Game Picture**, com paridade automatizada `pt-BR` ↔ `en-US` sem misturas de idioma.
- **Modo Game Picture (Gamepad Fullscreen) & Seletor Multi-Monitor c/ Fallback (`v1.0.11`):** Nova interface dedicada 100% navegável via controle (D-Pad/LB/RB/A/B) inspirada em tela de TV/console, escolha independente de monitor para **Launcher**, **Jogo** e **Game Picture** (com retorno automático para o monitor primário do Windows se o display estiver desconectado), inicialização sempre maximizada e foco único ao abrir o jogo (mantendo o ponteiro oculto corretamente no Pause).
- **Canal Experimental Isolado `v1.3.0-exp.1` (Upstream + PR `#2811`) & Telemetria PDH Real:** Descoberta automática de builds experimentais isoladas em `engines\nexus-larp-exp\` contendo a correção `038c34ec` (objetos pretos/flickering em mesh shaders NVIDIA) sem sobrescrever a `v1.3.0` original; monitoramento de VRAM de 2º plano via **PDH `\GPU Process Memory(*)\Local Usage`** (alerta apenas acima de `> 4 GB` reais fora do jogo) e protocolo/analisador A/B (`docs/BENCHMARK_PROTOCOL_V11.md` + `scripts/run-benchmark-matrix.ps1`).
- **3 Canais Separados + Desinstalação Limpa (`LarpCity NVIDIA`, `LarpCity AMD Oficial` e `Fork larp-amd`):** Repositório oficial **`larpcity/larp`** exibe builds **NVIDIA** e **AMD Oficiais** (`v1.3.0+`) em abas separadas do fork **`iceboerg00/larp-amd`**, com botão **Desinstalar / Limpar LARP** em 3 modos seguros (sempre fazendo backup automático dos saves antes) para trocar edição ou recompilar shaders do zero.
- **Nexus Turbo Booster (`NVIDIA & AMD` · Pause Seguro & Zero Flicker):** Combina otimizações nativas sem flicker (`LARP_CORES=fast`, `LARP_DSP_REVERB=0`, `LARP_AUDIO_LOCK=1`, `LARP_OPT_RELEASE_HELD=1`, `LARP_OPT_SKIP_UNTOUCHED_LISTS=1`, `LARP_DSTORAGE_CACHE_GB`, `LARP_XMA_PRIORITY=1`, `LARP_DSTORAGE_STAGING_MB=64` e `LARP_ONE_QUEUE=1` opt-in), além do modo **`40+ FPS`** calibrado sem chaves `When::Reset` para preservar iluminação, sombras e o menu Pause.
- **Perfis Contextuais (Series S vs Series X), Aviso 8 GB & Auto-Limpeza:** Presets separados por console (`Desempenho máximo` em `936p Balanced`, `Qualidade gráfica — Series S`, `Series X` com alerta em GPUs `<= 8,5 GB`), limpeza automática de `card_budget=6144` / `stream_budget=2000/2560` em `profiles.json` e INIs, e botão **"Verificar novamente"** funcional no aviso de controle.
- **Zero `HTTP 403` no GitHub & Confirmação antes de Atualizar (`ONeithan/Nexus-LARP-Launcher`):** Cache em disco de 30 min com ETag (`If-None-Match`) e monitoramento saudável a cada 60 min (sem erro 403 ao abrir), além de modal pedindo confirmação antes de baixar e reiniciar o launcher.
- **Dualidade Inteligente de Shaders & Pipelines:** Compartilha/unifica por hardlink NTFS (`0` espaço extra) shaders e blobs compatíveis entre versões do LARP, evitando recompilações desnecessárias ao atualizar ou testar pré-releases.
- **Discord Rich Presence Automático em 2 Estados:** Mostra **"No Nexus LARP Launcher (Launcher aberto)"** enquanto você navega nos menus e muda automaticamente para **"Jogando Grand Theft Auto VI · via Nexus LARP Launcher"** assim que o jogo inicia — sem precisar configurar App ID manualmente.
- **Padrão Xbox Series S & Escudo Anti-2FPS / Anti-Flicker (VRAM 8 GB):** Assume `series-s` por padrão e, em GPUs de `<= 8,5 GB` de VRAM, utiliza `stream_budget = default` sem `--card-budget 6144`, fixa `LARP_KEPT_MIPS_MB=128` (~`170 MB` economizados mantendo cache de mipmaps ativo sem piscar texturas), adiciona `bvh_quality=low` no modo `Qualidade + Fluidez`, ajusta `texture_detail` para `2 levels down` com Frame Gen `3×–6×` e desativa `LARP_ONE_QUEUE` em NVIDIA para evitar quedas de VRAM para `2 FPS` ao abrir o celular, dirigir ou entrar em 1ª pessoa.
- **Mods Reais, Adaptive Streaming (`v1.0.10`), Preset DLSS & Liberador de VRAM (`Mods & Boost`):** Presets reversíveis com **Nexus Adaptive Streaming** (eleva `--stream-budget` para `3000–3200 MB` em 8 GB evitando texturas ausentes pós-prólogo e alinha resolução ao monitor), 3 modos (`Original`, `Nexus Optimized`, `Nexus Research`), 6 perfis de memória (`RAM/VRAM/NVMe/X3D` c/ guarda `>= 100 GB` livres), **`LARP_DLSS_PRESET=E/K/M`**, **Liberador de VRAM em 2º Plano** e **Inspetor Dinâmico** cruzado com o `play.log`.
- **Nexus Project Manager & Failure Intelligence (`Projetos & Engines` · `Diagnóstico`):** Adição manual de repositórios GitHub, GitLab, Codeberg, releases ou pastas locais com validação binária real, múltiplas versões c/ rollback preservando saves e manifests JSON; diagnóstico com **FPS Base vs FPS Apresentado**, **P50/P95/P99/1% low**, **DXGI WDDM ao vivo**, **Flex Mode RAM**, **`LARP_CARD_TIMES=1`** e correlação de falhas (`0x887A0005/0006`, IDs D3D12).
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

In v1.0.12, **Graphics → Frame Generation → OptiScaler** installs the verified upstream components or edits the existing profile. **Diagnostics** compares saved sessions and exports their logs. The updater reports installed pre-release tags.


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

- **100% Verified Bilingual UI (`PT` / `EN`) + "What's New" Modal:** Complete translations verified via `check-i18n.mjs --strict` across all tabs, modals, and **Game Picture Mode** with zero untranslated strings.
- **Game Picture Mode (Controller-First Fullscreen) & Multi-Monitor Selector (`v1.0.11`):** Dedicated console-style interface navigable 100% by gamepad (D-Pad/LB/RB/A/B), independent monitor selectors for **Launcher**, **Game**, and **Game Picture** (with automatic fallback to the Windows primary monitor when disconnected), always-maximized startup, and single-shot focus handoff so the Pause menu never shows an unwanted cursor.
- **Isolated Experimental Engine Channel `v1.3.0-exp.1` (PR `#2811`) & PDH Background VRAM:** Auto-discovers isolated builds in `engines\nexus-larp-exp\` (including NVIDIA mesh-shader fix `038c34ec`) while leaving original `v1.3.0` intact; separates per-PID game vs non-game VRAM via Windows PDH (`> 4 GB` threshold) and ships reproducible A/B benchmark scripts (`docs/BENCHMARK_PROTOCOL_V11.md`, `scripts/run-benchmark-matrix.ps1`).
- **3 Separate Channels + Safe Clean Uninstall (`LarpCity NVIDIA`, `LarpCity Official AMD` & `Fork larp-amd`):** Dedicated channels cleanly separate **`larpcity/larp`** from **`iceboerg00/larp-amd`** with independent disk caches and a 3-mode **Uninstall / Clean LARP** dialog (always backing up saves first).
- **Nexus Turbo Booster (`NVIDIA & AMD`) + Pause-Safe Zero-Flicker `40+ FPS`:** Injects verified flicker-free engine optimizations (`LARP_CORES=fast`, `LARP_DSP_REVERB=0`, `LARP_AUDIO_LOCK=1`, `LARP_OPT_RELEASE_HELD=1`, `LARP_OPT_SKIP_UNTOUCHED_LISTS=1`, `LARP_DSTORAGE_CACHE_GB`, `LARP_XMA_PRIORITY=1`, `LARP_DSTORAGE_STAGING_MB=64`, opt-in `LARP_ONE_QUEUE=1`) while keeping `When::Reset` targets untouched in `40+ FPS` for rock-solid Pause menus and lighting.
- **Console-Contextual Profiles (Series S vs Series X), 8 GB Warning & Auto-Sanitizer:** Automatically migrates stale `profiles.json` budgets (`936p Balanced` for Max Performance), warns on Series X presets when VRAM `<= 8.5 GB`, includes **Ray Tracing** & **Motion Blur** batch toggles, and live **"Check again"** controller re-detection.
- **Zero-403 GitHub Disk Cache & Ask-Before-Update:** Uses a 30-minute disk cache + `ETag` (`304`) with graceful `403`/`429` fallback and 60-minute background checks, plus a confirmation modal before downloading/restarting launcher updates.
- **2-State Out-of-the-Box Discord Rich Presence:** Displays **"No Nexus LARP Launcher (Launcher aberto)"** while idle in the launcher and automatically switches to **"Jogando Grand Theft Auto VI · via Nexus LARP Launcher"** once the game launches.
- **Xbox Series S Default & 8 GB VRAM Anti-2FPS / Anti-Flicker Shield:** Configures `series-s`, `stream_budget = default` without `--card-budget 6144`, caps `LARP_KEPT_MIPS_MB=128` (~`170 MB` saved without disabling mip caching), sets `bvh_quality=low`, uses `2 levels down` textures with `3×–6×` Frame Gen on `<= 8.5 GB` GPUs, and keeps `LARP_ONE_QUEUE` off on NVIDIA to prevent WDDM VRAM thrashing (`2 FPS`) when opening the in-game phone, driving, or entering 1st person.
- **Real Toggleable Mods, Adaptive Streaming (`v1.0.10`), DLSS Preset Selector & Background VRAM Liberator:** Reversible mods featuring **Nexus Adaptive Streaming** (raises 8 GB `--stream-budget` safely to `3000–3200 MB` against post-prologue missing textures and clamps oversized resolutions to monitor size), `Original` / `Nexus Optimized` / `Nexus Research` modes, 6 memory profiles (`RAM/VRAM/NVMe/X3D` with a `>= 100 GB` NVMe free-space guard), **`LARP_DLSS_PRESET=E/K/M`**, **Background VRAM Liberator**, and diagnostics-linked **Option Inspector**.
- **Nexus Project Manager & Failure Intelligence:** Add GitHub, GitLab, Codeberg, direct release URLs or local directories, inspect real binary compatibility, manage multi-version rollbacks cleanly without touching saves, export/import declarative JSON adapter manifests, split **Base vs Presented FG FPS** (`P50/P95/P99/1% low`), inspect live DXGI WDDM + SMBIOS Flex Mode RAM + PCIe link, and correlate D3D12 crashes (`0x887A0005/0006`).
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
