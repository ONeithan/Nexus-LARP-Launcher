# TASKS — Nexus LARP Launcher

## v1.0.0 (Public GitHub-Ready Release — Concluída)
- [x] Substituir poster da Home/RoomMode pelo banner `4:3` completo (`gta-vi-hero.jpg`) sem sobreposição e sem corte.
- [x] Implementar injetor Win32 de ícone da barra de tarefas do jogo (`game-icon.ico` neon `VI` + `WM_SETICON`) sem modificar executáveis do LARP.
- [x] Adicionar **Mod Qualidade + Alto FPS (Todas as Resoluções)** preservando o Mod FPS Boost 30+ anterior intacto (`mods.rs` + `ModsPage.tsx`).
- [x] Liberar execução do **Assistente de Migração de Armazenamento** com o jogo aberto (retry + tolerância a arquivos em uso).
- [x] Otimizar carregamento de cache de shaders no boot (`LARP_PIPELINE_HOLD_PRIORITY=normal` + `LARP_PRELOAD_THREADS=max`, sem `LARP_QUAD_PREWARM`).
- [x] Definir `series-s` (`series-s-padrao`) como padrão global e sanear 100% dos caminhos pessoais/hardware para publicação no GitHub (`.gitignore`, `README.md` bilíngue PT + EN no final, UI bilíngue `pt-BR` / `en-US`).
- [x] Empacotar em `dist's/v1.0.0-release/` preservando builds anteriores (`v1.0.0`, `v2.0.0`, `v3.0.0`) e validar (`20/20` `cargo test`, `tsc`, `tauri build`, smoke test e auditoria de saneamento).
