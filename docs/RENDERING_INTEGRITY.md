# Nexus Rendering Integrity & Cross-Fork Research (`v1.0.10`)

> Classificação rigorosa de descobertas conforme protocolo **Upstream First**: diferenciando o que está **confirmado no código-fonte upstream**, **confirmado em execução/logs** e **limitações reais de toolchain**.

---

## 1. Mapeamento Upstream & Correções Gráficas Pesquisadas

| Problema Gráfico / Gargalo | Evidência / Issue / PR | Estado Upstream vs Build Atual | Estratégia Aplicada no Nexus `v1.0.10` |
|---|---|---|---|
| **Texturas ausentes / borradas pós-prólogo em 8 GB** | `play.log` (`21.8M` recusas em `2376 MB`) + Notas oficiais `v1.3.0` | **Confirmado em execução.** `v1.3.0` usa `/ 3` automático (`~2376 MB`), enquanto recomenda `2500–3500 MB` em 8 GB | **Nexus Adaptive Streaming** aplica `--stream-budget 3000/3200` conforme WDDM DXGI real + `LARP_KEPT_MIPS_MB=128` (ou `256` em `Integridade de Texturas`) |
| **Objetos pretos e flickering em NVIDIA** | `larpcity/larp#433`, `#1682`, `#1938`, **PR `#2811` (`038c34ec`)** | **Confirmado no código-fonte (`main`), porém ausente da `v1.3.0`.** Compilado e isolado no canal `v1.3.0-exp.1` (commit `1243a7b0`) | **Canal Experimental `v1.3.0-exp.1`** compilado com DXC/LLVM isolados e auto-descoberto em `engines/nexus-larp-exp/`, preservando `v1.3.0` original intacta |
| **Regressão v1.2.4/v1.3.0: gpu idle entre ~240 submissões/frame** | `larpcity/larp#3285`, `#4006` (`between lists 9.8 ms`, `copy_queue wait 3.4 ms`) | **Em investigação upstream.** Não mascarar desativando barreiras nem TDR | Suporte ao profiler **`LARP_CARD_TIMES=1`** em Modo Research e **`LARP_WAIT_SPIN_US`** (PR `#1629`) como opção **opt-in experimental (`0` por padrão)** até validação A/B |
| **Estabilidade em 8 GB via Engenharia Reversa (Port Gellhorn / `larp-NVIDIA`)** | Repositórios públicos `luannzin/port-gellhorn` (`29.9 fps` RX 7600 8 GB) e `zhu120212-dot/larp-NVIDIA` (`24–27 fps` base + `LARP_KEPT_MIPS_MB=384`) | **Confirmado nos fontes públicos.** Combinação segura: resolução alinhada ao monitor (`<= 1080p`, evitando `+77.78%` pixels de `1440p`), `object_detail_distance` `0.5`/`0.75`, `LARP_DLSS_PRESET=E` e `--stream-budget 2500–3200` | Integrado em `adaptive_streaming.rs`, `mods.rs` e `effective_settings.rs` sem forçar quedas visuais extremas ("Potato") |
| **Hardware Assimétrico & Link PCIe x8** | SMBIOS + `IDXGIAdapter3` + PDH GPU Process Memory | **Confirmado via WMI/DXGI/PDH.** Módulos assimétricos DDR4 em Flex Mode e enlace PCIe 3.0 x8 penalizam spill RAM compartilhada; DXGI reporta escopo global do adaptador enquanto PDH isola VRAM de 2º plano | Detector de **Flex Mode**, **Link PCIe** e **PDH non-game VRAM (> 4 GB)** em `hardware.rs` + guarda NVMe de `>= 100 GB` livres para DirectStorage Store |

---

## 2. Estado Atual do Canal Experimental Local (`Nexus Engine Experimental v1.3.0-exp.1`)

- O código-fonte de referência upstream em `larp-main/` é preservado intacto (Regra #1).
- Toolchain oficial instalada de forma isolada em `engines\..\toolchain\` (sem alterar configurações globais do SO): `stable-x86_64-pc-windows-msvc 1.100.1`, Microsoft `DXC v1.10.2611`, `LLVM 23.1.7`, `xwin 0.10.0` (Windows SDK `10.0.26100` + MSVC CRT) e `PresentMon 2.6.1 x64`.
- Compilada com sucesso a build isolada **`v1.3.0-exp.1`** a partir de `larpcity/larp main` (`1243a7b09f00129114726d15fea8db49b944b666`), contendo o fix **PR `#2811` (`038c34ec`)** + correções posteriores (`#432`, `#3758`, `#3986`, `#3951`, `#4414`, `#4418`, `#4420`, `#4434`, `#4179`, `#3586`), `155` artefatos `shader-replace`, testes unitários upstream aprovados e registro automático no **Nexus Project Manager**. Resta apenas a validação controlada dentro do jogo comparando `v1.3.0` original vs `v1.3.0-exp.1`.
