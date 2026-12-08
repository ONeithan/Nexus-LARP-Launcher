# Roadmap — Nexus LARP Launcher (`docs/ROADMAP.md`)

## v1.0.0 (Concluída)
- Diagnóstico e recuperação do save `SARC0000` (`Крупный улов`) com backup completo.
- Auditoria integral do LARP `v1.2.3` vs `larp-main`.
- Launcher completo Tauri 2 + Rust + React + TypeScript com todas as 9 telas funcionais, escrita atômica de INI, gerenciador de saves/backups/migração, inspeção de cache + UAC pontual para `nv-profile`, perfis personalizados, atualizador GitHub com rollback, analisador real de logs/crashes e empacotamento `.exe` + instalador NSIS.

## v1.1.0 (Planejada)
- Tradução completa da interface para Inglês (`en-US`) e Espanhol (`es-ES`) aproveitando a estrutura `src/i18n/`.
- Monitoramento em tempo real de VRAM/FPS durante a execução a partir do `play.log.err` em stream ao vivo.
- Importação direta de perfis da comunidade com detecção automática de GPU/VRAM.

## v1.2.0 (Futura)
- Suporte completo de UI específico para instalações AMD Radeon e Linux/Proton (canais `-amd` e `-linux`).
- Ferramenta visual de comparação A/B de *frame times* integrada ao `tools/frame-report` do repositório LARP.
