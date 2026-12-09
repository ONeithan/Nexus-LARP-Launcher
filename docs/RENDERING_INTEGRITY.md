# Nexus Rendering Integrity & Cross-Fork Research (`v1.0.10`)

> Classificação rigorosa de descobertas conforme protocolo **Upstream First**: diferenciando o que está **confirmado no código-fonte upstream**, **confirmado em execução/logs** e **limitações reais de toolchain**.

---

## 1. Mapeamento Upstream & Correções Gráficas Pesquisadas

| Problema Gráfico / Gargalo | Evidência / Issue / PR | Estado Upstream vs Build Atual | Estratégia Aplicada no Nexus `v1.0.10` |
|---|---|---|---|
| **Texturas ausentes / borradas pós-prólogo em 8 GB** | `play.log` (`21.8M` recusas em `2376 MB`) + Notas oficiais `v1.3.0` | **Confirmado em execução.** `v1.3.0` usa `/ 3` automático (`~2376 MB`), enquanto recomenda `2500–3500 MB` em 8 GB | **Nexus Adaptive Streaming** aplica `--stream-budget 3000/3200` conforme WDDM DXGI real + `LARP_KEPT_MIPS_MB=128` (ou `256` em `Integridade de Texturas`) |
| **Objetos pretos e flickering em NVIDIA** | `larpcity/larp#433`, `#1682`, `#1938`, **PR `#2811` (`038c34ec`)** | **Confirmado no código-fonte (`main`).** Corrigido na `main` em `038c34ec` (*stale user data in mesh-shader pipelines*), porém **ficou fora da `v1.3.0`** | **Nexus Project Manager** permite instalar pré-releases/forks ou builds locais atualizadas assim que publicadas, mantendo caches isolados por versão |
| **Regressão v1.2.4/v1.3.0: gpu idle entre ~240 submissões/frame** | `larpcity/larp#3285`, `#4006` (`between lists 9.8 ms`, `copy_queue wait 3.4 ms`) | **Em investigação upstream.** Não mascarar desativando barreiras nem TDR | Suporte nativo ao profiler **`LARP_CARD_TIMES=1`** em Modo Research e **`LARP_WAIT_SPIN_US=50`** (PR `#1629`) opt-in nos perfis `Max Native Perf` / `Adaptive X3D` |
| **Estabilidade em 8 GB via Engenharia Reversa (Port Gellhorn / `larp-NVIDIA`)** | Repositórios públicos `luannzin/port-gellhorn` (`29.9 fps` RX 7600 8 GB) e `zhu120212-dot/larp-NVIDIA` (`24–27 fps` base + `LARP_KEPT_MIPS_MB=384`) | **Confirmado nos fontes públicos.** Combinação segura: resolução alinhada ao monitor (`<= 1080p`), `object_detail_distance` `0.5`/`0.75`, `LARP_WAIT_SPIN_US=50`, `LARP_DLSS_PRESET=E` e `--stream-budget 2500–3200` | Integrado em `adaptive_streaming.rs`, `mods.rs` e `effective_settings.rs` sem forçar quedas visuais extremas ("Potato") |
| **Hardware Assimétrico & PCIe 3.0 ×8** | SMBIOS + `nvidia-smi` + `IDXGIAdapter3` | **Confirmado via WMI/DXGI.** 3 módulos de RAM (`8+32+8 GB @ 2667 MT/s`) operam em Flex Mode e RTX em PCIe 3.0 ×8 penaliza spill RAM compartilhada | Detector de **Flex Mode** e **Link PCIe** em `hardware.rs` + alerta proativo de VRAM em 2º plano + guarda NVMe de `>= 100 GB` livres para DirectStorage Store (`8–16 GB`) |

---

## 2. Estado Atual do Canal Experimental Local (`Nexus Engine Experimental`)

- O código-fonte de referência upstream em `larp-main/` é preservado intacto (Regra #1).
- Nesta estação de trabalho foram detectados `rustc 1.100.1`, `cargo 1.100.1` e `cmake`, porém **não há `dxc.exe` (Windows SDK shader compiler) nem `clang`/LLVM instalados no ambiente atual**.
- Por transparência técnica, **não compilamos nem distribuímos um fork `.exe` modificado sem toolchain DXC/LLVM validada**. Em contrapartida, o **Nexus Project Manager (`ProjectsPage`)** está 100% operacional para descobrir, validar, baixar, alternar e isolar cache de qualquer build/fork compatível (GitHub, GitLab, Codeberg ou diretório local) assim que publicada ou compilada com `dxc.exe` + LLVM.
