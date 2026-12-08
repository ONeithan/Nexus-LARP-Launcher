# Arquitetura de Armazenamento — Nexus LARP Launcher v1.0.0

## Separação Entre Binários Substituíveis e Dados Persistentes

O Nexus Launcher separa dados duradouros do usuário da instalação do LARP sem alterar ou depender de edição manual de scripts:

| Finalidade | Exemplo de Diretório (configurável pelo usuário) | Variável / Mecanismo Real |
|------------|--------------------------------------------------|---------------------------|
| Instalação substituível do LARP | `<LARP_DIR>` (onde está `bin\larp.exe`) | `bin\larp.exe` e DLLs de runtime |
| Arquivos estáticos do jogo | `<GAME_DIR>` (onde está `game_scarlett_master.exe`) | Sincronizado em `game-dir.txt` |
| Dados persistentes (saves, storage, INIs, `crashes.log`) | `<PERSISTENT_DATA_DIR>` (ex.: `..\Nexus-LARP-Data`) | `LARP_DATA_DIR` validado via `larp.exe config` |
| Caches persistentes (shaders, pipelines PSO, DirectStorage, imagens) | `<PERSISTENT_CACHE_DIR>` (ex.: `..\Nexus-LARP-Cache`) | `LARP_CACHE_DIR` (recomendado em SSD/NVMe) |
| Backups versionados do Nexus | `<BACKUPS_DIR>` (ex.: `..\Nexus-LARP-Backups`) | Política configurável (pré-jogo, pós-saída, pré-update, alteração) |
| Preferências internas, logs e runtime do Launcher | `<NEXUS_LARP_ROOT>\launcher` | `config.json`, `profiles.json`, `operations.json`, `logs/launcher.log`, `runtime/` |

## Assistente Guiado de Migração (Inclusive com o Jogo Aberto — `storage_migration.rs`)
1. Analisa tamanhos reais, contagem de arquivos e espaço livre em disco via `sysinfo::Disks`.
2. Detecta arquivos preexistentes no destino e oferece escolha explícita (`merge_preserve_newer`, `backup_and_overwrite`, `keep_destination`).
3. Cria **backup datado completo** antes de qualquer cópia.
4. Copia estruturas verificando integridade SHA-256 dos arquivos críticos; quando o jogo está aberto, ignora com segurança eventuais arquivos bloqueados em uso (`skipped_locked_files`) e informa que os novos ponteiros passam a valer na próxima inicialização do jogo.
5. Atualiza `LauncherConfig` e executa `larp.exe config` com `LARP_DATA_DIR` e `LARP_CACHE_DIR` para confirmar a resolução efetiva real.
6. **Nunca apaga os arquivos originais na origem** e mantém `migration-rollback.json` para restauração imediata dos ponteiros.

## Migração Automática de Preferências Legadas
Caso exista `%APPDATA%\NexusLarpLauncher\config.json` e `%LOCALAPPDATA%\NexusLARPLauncher\config.json` ainda não exista, `config.rs` copia de forma segura `config.json`, `profiles.json` e `logs/` sem remover os arquivos legados.
