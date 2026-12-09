# Protocolo Controlado de Benchmark A/B — Nexus LARP Launcher `v1.0.11`

> **Objetivo:** Medir de forma reproduzível o impacto real de **orçamentos de streaming (`2376 / 2700 / 3000 / 3200 MB`)**, **`LARP_WAIT_SPIN_US` (`0 / 25 / 50`)** e **`LARP v1.3.0` original vs `v1.3.0-exp.1` (Upstream + PR `#2811`)**, sem utilizar Frame Generation para mascarar FPS base.

---

## 1. Condições Fixas Obrigatórias

Todas as rodadas comparativas devem manter constantes:
1. **Save & Região:** Mesmo arquivo de save pós-prólogo (após a missão em que a personagem principal é liberada), iniciando exatamente no mesmo ponto da cidade.
2. **Percurso padrão (3 minutos cronometrados por rodada):**
   - `0:00 – 1:00`: Caminhada em avenida densa movendo a câmera lateralmente `360°`.
   - `1:00 – 2:30`: Direção rápida em via arterial passando por múltiplos quarteirões/cruzamentos.
   - `2:30 – 3:00`: Transição rápida interior/exterior e rotação de câmera próxima a veículos e vegetação.
3. **Configurações gráficas equivalentes:**
   - Perfil base: **Xbox Series S** (`1920x1080`, `Sem bordas`, Upscaler `DLSS Preset E`, **Frame Generation = OFF**, `LARP_HDR = OFF`).
   - Apps pesados em segundo plano fechados antes de cada série.
4. **Regra de diagnóstico separado:**
   - As rodadas com **`LARP_CARD_TIMES=1`** (Modo *Nexus Research*) devem ser salvas e analisadas **separadamente** das rodadas normais (`Original` / `Nexus Optimized`), pois a instrumentação de timeline adiciona overhead de medição.

---

## 2. Matriz de Rodadas Recomendada

| Série | Engine / Versão | Modo Nexus | `--stream-budget` | `LARP_WAIT_SPIN_US` | Foco da Medição |
|---|---|---|---|---|---|
| **A1** | `LARP v1.3.0` Original | `Original` | Automático (`~2376 MB`) | `0` | Baseline upstream puro |
| **A2** | `LARP v1.3.0` Original | `Nexus Optimized` | `2700` | `0` | Limite conservador sob pressão de VRAM |
| **A3** | `LARP v1.3.0` Original | `Nexus Optimized` | `3000` | `0` | Ponto de equilíbrio recomendado 8 GB |
| **A4** | `LARP v1.3.0` Original | `Nexus Optimized` | `3200` | `0` | Teto de integridade de texturas em 8 GB |
| **B1** | `v1.3.0-exp.1` (`1243a7b0` + PR `#2811`) | `Nexus Optimized` | Melhor série A (`3000` ou `3200`) | `0` | Ganho real de código upstream + correção NVIDIA objetos pretos/flickering |
| **B2** | `v1.3.0-exp.1` | `Nexus Optimized` | Idem `B1` | `50` | Validar se spin-wait traz ganho líquido real vs `0` |
| **C1** | `v1.3.0-exp.1` | `Nexus Research` (`LARP_CARD_TIMES=1`) | Idem `B1` | Idem vencedor `B1/B2` | Quebra CPU vs GPU (`preparing`, `between lists`, `copy queue`) |

> **Critério de interrupção imediata:** Se qualquer orçamento (`ex.: 3200 MB`) causar queda súbita para `< 5 FPS` por spill severo de VRAM compartilhada, travamento de áudio/texturas por >5 s ou erro `0x887A0005` / `0x887A0006`, interromper a série imediatamente, registrar a falha no relatório e não avançar orçamento acima dela.

---

## 3. Captura com PresentMon CLI & Analisador Automatizado

1. O executável oficial `PresentMon-2.6.1-x64.exe` já está instalado na pasta isolada `toolchain\presentmon\`.
2. Para capturar uma sessão de `180s` durante qualquer rodada acima, execute em PowerShell com o jogo ativo (ou deixe o script capturar o CSV):
   ```powershell
   & "<NEXUS_ROOT>\toolchain\presentmon\PresentMon-2.6.1-x64.exe" `
     --process_name larp.exe `
     --output_file ".\bench_presentmon.csv" `
     --timed 180 `
     --no_console_stats
   ```
3. Após concluir as rodadas e salvar uma cópia de `logs\play.log` para cada série (ex.: `play_A1_2376.log`, `play_A4_3200.log`, `play_B1_exp.log`), gere a tabela comparativa reproduzível com:
   ```powershell
   powershell -ExecutionPolicy Bypass -File ".\scripts\run-benchmark-matrix.ps1" -LogDir ".\bench_logs" -OutMarkdown ".\docs\BENCHMARK_RESULTS_V11.md"
   ```

---

## 4. Critérios de Aceitação (Sem Falsos Positivos)

- A série vencedora só pode declarar melhoria se:
  1. **Integridade visual:** Zero texturas faltando, zero chão piscando, zero objetos pretos durante a caminhada e direção rápida.
  2. **Estabilidade:** Zero crashes (`0x887A0005`/`0006`, `crashes.log` limpo) e estabilidade mantida em sessão contínua (`5 min` e `45 min`).
  3. **Desempenho real (FG OFF):** Comparação transparente de **FPS Base médio**, **1% low**, **0,1% low**, **P50/P95/P99 frametime**, **GPU busy**, **CPU `preparing`**, **VRAM/RAM** e **recusas do pager**.
