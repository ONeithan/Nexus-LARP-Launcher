# Nexus Engine Capabilities Matrix & Configuration Truth (`v1.0.10`)

> **Regra da Fonte da Verdade:** O Nexus nunca habilita uma variável de ambiente ou capacidade apenas por ter encontrado uma string em binário, e separa estritamente variáveis `LARP_*` de `DOOMSDAY_*` e parâmetros não comprovados (`[untested]`).

---

## 1. Adaptadores Oficiais Nativos & Contratos Reais

| Adaptador / Engine | Compatibilidade | Prefixo Env | CLI / Flags Confirmados | Contrato de Pipelines | Capacidades Não Disponíveis (Honestidade Técnica) |
|---|---|---|---|---|---|
| **`larpcity-larp` (NVIDIA / AMD / Linux)** | `native_larp` (`bin\larp.exe`) | `LARP_` | `--console`, `--stream-budget`, `--card-budget`, `nv-profile`, `zip-logs`, `LARP_DLSS_PRESET`, `LARP_KEPT_MIPS_MB`, `LARP_DSTORAGE_CACHE_GB`, `LARP_WAIT_SPIN_US`, `LARP_CARD_TIMES`, `LARP_D3D12_DRED`, `LARP_D3D12_DEBUG` | `larp-auto` (listagem/compilação automática no boot via manifesto) | Sem subcomando CLI isolado de listagem/compilação (`20/21/22`) |
| **`iceboerg-larp-amd` (Radeon Fork)** | `native_larp` (`bin\larp.exe`) | `LARP_` | `LARP_COMPILER_GUARD`, `LARP_PIPELINE_HOLD=drawn`, `LARP_XESS_PATH`, `LARP_XESS_FG`, `LARP_FRAME_GENERATOR=fsr`, `LARP_ANTILAG2=1` | `larp-auto` | Sem DLSS/Reflex proprietário NVIDIA |
| **Adaptação Doomsday (`adapted`)** | `adapted` (`bin\doomsday.exe`) | `DOOMSDAY_` | `DOOMSDAY_D3D12_DRED=1`, `DOOMSDAY_D3D12_DEBUG=1`, `DOOMSDAY_MODMENU=1`, `DOOMSDAY_RESOLUTION`, `DOOMSDAY_FRAME_RATE` | `script-20-21-22` (listagem `20/21/22`; compilação `0/10/11`, onde `11` é compilação parcial com falhas!) | Nunca recebe flags exclusivas `LARP_*` sem adaptador dedicado |
| **Projeto Independente / Desconhecido** | `independent` / `unknown` | Isolado | Apenas executável próprio detectado | `none` | Não compartilha `data\`/`settings.ini` do LARP até validação manual |

---

## 2. Precedência Real de Configuração & Modos de Execução (`v1.0.11`)

1. **`Original`:** Preserva o comportamento padrão da engine selecionada — **não injeta** `--stream-budget` automático, `LARP_WAIT_SPIN_US`, `LARP_DLSS_PRESET`, nem mods de preset.
2. **`Nexus Optimized` (Padrão):** Aplica **Nexus Adaptive Streaming** (3000–3200 MB em 8 GB com WDDM saudável), `LARP_RESOLUTION` respeitando o monitor de destino selecionado (`game_monitor_id` com fallback para monitor primário; auto-clamp desligado por padrão para não restringir espelhamento/projetor/DSR), `LARP_DSTORAGE_CACHE_GB` proporcional à RAM com guarda de `>= 100 GB` livres no NVMe, `LARP_DLSS_PRESET=E` em modos FPS de 8 GB e `LARP_WAIT_SPIN_US` **opt-in experimental (`0` por padrão)** até validação A/B.
3. **`Nexus Research`:** Ativa **`LARP_CARD_TIMES=1`** (e `LARP_D3D12_DEBUG=1` quando marcado) emitindo aviso claro no preview de lançamento e nos diagnósticos para não confundir medições instrumentadas com benchmarks finais de FPS.
4. **Canal `Nexus LARP Experimental (v1.3.0-exp.1)`:** Build local isolada (`upstream main 1243a7b0` + PR `#2811` `038c34ec`), descoberta automaticamente em `engines/nexus-larp-exp/` no Nexus Project Manager sem alterar a instalação original.

---

## 3. Verificação das Chaves `[untested]` vs `[picture]` (`settings.ini`)

- Opções documentadas no upstream com `"no reader of it was found"` (`desired_fps`, `graphics_quality_preset`, `texture_quality`, `sharpen_intensity`) **não** são tratadas como otimizações garantidas de FPS.
- `object_detail_distance` aceita exclusivamente `default, 0.25, 0.5, 0.75, 1, 1.5, 2, 4` — valores fora dessa tabela (como o antigo `0.85`) são rejeitados e ignorados pelo jogo no `play.log`.
