# TASKS — Nexus LARP Launcher

## v1.0.0 (Public GitHub-Ready Release — Concluída)
- [x] Substituir poster da Home/RoomMode pelo banner `4:3` completo (`gta-vi-hero.jpg`) sem sobreposição e sem corte.
- [x] Implementar injetor Win32 de ícone da barra de tarefas do jogo (`game-icon.ico` neon `VI` + `WM_SETICON`) sem modificar executáveis do LARP.
- [x] Adicionar **Mod Qualidade + Alto FPS (Todas as Resoluções)** preservando o Mod FPS Boost 30+ anterior intacto (`mods.rs` + `ModsPage.tsx`).
- [x] Liberar execução do **Assistente de Migração de Armazenamento** com o jogo aberto (retry + tolerância a arquivos em uso).
- [x] Otimizar carregamento de cache de shaders no boot (`LARP_PIPELINE_HOLD_PRIORITY=normal` + `LARP_PRELOAD_THREADS=max`, sem `LARP_QUAD_PREWARM`).
- [x] Definir `series-s` (`series-s-padrao`) como padrão global e sanear 100% dos caminhos pessoais/hardware para publicação no GitHub (`.gitignore`, `README.md` bilíngue PT + EN no final, UI bilíngue `pt-BR` / `en-US`).
- [x] Empacotar em `dist's/v1.0.0-release/` preservando builds anteriores (`v1.0.0`, `v2.0.0`, `v3.0.0`) e validar (`20/20` `cargo test`, `tsc`, `tauri build`, smoke test e auditoria de saneamento).

## v1.0.10 (Adaptive Streaming, Nexus Project Manager, Hardware Intelligence & Failure Forensics — Concluída)
- [x] Diagnosticar no `play.log` as 21,8M recusas de streaming pós-Lucia em 8 GB VRAM (`2376 MB`) e o super-sampling `2560x1440` num monitor `1920x1080`.
- [x] Implementar **Hardware Intelligence** (`IDXGIAdapter3` WDDM ao vivo, SMBIOS Flex Mode RAM, Link PCIe, nota auto-respawn NVIDIA Overlay e contagem pós-`taskkill`).
- [x] Implementar **Nexus Adaptive Streaming** + 3 Modos (`Original`, `Nexus Optimized`, `Nexus Research`) + 6 Perfis de Memória + guarda `>= 100 GB` livres no NVMe + auto-alinhamento de resolução + alerta 1-clique na Home.
- [x] Implementar **Failure Intelligence** (FPS Base vs Apresentado FG, P50/P95/P99/1% low, `LARP_CARD_TIMES=1`, `CorrelatedIncident`) e docs [`FAILURE_INTELLIGENCE.md`](docs/FAILURE_INTELLIGENCE.md), [`RENDERING_INTEGRITY.md`](docs/RENDERING_INTEGRITY.md), [`ENGINE_CAPABILITIES.md`](docs/ENGINE_CAPABILITIES.md).
- [x] Implementar **Nexus Project Manager & Universal Adapter** (`Projetos & Engines` com adição manual GitHub/GitLab/Codeberg/Local, inspeção binária real, múltiplas versões c/ rollback sem tocar em saves e JSON manifests).
- [x] Compilar release final `dist's/v1.0.10/Nexus-LARP-Launcher.exe`, executar smoke test `--root` e auditoria Git.

## v1.0.11 (Experimental Engine `v1.3.0-exp.1`, Auditoria V1.0.10, Game Picture, Multi-Monitor, UX & 100% Inglês — Entregue; Validação A/B In-Game Pendente)
Planejamento detalhado registrado em [`docs/planejamentos/08_v1.0.11-game-picture-multi-monitor-ux-i18n.md`](docs/planejamentos/08_v1.0.11-game-picture-multi-monitor-ux-i18n.md) e auditoria em [`docs/AUDIT_V10_TRACEABILITY.md`](docs/AUDIT_V10_TRACEABILITY.md):
- [x] Resolver dependências de build isoladas (`MSVC 1.100.1`, `DXC v1.10.2611`, `LLVM 23.1.7`, `xwin 0.10.0` SDK `10.0.26100`, `PresentMon 2.6.1 x64`) e compilar build experimental isolada **`v1.3.0-exp.1`** (upstream `1243a7b0` com PR `#2811` `038c34ec` + correções pós-`v1.3.0`).
- [x] Auditar `IDXGIAdapter3` vs **PDH `\GPU Process Memory(*)\Local Usage`** (exibir alerta na Home apenas com `> 4096 MB` fora do jogo) e corrigir matemática de resolução (`+77.78%` em 1440p / `-43.75%` ao voltar para 1080p) + separação de render interno vs swap chain.
- [x] Tornar `LARP_WAIT_SPIN_US` opt-in experimental (`0` padrão) e criar protocolo/script A/B controlado (`2376/2700/3000/3200 MB`, `FG OFF`) em [`docs/BENCHMARK_PROTOCOL_V11.md`](docs/BENCHMARK_PROTOCOL_V11.md) + [`scripts/run-benchmark-matrix.ps1`](scripts/run-benchmark-matrix.ps1).
- [x] Corrigir escopo visual/funcional de opções AMD vs NVIDIA em **Mods** (ocultar/desabilitar switches AMD quando edição NVIDIA estiver ativa, e vice-versa).
- [x] Evoluir alerta/inteligência de resolução para suportar multi-tela, espelhamento e DSR/supersampling sem conflitar com o `stream_budget` (`auto_clamp_oversized_resolution = false` padrão).
- [x] Implementar seletor de monitor de destino separado para **Jogo**, **Launcher** e **Game Picture**, com fallback automático para o monitor padrão do Windows se indisponível.
- [x] Criar **Modo Game Picture** (estilo Steam Big Picture) 100% navegável por controle, com suporte completo a jogar, configurar mods/perfis, monitores, engines e atualizações.
- [x] Garantir abertura do launcher sempre em tela cheia/maximizado na inicialização normal e após auto-atualizações (`always_start_maximized`).
- [x] Melhorar avisos na Home para novas atualizações do LARP e do Launcher.
- [x] Corrigir cursor do mouse visível no Pause/Config do jogo (`SetForegroundWindow` único sem focus-stealing loop) e spawn assíncrono fora da thread GUI contra bolinha girando em loop.
- [x] Completar internacionalização **100% em Inglês (`en-US`)** em toda a interface, modais e no Modo Game Picture com paridade verificada via `check-i18n.mjs --strict`.
- [x] Fazer o banner de Texturas/Pager na Home sumir ou mudar para confirmação ao clicar no ajuste (`dismissed_pager_log_signature`), e calibrar limiar (`2.200` recusas @ `3200 MB` não disparam alerta crítico).
- [ ] **[In-Game · Usuário]** Executar matriz A/B controlada `v1.3.0` vs `v1.3.0-exp.1` (`2376/2700/3000/3200 MB`, `FG = OFF`, save pós-prólogo) antes de promover `v1.0.11` para estável.
