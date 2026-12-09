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
