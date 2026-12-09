# Nexus Failure Intelligence — Banco Forense e Correlação de Falhas (`v1.0.10`)

> Este documento consolida evidências observadas em `crashes*.log`, `play*.log` e pacotes de relatórios fornecidos para pesquisa, diferenciando **fatos observados**, **causas confirmadas**, **efeitos em cascata** e **mitigações implementadas**.

---

## 1. Assinaturas Correlacionadas em `diagnostics.rs` (`correlate_failure_incidents`)

| Signature ID | Assinatura / Código | Classificação | Estágio Raiz Provável | Cascata Comum Observada | Ação Recomendada no Nexus |
|---|---|---|---|---|---|
| `NEXUS-FAIL-0005` | `0x887A0005` (`-2005270523`) | `DXGI_ERROR_DEVICE_REMOVED` | TDR do driver, esgotamento de Shader Heap NVIDIA (512 MiB padrão) ou saturação extrema de WDDM | `a host command list did not reset`, `no list for the copy queue`, falhas subsequentes de alocação de textura | Aplicar Shader Heap `1024–2048 MiB`, liberar VRAM em 2º plano, ativar `LARP_D3D12_DRED=1` apenas para captura se reincidir |
| `NEXUS-FAIL-0006` | `0x887A0006` (`-2005270522`) | `DXGI_ERROR_DEVICE_HUNG` / GPU Page Fault | GPU Page Fault (VA fora dos heaps de views/samplers) ou espera excessiva / stall em `Copy Queue` | Encerramento via watchdog / Device Removed | Em builds afetadas por race/fault, ativar `DRED`; em AMD usar Compiler Guard / Safe Queues quando aplicável; nunca mascarar com `TdrDelay` |
| `NEXUS-FAIL-00C5` | `0xC0000005` (`-1073741819`) | `ACCESS_VIOLATION` (`amdxc64.dll` ou processo) | Ponteiro nulo/estado inválido durante compilação de shader no driver ou hook incompatível | Encerramento imediato durante boot/gameplay | Em AMD Radeon: ativar `LARP_COMPILER_GUARD=1` e atualizar Adrenalin; verificar integridade dos arquivos |
| `NEXUS-D3D12-1047` | `D3D12 ID 1047` | Corrida Cross-Queue em `UpdateTileMappings` | `UpdateTileMappings` executado enquanto recurso ainda tinha escrita em voo noutra command queue | Instabilidade silenciosa / Page Fault posterior | Exige fence cross-queue explícita na camada D3D12 antes de remapear tiles |
| `NEXUS-D3D12-1417` | `D3D12 ID 1417` | Violação de Enhanced Barrier (`SyncAfter = NONE`) | Subresource lido/escrito após barrier com `D3D12_BARRIER_SYNC_NONE` no mesmo escopo | Dados corrompidos / GPU hang | Validar escopo `SyncBefore`/`SyncAfter` em cada otimização de barrier |
| `NEXUS-D3D12-1356` | `D3D12 ID 1356` | Command Lists somente-barrier | Submissões pequenas contendo apenas barriers aumentam overhead de CPU/submission | Queda de FPS base (`between lists` alto, investigado em `larpcity/larp#4006` / `#3285`) | Agrupar barriers com o próximo trabalho semanticamente compatível na camada |
| `NEXUS-D3D12-RES` | `D3D12 IDs 1328 / 1380` | Estado inicial / Alinhamento de Reserved Resource | `CreateReservedResource` ignorando estado inicial `UNORDERED_ACCESS` (promovido a `COMMON`) e alinhamento não-4KB | Divergência entre estado rastreado vs runtime | Consultar `GetResourceAllocationInfo` e rastrear promoção implícita para `COMMON` |

---

## 2. Causas Raiz Confirmadas na Sessão Real (Pós-Prólogo / Mundo Aberto)

### 2.1. Texturas e Objetos Ausentes / Borrados Pós-Missão Inicial (`play.log` + `larp-gpu::pager`)
- **Evidência Direta (Confirmada no `play.log`):**
  `larp_gpu::pager` reduziu automaticamente o pool de streaming de `3977 MB` para `2376 MB` em GPU NVIDIA 8 GB GDDR7 (`auto_stream_budget = min(process_budget, physical) / 3`).
  Durante exploração em mundo aberto pós-prólogo, o pool manteve `2375.9 / 2376.0 MB` ocupados e registrou **21.871.167 recusas em 60 segundos**, emitindo o aviso literal:
  `while refused, the title may show lower-detail or missing streamed models and textures`.
- **Evidência Upstream (`larpcity/larp v1.3.0` release notes):**
  *"Blurry distant textures on 8 GB cards: raising the stream budget to 2500 to 3500 helps."*
- **Correção na `v1.0.10` (`adaptive_streaming.rs` + `effective_settings.rs` + `HomePage.tsx`):**
  Implementado **Nexus Adaptive Streaming** que lê o orçamento WDDM real via DXGI (`IDXGIAdapter3`) e o histórico do pager para elevar `--stream-budget` com segurança para **`3000 MB`** (`balanced` / `adaptive_x3d`) ou **`3200 MB`** (`texture_integrity`) quando o WDDM está saudável (`>= 6400 MB`), e **`2700 MB`** com alerta quando há pressão de apps em 2º plano.

### 2.2. Super-Sampling Acidental Acima da Resolução Física do Monitor
- **Evidência Direta (Confirmada no `play.log`):**
  `WARN larp_gpu::host: swap chain 2560x1440 on a 1920x1080 monitor ... 44% of each generated frame's pixels are made beyond what the window shows`.
- **Impacto Matemático Correto:** Uma swap chain em `2560x1440` (`3.686.400` px) possui **`+77.78%` mais pixels** do que um painel `1920x1080` (`2.073.600` px). Voltar para `1080p` reduz em **`-43.75%`** os pixels renderizados/apresentados na swap chain (o aviso de `44%` do próprio motor arredonda essa redução), aliviando VRAM e largura de banda GPU. Quando o usuário joga em monitor secundário, espelhamento de projetor ou DSR, o Nexus respeita a escolha sem forçar clamp silencioso (`auto_clamp_oversized_resolution = false` por padrão na `v1.0.11`).
- **Correção na `v1.0.11`:** Detector `resolution_overshoot_monitor` em `diagnostics.rs` atualizado com matemática exata (`+77.78%` / `-43.75%`), separação explícita entre resolução interna (`render=...`) e swap chain (`output=...`), e botão informativo na Home desacoplado do pager.

### 2.3. Separação Honesta entre FPS Base, FPS Apresentado e Telemetria VRAM
- `diagnostics.rs` registra separadamente **FPS Base (Título)** (`aggregates.avg_fps`, `1% low`, `P50/P95/P99`) de **FPS Apresentado** (`estimated_presented_fps`), comparando explicitamente `frame_generation` pedido no `settings.ini` contra o multiplicador efetivo reportado pelo runtime no `play.log`.
- `hardware.rs` esclarece que `IDXGIAdapter3::QueryVideoMemoryInfo` reflete o orçamento WDDM global do adaptador e uso local do processo chamador (launcher), utilizando contadores **PDH `\GPU Process Memory(*)\Local Usage`** para isolar VRAM do `larp.exe` versus aplicativos em 2º plano (banner exibido na Home apenas quando `non_game_vram_mb > 4096 MB`).
