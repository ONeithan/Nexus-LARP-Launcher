# Nexus LARP Launcher — Auditoria Técnica Integral V1.0.10 & Matriz de Rastreabilidade (Base V1.0.11)

> **Escopo desta auditoria:** Revisão independente e crítica de tudo o que foi entregue na V1.0.10 versus os requisitos das 13 seções de engenharia (memória, VRAM, streaming, pipelines, integridade de renderização, benchmark in-game e toolchain), sem declarar metas de FPS como atingidas antes de validação real no jogo.

---

## 1. Matriz de Rastreabilidade (13 Seções + Requisitos de Motor)

| Requisito / Área | Classificação Honesta | Evidência / Arquivos / Símbolos | Pendências / Próxima Ação |
|---|---|---|---|
| **1. Toolchain C++/DXIL & Build Experimental Isolada** | **Implementado e validado via build & testes upstream** (pendente teste in-game pelo usuário) | `toolchain` isolado (`rustc` MSVC, `DXC v1.10.2611`, `LLVM 23.1.7`, `xwin 0.10.0`, `PresentMon 2.6.1`); engine `v1.3.0-exp.1` em `engines\nexus-larp-exp\v1.3.0-exp.1\bin\larp.exe` (`HEAD 1243a7b0`, inclui **PR `#2811` `038c34ec`** + `#432`, `#3758`, `#3986`, `#3951`, `#4414`, `#4418`, `#4420`, `#4434`, `#4179`, `#3586`) | Executar comparativo A/B no jogo (`v1.3.0` original vs `v1.3.0-exp.1`) seguindo [BENCHMARK_PROTOCOL_V11.md](file:///E:/Projetos/Nexus%20LARP%20Launcher/docs/BENCHMARK_PROTOCOL_V11.md) |
| **2. Fix `USER_ZERO` Mesh Shaders NVIDIA (PR `#2811` / `038c34ec`)** | **Implementado e validado por teste unitário upstream** (pendente validação visual in-game) | Build `v1.3.0-exp.1`; teste upstream `larp-shader user_zero_is_for_nvidia_graphics_stages_only` (`1 passed; 0 failed`) | Validar ausência de objetos pretos / flickering no canal experimental dentro do jogo |
| **3. Telemetria VRAM (`IDXGIAdapter3` vs PDH por processo)** | **Implementado e validado por testes automatizados** | `launcher/src-tauri/src/hardware.rs` (`DxgiMemorySnapshot.scope_note`, `detect_background_vram_usage()` via PDH `\GPU Process Memory(*)\Local Usage`, `game_process_vram_mb`, `non_game_vram_mb`, threshold `> 4096 MB`) | Verificar comportamento durante gameplay real com apps em 2º plano abertos |
| **4. Matemática de Resolução & Swap Chain** | **Implementado e corrigido no código & docs** | `adaptive_streaming.rs`, `effective_settings.rs`, `diagnostics.rs`: `2560x1440` possui **`+77.78%` mais pixels** que `1920x1080` (`3.686.400` vs `2.073.600`), e reduzir para `1080p` corta **`-43.75%` dos pixels**. Separação explícita de render interno (ex.: `960x544`) vs swap chain (`1920x1080`) via `internal_render_resolution`. `auto_clamp_oversized_resolution` agora inicia `false` para respeitar espelhamento/projetor/DSR | Confirmar via `diagnostics.rs` em sessões 1080p vs 1440p |
| **5. Adaptive Streaming & Pager (`--stream-budget`)** | **Implementado e validado em log parcial** | `adaptive_streaming.rs`, `effective_settings.rs`, `HomePage.tsx`: em `play.log` da V1.0.10, elevar para `3200 MB` derrubou recusas de **`21.871.167`** para **`2.200`** (`2780.6 / 3200.0 MB`, `288.2 MB` livres). Limiar recalibrado (`>= 50_000` ou `>= 5_000` em `< 2800 MB`) + botão 1-clique desacoplado de resolução | Executar matriz controlada `2376 / 2700 / 3000 / 3200 MB` sem FG conforme protocolo |
| **6. Modificação interna do Pager (`larp-gpu::pager`)** | **Pendente de alteração interna** (apenas diagnóstico e tuning externo atualmente) | Auditoria de `larp-gpu::src::pager` confirmou buddy allocator sem alteração própria neste ciclo além da incorporação de upstream (`1243a7b0`) | Investigar retry/eviction do pager caso matriz `2376–3200 MB` aponte gargalo residual de CPU/evicção |
| **7. `LARP_WAIT_SPIN_US` (X3D / Pacing)** | **Implementado como opt-in experimental (desativado por padrão)** | `config.rs` (`experimental_wait_spin_us: Option<u32>` = `0` padrão), `ModsPage.tsx`, `effective_settings.rs`, `diagnostics.rs` | Rodar A/B `0 vs 25 vs 50 us` antes de recomendar como otimização |
| **8. Nexus Project Manager & Adaptadores Universais** | **Implementado e validado por testes automatizados** | `project_manager.rs` (GitHub/GitLab/Codeberg/Local, autodescoberta de `engines/nexus-larp-exp/`, isolamento de saves e rollback, manifest JSON) e `ProjectsPage.tsx` | Expandir testes E2E com repositórios comunitários futuros |
| **9. Diagnóstico de Pipelines, `LARP_CARD_TIMES=1` & PresentMon** | **Implementado como diagnóstico / ferramenta externa** | `diagnostics.rs` (`correlate_failure_incidents`, FPS Base vs Apresentado, P50/P95/P99, `play_log_signature`), `scripts/run-benchmark-matrix.ps1`, `toolchain/presentmon/PresentMon-2.6.1-x64.exe` | Coletar capturas `LARP_CARD_TIMES=1` + PresentMon lado a lado com o usuário |
| **10. Integridade Gráfica (D3D12 `1047/1328/1356/1380/1417`)** | **Auditado + build upstream compilada** (não mascarado por downgrade gráfico) | Correção `038c34ec` presente em `v1.3.0-exp.1`; classificação de incidentes em `diagnostics.rs` e `FAILURE_INTELLIGENCE.md` | Validar in-game ausência de chão piscando/objetos pretos |
| **11. Memória RAM (Flex Mode) & NVMe DirectStorage (`>= 100 GB` livres)** | **Implementado como diagnóstico & configuração externa** | `hardware.rs` (detecção SMBIOS/WMI e link PCIe), `effective_settings.rs` (`LARP_DSTORAGE_CACHE_GB` respeitando guarda de `>= 100 GB` livres no volume) | Benchmark A/B para medir impacto de cache persistente DirectStorage após warm-up |
| **12. Multi-Monitor, Foco/Cursor, Modo Game Picture & `en-US`** | **Implementado e validado por testes automatizados** | `hardware.rs` (`list_monitors`, fallback monitor primário), `process.rs` (`route_game_window_to_monitor_and_focus`, spawn fora da thread GUI), `GamePictureMode.tsx`, `TitleBar.tsx`, `SettingsPage.tsx`, `check-i18n.mjs --strict` | Validar usabilidade via gamepad no projetor/monitor secundário |
| **13. Meta de 30 FPS Base Reais em Mundo Aberto (Sem FG)** | **NÃO ATINGIDO — Bloqueado / Pendente de validação após otimizações** | Log real V1.0.10 pós-prólogo (`1920x1080` + `DLSS E`, render interno `960x544`) registrou **`18.2–23.2 FPS` base (`43.1–54.8 ms/frame`, CPU `preparing 8.1–14.7 ms`, GPU `79–82%` busy)** | Medir ganho líquido de `v1.3.0-exp.1` (upstream + PR `#2811`) e perfilar gargalo CPU/GPU restante com PresentMon + `LARP_CARD_TIMES=1` |

---

## 2. Auditoria Crítica da Própria V1.0.10 (Descobertas e Correções Aplicadas na V1.0.11)

1. **Escopo de `IDXGIAdapter3::QueryVideoMemoryInfo` (`hardware.rs`):**
   - Na V1.0.10, `QueryVideoMemoryInfo` era chamada no processo do próprio **Nexus Launcher**, o que retorna o orçamento WDDM global atribuído pelo driver ao adaptador junto do uso local **do processo chamador (o launcher)** — e **não** o consumo privado de `larp.exe`.
   - **Correção:** Adicionado campo explícito `scope_note` explicando o escopo DXGI do adaptador/launcher e corrigido o painel/alerta de VRAM em segundo plano para consultar contadores **PDH `\GPU Process Memory(*)\Local Usage`** agregados por PID (`game_process_vram_mb` separado de `non_game_vram_mb`), exibindo o banner na Home **somente quando `non_game_vram_mb > 4096 MB` (> 4 GB)**.
2. **Erro de porcentagem na regra de resolução (`adaptive_streaming.rs`, `diagnostics.rs`, docs):**
   - A V1.0.10 misturava `~44%` nos dois sentidos. O correto matematicamente é:
     - `2560x1440` (`3.686.400` px) contém **`+77.78%` mais pixels** que `1920x1080` (`2.073.600` px).
     - Reduzir de `2560x1440` para `1920x1080` corta **`-43.75%` dos pixels** da swap chain.
   - Adicionada diferenciação entre **resolução interna de render** (ex.: `960x544` com DLSS Performance) e **resolução da swap chain** (`1920x1080`), além de desligar o clamp automático por padrão para não bloquear usuários que usam projetor/espelhamento/DSR.
3. **Banner de texturas na Home vs limiar real do pager:**
   - Após aplicar `--stream-budget 3200`, `play.log` caiu de `21.871.167` recusas para **`2.200` recusas** (saudável, com `288.2 MB` de folga). O detector antigo disparava em qualquer recusa (`> 0`), mantendo o alerta vermelho preso mesmo após correção.
   - **Correção:** Calibrado para exigir saturação real (`>= 50.000` recusas ou `>= 5.000` com pool `< 2800 MB`), desacoplado da resolução, e adicionado `dismissed_pager_log_signature` para confirmar/ocultar ao clicar.
4. **Spawn de `WMI` / PowerShell no fluxo de lançamento e overhead de GUI:**
   - Chamadas pesadas de hardware no snapshot/launch podiam gerar stalls de interface (cursor ocupado girando) e perda de foco ao abrir o jogo.
   - **Correção:** `effective_settings.rs` usa leitura rápida sem PowerShell bloqueante no caminho de lançamento; `process.rs` realiza spawn fora da thread GUI e aplica posicionamento no monitor selecionado + `SetForegroundWindow` único na criação da janela do jogo (sem loop de focus-stealing).
5. **Leitura honesta do gargalo atual (`play.log` V1.0.10 real):**
   - Dados observados na sessão real `v1.0.10` (`--stream-budget 3200`, `LARP_RESOLUTION=1920x1080`, `DLSS Preset E`, render `960x544`):
     - **FPS Base observado em mundo aberto:** **`18.2–23.2 FPS`** (`43.1–54.8 ms` por frame; teto alvo de 30 FPS requer `<= 33.33 ms`).
     - **Distribuição observada por etapa no log:** CPU `preparing` = **`8.1–14.7 ms/frame`**, GPU `79–82%` busy, `4.748–11.107` draw calls/frame, VRAM `5.848–6.093 MB`.
   - Conclusão técnica: `stream_budget = 3200 MB` + `1080p` resolveram a saturação catastrófica de `21.8M` recusas do pager, porém o gargalo restante de frametime está na combinação de **trabalho gráfico/mesh/shaders (`79–82%` GPU busy)** e **overhead de preparação CPU (`8.1–14.7 ms`)**.

---

## 3. Build Experimental (`v1.3.0-exp.1`) & Compatibilidade de Caches

- **Commit base:** `1243a7b09f00129114726d15fea8db49b944b666` (`larpcity/larp` upstream `main`, `14` commits à frente da `v1.3.0` `f2d29fea48a9`).
- **Correções verificadas incluídas:** PR `#2811` (`038c34ec`), `#432`, `#3758`, `#3986`, `#3951`, `#4414`, `#4418`, `#4420`, `#4434`, `#4179`, `#3586`.
- **Integridade do binário gerado:** `18.168.320` bytes, `SHA-256: ac72f575f54c5b3b79d3414ad0eb2c0b3a06a3c5d14ab933ebed22b29d1186bb`, acompanhado de `155` artefatos `bin\shader-replace\*` compilados via DXC/LLVM isolados (`86 .dxil`, `64 .views`, `5 .interface`).
- **Isolamento & Regras de Cache:**
  - A build experimental vive isolada em `engines\nexus-larp-exp\v1.3.0-exp.1\` sem sobrescrever `larp\bin\larp.exe` (`v1.3.0` original).
  - Conforme `larp-gpu` upstream (`legacy_windows_blobs_are_ignored_and_incomplete_identity_reuses_only_memory`), shaders usam **hash BLAKE3 do tradutor DXIL** e blobs de pipeline são indexados por **adaptador + versão do driver** — portanto, mudanças de tradução de shaders invalidam seletivamente apenas as entradas cujos hashes mudaram, sem corromper nem apagar saves.
