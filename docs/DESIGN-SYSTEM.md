# Design System — Nexus LARP Launcher

Direção visual **Dark Cinematic** aplicada ao Nexus LARP Launcher v2.0.0.

## Paleta Oficial
| Token | Hex | Aplicação |
|-------|-----|-----------|
| Background principal | `#09090F` | Fundo base, inputs profundos e palcos |
| Superfície secundária | `#11111B` | Cards estruturados (`nexus-surface`), barra lateral |
| Superfície elevada | `#191927` | Painéis em destaque (`nexus-panel`), cabeçalhos de modal |
| Roxo principal | `#8B5CF6` | Botão JOGAR, foco ativo, brilho ambiente |
| Roxo secundário | `#A78BFA` | Destaques, badges e títulos técnicos |
| Azul complementar | `#6366F1` | Gradientes de ação e gráficos secundários |
| Texto principal | `#F4F4F5` | Títulos e leitura principal (alto contraste) |
| Texto secundário | `#A1A1AA` | Metadados, subtítulos e explicações |
| Sucesso / Aviso / Erro | `#34D399` / `#FBBF24` / `#F87171` | Estados semânticos padronizados |

## Tipografia & Legibilidade Multi-Resolução
- Escala mínima de corpo ajustada para `14px` com contraste reforçado para legibilidade em telas `1366×768` (TV / Modo Couch), `1080p`, `1440p`, `4K` e ultrawide.
- Layouts fluidos (`w-full`) eliminando margens mortas laterais presentes na v1.0.0.
- Respeito à preferência `animations_enabled` via classe `.reduce-motion`.

## Primitivas Visuais Reutilizáveis (`launcher/src/components/ui/`)
- `ToggleSwitch`: interruptor tátil com halo roxo.
- `SegmentedControl`: seletor segmentado estilo menu de jogos AAA.
- `ChoiceButtons`: seleção direta por botões táteis (resoluções, presets).
- `RangeSlider`: controle contínuo com marcadores e exibição tabular.
- `StatusBadge`: badges semânticas consistentes.
- `TelemetryChart`: gráfico SVG responsivo com tooltip ao passar o mouse e linhas de orçamento, alimentado apenas com amostras reais extraídas dos logs.
