# Auditoria Técnica Completa e Integração do LARP (`docs/LARP-INTEGRATION.md`)

**Escopo auditado:**
- Código-fonte local: `E:\Projetos\Nexus LARP Launcher\larp-main`
- Distribuição compilada de referência: `E:\Projetos\Nexus LARP Launcher\larp-v1.2.3-windows-FULL\Larp` (`BUILD.txt` commit `eb85fe362f24b4c7379e20e68ad657e33910d0b6`, `bin\larp.exe` SHA-256 `7F8B3A5D0E84D1D990CDD184BA95FFA207A73FFE53C0CFC7F81663567C301607`)

---

## 1. Argumentos CLI (`bin\larp.exe`)

Definidos em `apps/larp/src/main.rs:31-185`:

| Subcomando / Opção | Parâmetros / Valores | Comportamento e Referência |
|---|---|---|
| Opção global `--lang <TAG>` | `en`, `de`, `fr`, `es`, `pl`, `pt-BR`, `ru`, `tr`, `zh-CN`, `zh-TW`, `auto` | Define idioma do CLI (`main.rs:38-40, 192`). |
| `run <EXE> [-- <TITLE_ARGS>...]` | `--execute`, `--console <series-x\|series-s>`, `--stream-budget <MB>` (`1..1048576`), `--card-budget <MB>` (`1..1048576`), `--unimplemented <trap\|zero>`, `--strict`, `--lang <TAG>` | Prepara, mapeia e vincula o executável do título; só inicia com `--execute` (`main.rs:106-136`, `apps/larp/src/run.rs`). |
| `nv-profile` *(Windows)* | Sem flags = consulta status; `--mb <1024\|2048>` (Admin); `--remove` (Admin); `--exe <EXE>` | Lê ou configura o Shader Heap NVIDIA (`0x001ABC0F`) no perfil `"Larp (shader heap)"` (`apps/larp/src/nvprofile.rs`). |
| `config` | — | Imprime `language`, `game_dir`, `cache_dir`, `data_dir` efetivos no ambiente atual (`main.rs:330-349`). |
| `zip-logs` | `--lang <TAG>` | Gera `logs/larp-logs-<unix_ts>.zip` com logs e configurações, removendo o nome de usuário do Windows (`apps/larp/src/ziplogs.rs`). |
| `inspect <FILE>` | `--imports`, `--exports` | Resume cabeçalhos PE, seções, imports, TLS e build ID (`main.rs:48-56`). |
| `census [PATHS]...` | `--strict`, `--missing` | Agrega imports PE e cobertura do runtime (`main.rs:60-68`). |
| `lib-exports <LIB>` | `--list` | Lista pares `dll!export` de biblioteca de importação (`main.rs:70-75`). |
| `shader-info [PATHS]...` | `--verbose`, `--disasm` | Localiza e inspeciona contêineres de shader (`main.rs:78-86`). |
| `translate [PATHS]...` | `--validate`, `--pipelines`, `--list`, `--jobs <N>` | Testa tradução offline de shaders (`main.rs:89-104`). |

> **Observação verificada:** `larp.exe` v1.2.3 retorna `larp 0.1.0` em `--version`; a versão do pacote (`v1.2.3`), branch, commit e SHA-256 oficial constam em `Larp\BUILD.txt`.

---

## 2. Scripts Oficiais (`*.cmd`, `*.ps1`, `*.bat`)

| Arquivo | O que executa |
|---|---|
| `configure.cmd` | `powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\configure.ps1" %*` — valida `game_scarlett_master.exe` e grava o caminho resolvido em UTF-8 em `game-dir.txt`. |
| `series-x.cmd` | Chama `bin\launch.ps1 %*` (Series X por padrão). |
| `series-s.cmd` | Chama `bin\launch.ps1 -SeriesS %*` (adiciona `--console series-s`). |
| `bin\launch.ps1` | 1. Lê `game-dir.txt` e `options.ini` (`frame_rate`, `stream_budget`).<br>2. **Remove todas as variáveis `LARP_*` herdadas** (`Get-ChildItem env:LARP_* \| Remove-Item`).<br>3. Define `LARP_CACHE_DIR=Larp\cache`, `LARP_DATA_DIR=Larp\data`, `LARP_FRAME_RATE`, `LARP_DLSS_PATH=bin\dlss`, `LARP_FSR_PATH=bin\fsr`, `LARP_DS_TRIGGERS=1`, `LARP_PROMPTS=auto`, `LARP_TRAINER=1`.<br>4. Passa `-- -skipToIIS` (salvo se `-Intro` for passado).<br>5. Redireciona stdout para `logs\play.log` e stderr para `logs\play.log.err`, anexando `.err` ao final em `play.log`. |
| `2b-Optional-Defender-Exclusion-RunAsAdmin.bat` | Requer Admin para adicionar/remover exclusão do Defender em `cache\pipelines`. **(O Nexus LARP Launcher NÃO cria exclusões nem altera o Defender.)** |

---

## 3. Precedência Exata de Configurações

1. **Via scripts oficiais (`launch.ps1`):** `launch.ps1` apaga qualquer `LARP_*` do shell e injeta `LARP_CACHE_DIR`, `LARP_DATA_DIR`, `LARP_FRAME_RATE` (de `options.ini`), `LARP_DS_TRIGGERS=1`, `LARP_PROMPTS=auto`. Consequentemente, `frame_rate`, `ds_triggers` e `prompts` aparecem como **"fixed by environment"** no menu F10 ao usar `series-s.cmd`/`series-x.cmd`.
2. **Dentro de `larp.exe run` (`apps/larp/src/run.rs`, `crates/larp-hle/src/settings.rs`):**
   - **Console (`series-x` / `series-s`):** CLI `--console` > `menu_style.ini` (`console`) > padrão (`series-x`).
   - **Orçamento de streaming / VRAM (`stream_budget`, `card_budget`):** CLI `--stream-budget` / `--card-budget` > `menu_style.ini` > padrão do título/GPU.
   - **Opções gráficas (`settings.ini` `[picture]`, `[untested]`, `[layer]`):** Variável `LARP_*` > `settings.ini` > padrão interno. Para resolução: `LARP_NATIVE_OUTPUT` > `LARP_NATIVE_SIZE` > `LARP_RESOLUTION` > `settings.ini` (`resolution`).
   - **Opções de inicialização (`menu_style.ini`):** Variável `LARP_*` > `menu_style.ini` > padrão (`extra.rs:300-311`).
   - **Controles (`controls.ini` vs `LARP_*`) — PRECEDÊNCIA INVERTIDA (`mouse.rs:990-1126`):**
     - `LARP_CONTROLS` (`auto` / `mnk` / `pad`) tem prioridade sobre `enabled` no `controls.ini`.
     - Para `sensitivity`, `invert_y`, `wheel_invert`, `vehicle_auto_center`, `keyboard_driving`, `lmb_melee`, `ads_sensitivity`, `walk_scale`, `flight_mouse`, `stick_drag_range` e `walk`, o **`controls.ini` VENCE** sobre a variável `LARP_*` correspondente (env só serve de fallback quando a chave está ausente no `controls.ini`).

---

## 4. Arquivos INI e Diretórios de Configuração

- **`game-dir.txt`** (`Larp\game-dir.txt`): 1 linha UTF-8 com o diretório que contém `game_scarlett_master.exe`.
- **`options.ini`** (`Larp\options.ini`): aceita **apenas** `frame_rate` (`30`, `40`, `60`) e `stream_budget` (`default` ou inteiro `1..9999999`). Qualquer outra chave faz `launch.ps1` abortar.
- **`data\<title_id>\settings.ini`** (`<LARP_DATA_DIR>\<title_id>\settings.ini`): seções `[picture]` (22 chaves), `[untested]` (63 chaves) e `[layer]` (`pipeline_cache_dir`, `keep_graphics_pipelines`).
- **`data\<title_id>\menu_style.ini`**: sem seção; armazena estado do menu (`style`, `see`, `text`, `console`) e opções de inicialização/overlay (`display_mode`, `stretch`, `perf_overlay`, `panel_corner`, `panel_opacity`, `panel_scale`, `panel_color`, `panel_small_detail`, `advisor`, `controls`, `prompts`, `ds_triggers`, `ds_lightbar`, `ds_haptics`, `haptics_gain`, `mfg_unlocker`, `fg_backend`, `stream_budget`, `card_budget`).
- **`controls.ini`**: busca em `LARP_CONTROLS_INI` → `Larp\controls.ini` → `data\<title_id>\controls.ini` → `bin\controls.ini` → `<cwd>\controls.ini`.

---

## 5. Configurações Somente em Execução vs Persistentes (Menu F10 & Overlay F9)

### Persistidas externamente (suportadas antes de abrir o jogo)
- Todas as 87 chaves de `settings.ini` (`[picture]`, `[untested]`, `[layer]`).
- Todas as opções de início e painel em `menu_style.ini` e suas variáveis `LARP_*` correspondentes.
- Todas as ligações e sensibilidades de `controls.ini`.

### Somente em execução / ação especial (não simular como arquivo INI)
- **`panel_shown` (F9 / F10):** alterna a visibilidade instantânea em tempo de execução; para pré-configurar antes de abrir o jogo, usa-se `perf_overlay` em `menu_style.ini` (`0`, `mini`, `1`) ou `LARP_PERF_OVERLAY` (`0`/`off`, `mini`/`small`, `1`/`medium`).
- **`heap` (NVIDIA Shader Heap):** altera registro do driver NVIDIA via `larp.exe nv-profile --mb <1024|2048>` (exige UAC). Não existe em INI.
- **`export` / `import` / `restart` do F10:** ações de runtime do overlay F10 (`extra.rs`).

---

## 6. Cache, Shaders, Pipelines e DirectStorage

Sob `<LARP_CACHE_DIR>` (padrão `%LOCALAPPDATA%\larp\cache`, ou `Larp\cache`):
1. `images\` (`larp-loader/src/windows.rs:55-59`): cópias PE preparadas.
2. `shaders\` (`larp-gpu/src/shader_cache.rs:30-190`): cache endereçado por conteúdo BLAKE3 (`<2-hex>/<62-hex>`). Invalida automaticamente ao alterar código do tradutor ou flags de shader.
3. `pipelines\` (ou `LARP_PIPELINE_CACHE_DIR` / `pipeline_cache_dir`):
   - `blobs-windows-v1-<adapter_blake3>-<driver_u64_hex>-<plain|pix>\`: blobs compilados isolados por GPU, driver e modo PIX (`pipeline/blobs.rs:104-117, 364-391`).
   - `created-pipelines.bin` (`VICPSOS1`), `created-shaders.bin` (`VICPSHD1`), `quad-pipelines.txt`, `drawn-pipelines.txt`.
4. `dstorage\` (`dstorage/store.rs:12-28, 212-296`): `data.bin` + `index.bin` (cap padrão `256 GiB` via `LARP_DSTORAGE_CACHE_GB`).
5. `bin\shader-replace\`: shaders de substituição pré-compilados (`.dxil`, `.views`, `.interface`), mais `heap-2097152\` e `nvidia-od\`.

---

## 7. Logs, Códigos de Saída e Diagnóstico de Crashes

- **`logs\play.log` / `logs\play.log.err`**: stdout + stderr (`tracing` em nível `info` na build release).
- **`data\<title_id>\crashes.log`** (`crates/larp-loader/src/crash.rs`): exceções nativas, stack frames (`#0..#39`), registradores e falhas de GPU (`larp: host GPU failure: ...`).
- **Códigos de saída mapeados (`docs/troubleshooting-and-crashes.md` + código-fonte):**
  - `-2005270523` (`0x887A0005`): `DXGI_ERROR_DEVICE_REMOVED`.
  - `-2005270522` (`0x887A0006`): `DXGI_ERROR_DEVICE_HUNG`.
  - `-1073741819` (`0xC0000005`): Access Violation.
  - `-1073740791` (`0xC0000409`): Abort `WaterTarget` / falta de cópia host ou commit/iGPU.
  - `78` (`0x4E`): GPU sem suporte DXR (pós-v1.2.3).
  - `-2147483645` (`0x80000003`): Breakpoint/assert do título; offsets conhecidos em `crashes.log`: `+0x3e42541` (`ttdb_graphics.ttpf` ausente), `+0x247af2d` (resolução/UI pool), `+0x2219650` (Series S + DLAA nativo), `+0x2237178`/`+0x2237320` (`appdata0.rpf`), `+0x1ce6e13`/`+0x29defb1` (`.rpf` truncado), `+0x4dcbc9d` (lock de áudio espacial), `+0x2215c35`/`+0x23cf683` (watchdog de 30s).

---

## 8. Diferenças Verificadas: `larp-main` vs `larp-v1.2.3-windows-FULL`

1. **`larp-main` está à frente da v1.2.3 (`eb85fe36`)**:
   - **Novidades no `larp-main` ausentes no `larp.exe` v1.2.3:** `LARP_RESIDENCY_PRIORITY`, `LARP_PIX_MARKERS`, `LARP_DS_TRIGGER_STRENGTH`, `LARP_TITLE_MEMORY`, `LARP_KEEP_WORLD_LOAD`, `LARP_QUAD_PREWARM`, `LARP_ALLOW_NO_RT` (exit `78`), `LARP_WHEEL_SENS`, `LARP_VOICE_LOG`, e a correção de lock em `xgamesave::migrate()` (`xgamesave.rs:322-349`).
   - **Chaves renomeadas em `settings.rs` (`RENAMED_KEYS`, 21 chaves `[untested]`):** a v1.2.3 escreve e lê os nomes antigos (`lod_scale`, `tex_lod_scale_*`, `manual_mip_bias`, `ped_max_texture_quality`, `ped_prop_max_texture_quality`, `vehicle_max_texture_quality`, `weapon_max_texture_quality`, `decoration_resolution_shift`, `max_tex_upgrades_per_frame`), enquanto `larp-main` migrou para os novos nomes (`object_detail_distance`, `texture_distance_*`, `texture_level_bias`, etc.) mantendo `RENAMED_KEYS` para leitura retrocompatível. **O Nexus LARP Launcher preserva o esquema exato da versão instalada para não gerar falsos "unknown key" na v1.2.3.**
   - **`controls.example.ini`:** na v1.2.3 usa `; profile = modern` e `keyboard_driving = 0`; no `larp-main\docs\controls.example.ini` usa `profile = classic` e `keyboard_driving = 1`.
   - **`README.txt` da v1.2.3:** ainda traz cabeçalho `larp v1.1.6` desatualizado apesar de `BUILD.txt` ser `v1.2.3`.

---

## 9. Matriz Completa de Configurações do LARP

### 9.1 Inicialização, Perfil de Console e Arquivos Base

| Nome Interno | Nome Apresentado | Descrição | Tipo | Valores Aceitos | Padrão | Arquivo / Variável | Compat. Versão | Impacto Desempenho | Reinício | Referência Código-Fonte |
|---|---|---|---|---|---|---|---|---|---|---|
| `console` | Perfil do Console | Modelo Xbox emulado pelo título | Enum | `series-x`, `series-s` | `series-x` | `--console` / `menu_style.ini` | Todas | Alto (define alvos/heaps/VRAM) | Sim | `apps/larp/src/run.rs:91-97` |
| `frame_rate` | Limite de FPS | Meta de quadros por segundo | Enum | `30`, `40`, `60` (`1..1000` via env) | `60` (`options.ini`) / `30` (título) | `options.ini`, `settings.ini`, `LARP_FRAME_RATE` | Todas | Alto | Não (`Now`) | `larp-game/src/settings.rs:297-308` |
| `stream_budget` | Orçamento de Streaming (MB) | Limite de geometria/texturas em VRAM | Int/Enum | `default` ou `1..9999999` MB | `default` | `options.ini`, `--stream-budget`, `menu_style.ini` | Todas | Alto (evita estouro 8 GB) | Sim | `apps/larp/src/run.rs:892-893` |
| `card_budget` | Orçamento da GPU (MB) | Limite de VRAM reportado à camada | Int | `4096..12288` / `1..1048576` MB | Auto GPU | `--card-budget`, `menu_style.ini` | Todas | Médio–Alto | Sim | `apps/larp/src/main.rs:128-135` |
| `display_mode` | Modo de Exibição | Janela normal ou tela cheia sem bordas | Enum | `windowed`, `borderless` | `windowed` | `menu_style.ini`, `LARP_DISPLAY_MODE` | Todas | Baixo | Não (`Now`) | `larp-gpu/src/host.rs:14888` |
| `stretch` | Esticar Imagem | Preenche monitor sem letterbox | Bool | `0`, `1` | `0` | `menu_style.ini`, `LARP_STRETCH` | Todas | Nulo | Sim | `larp-gpu/src/planes.rs:335` |
| `LARP_DATA_DIR` | Diretório de Dados/Saves | Pasta persistente de saves e `settings.ini` | Path | Caminho válido de pasta | `%LOCALAPPDATA%\larp\data` | `LARP_DATA_DIR` | Todas | Nulo | Sim | `larp-core/src/config.rs:29,92-99` |
| `LARP_CACHE_DIR` | Diretório de Cache | Pasta de shaders, pipelines, dstorage | Path | Caminho válido de pasta | `%LOCALAPPDATA%\larp\cache` | `LARP_CACHE_DIR` | Todas | Depende do SSD/NVMe | Sim | `larp-core/src/config.rs:28,92-99` |
| `skipToIIS` / `-Intro` | Pular Vídeo Introdutório | Passa `-skipToIIS` ao título | Bool | com `-skipToIIS` / sem `-skipToIIS` | Ativo (`-skipToIIS`) | CLI após `--` (`launch.ps1:61`) | Todas | Nulo | Sim | `bin/launch.ps1:61` |

### 9.2 Configurações de Imagem (`settings.ini` → `[picture]`)

| Nome Interno | Nome Apresentado | Descrição | Tipo | Valores Aceitos | Padrão | Arquivo / Variável | Compat. | Impacto Desempenho | Reinício | Código-Fonte |
|---|---|---|---|---|---|---|---|---|---|---|
| `language` | Idioma do Overlay/Menu | Idioma do F9, F10 e Advisor | Enum | `default`, `en`, `de`, `fr`, `pl`, `tr`, `zh-CN`, `zh-TW`, `es`, `pt-BR`, `ru` | `default` (`auto`) | `settings.ini`, `LARP_LANGUAGE` | Todas (ru em v1.2.3+) | Nulo | Não (`Now`) | `settings.rs:250-270` |
| `resolution` | Resolução de Saída | Alvos de render e backbuffers | Enum | `default`, `3840x2160`, `5120x1440`, `3440x1440`, `2560x1440`, `1920x1080`, `1664x936`, `1280x720` | Console (`1080p` S / `4K` X) | `settings.ini`, `LARP_RESOLUTION` | Todas | Muito Alto (VRAM/GPU) | **Sim (`Start`)** | `settings.rs:272-295` |
| `upscaler` | Upscaler | Reconstrutor de imagem | Enum | `default`, `off`, `dlss`, `fsr`, `dittosr` | DLSS (se pronto) / FSR | `settings.ini`, `LARP_UPSCALER` | Todas | Alto | Frame reset (`Reset`) | `settings.rs:310-318` |
| `upscaler_mode` | Modo do Upscaler | Escala interna de renderização | Enum | `default`, `native`, `ultra quality`, `quality`, `balanced`, `performance`, `ultra performance` | `performance` | `settings.ini`, `LARP_UPSCALER_SCALE` | Todas | Muito Alto | Frame reset (`Reset`) | `settings.rs:320-335` |
| `upscaler_sharpening` | Nitidez do Upscaler | Nitidez FSR/NIS | Enum | `default`, `off`, `0.1`..`1` | `off` | `settings.ini`, `LARP_SHARPENING` | Todas | Muito Baixo | Não (`Now`) | `settings.rs:337-357` |
| `hud_placement` | Posição do HUD | Radar em ultrawide (experimental) | Enum | `default`, `centered`, `screen edges` | `centered` | `settings.ini`, `LARP_HUD_PLACEMENT` | Todas | Nulo | Não (`Now`) | `settings.rs:359-367` |
| `hud_scale` | Escala do HUD | Tamanho do radar (experimental) | Enum | `default`, `50%`, `75%`, `100%`, `125%`, `150%` | `100%` | `settings.ini`, `LARP_HUD_SCALE` | Todas | Nulo | Não (`Now`) | `settings.rs:369-377` |
| `exposure` | Exposição (EV) | Brilho em EV da cena final | Enum | `default`, `-2.0`..`+2.0` | `0.0` | `settings.ini`, `LARP_EXPOSURE` | Todas | Nulo | Não (`Now`) | `settings.rs:379-401` |
| `frame_generation` | Geração de Quadros | Multiplicador de quadros gerados | Enum | `default`, `off`, `2x`, `3x`, `4x`, `5x`, `6x` | `off` | `settings.ini`, `LARP_FRAME_GENERATION` | Todas | Alto (FPS ↑ / VRAM ↑) | Não (`Now`) | `settings.rs:403-411` |
| `frame_generator` | Gerador de Quadros | Motor de Frame Gen | Enum | `default`, `dlss`, `fsr`, `mvfg`, `ditto` | DLSS / FSR | `settings.ini`, `LARP_FRAME_GENERATOR` | Todas | Médio | Não (`Now`) | `settings.rs:413-421` |
| `reflex` | NVIDIA Reflex | Redução de latência de entrada | Enum | `default`, `off`, `on`, `boost` | `on` | `settings.ini`, `LARP_REFLEX` | Todas | Baixo (latência ↓) | Não (`Now`) | `settings.rs:423-431` |
| `texture_detail` | Detalhe de Textura | Redução global de mipmaps | Enum | `default`, `full`, `1 level down`, `2 levels down` | `full` | `settings.ini`, `LARP_TEXTURE_DETAIL` | Todas | Alto (VRAM ↓ ~75%/nível) | Não (`Now`) | `settings.rs:433-441` |
| `nvapi_cvv` | NVAPI CPU-Visible VRAM | VRAM visível por CPU via NVAPI (ReBAR) | Enum | `default`, `off`, `on` | `off` | `settings.ini`, `LARP_CVV` | v1.1.6+ | Baixo–Médio | **Sim (`Start`)** | `settings.rs:443-451` |
| `first_person` | Visão em Primeira Pessoa | Câmera em 1ª pessoa (F7) | Enum | `default`, `off`, `on` | `off` | `settings.ini`, `LARP_FIRST_PERSON` | Build 1.0.2.1 | Nulo | Não (`Now`) | `settings.rs:453-461` |
| `scaling_mode` | Escala Interna (Título) | Escala nativa quando upscaler = off | Enum | `default`, `1/1`, `1/2`, `2/3`, `3/4`, `4/5`, `5/6`, `7/8`, `9/10`, `11/12`, `14/15`, `29/30` | `2/3` (título) | `settings.ini` | Todas | Alto | Frame reset (`Reset`) | `settings.rs:463-484` |
| `taa` | Anti-Aliasing Temporal | TAA próprio do título | Enum | `default`, `0`, `1`, `2` | Padrão título | `settings.ini` | Todas | Médio | Frame reset (`Reset`) | `settings.rs:486-495` |
| `motion_blur` | Desfoque de Movimento | Ativa motion blur do título | Enum | `default`, `off`, `on` | Padrão título | `settings.ini` | Todas | Baixo | Frame reset (`Reset`) | `settings.rs:497-506` |
| `motion_blur_limit` | Limite de Desfoque | Comprimento máximo do blur | Enum | `default`, `4`, `8`, `12`, `16`, `24`, `32` | `16` | `settings.ini` | Todas | Baixo | Não (`Now`) | `settings.rs:508-518` |
| `motion_blur_scale` | Intensidade de Desfoque | Fator multiplicador do blur | Enum | `default`, `0.25`, `0.5`, `0.75`, `1`, `1.5`, `2` | `1` | `settings.ini` | Todas | Baixo | Não (`Now`) | `settings.rs:520-528` |
| `gamma` | Gama | Curva gama (`gamma * 0.0533 + 1.6`) | Int | `default`, `0..30` | `15` (2.4) | `settings.ini` | Todas | Nulo | Não (`Now`) | `settings.rs:530-547` |
| `sync_interval` | Intervalo VSync | Divisor de taxa de atualização (cap=0) | Enum | `default`, `1`, `2`, `3`, `4` | Padrão título | `settings.ini` | Todas | Médio | Frame reset (`Reset`) | `settings.rs:549-558` |

### 9.3 Camada, Overlay F9, Frame Gen Avançado e Shader Heap

| Nome Interno | Nome Apresentado | Descrição | Tipo | Valores Aceitos | Padrão | Arquivo / Variável | Compat. | Impacto | Reinício | Código-Fonte |
|---|---|---|---|---|---|---|---|---|---|---|
| `pipeline_cache_dir` | Pasta Cache de Pipelines | Pasta alternativa para blobs de PSO | Path | `default` ou caminho sem `;`/`#` | `cache\pipelines` | `settings.ini [layer]`, `LARP_PIPELINE_CACHE_DIR` | Todas | E/S em SSD | Sim | `larp-hle/src/settings.rs:428` |
| `keep_graphics_pipelines` | Manter PSOs Gráficos na RAM | Retém todos PSOs aquecidos (64 GB+ RAM) | Enum | `default`, `off`, `on` | `off` | `settings.ini [layer]`, `LARP_KEEP_GRAPHICS_PIPELINES` | Todas | Muito Alto RAM | Sim | `apps/larp/src/run.rs:40,328-343` |
| `perf_overlay` | Overlay de Desempenho (F9) | Painel de telemetria nativo | Enum | `0`/`off`, `mini`/`small`, `1`/`medium` | `0` | `menu_style.ini`, `LARP_PERF_OVERLAY` | Todas | Mínimo | Sim (início) | `larp-gpu/src/overlay/perf.rs:49-53` |
| `panel_corner` | Canto do Painel F9 | Posição na tela | Enum | `top-left`, `top-right`, `bottom-left`, `bottom-right` | `top-left` | `menu_style.ini`, `LARP_PANEL_CORNER` | Todas | Nulo | Sim | `larp-gpu/src/overlay/panels.rs:56-66` |
| `panel_opacity` | Opacidade do Painel | Transparência de fundo (%) | Int | `0`, `25`, `50`, `75`, `100` | `50` | `menu_style.ini`, `LARP_PANEL_OPACITY` | Todas | Nulo | Sim | `panels.rs:68-70,108` |
| `panel_scale` | Escala do Painel | Tamanho do painel (%) | Int | `50..200` | `100` | `menu_style.ini`, `LARP_PANEL_SCALE` | Todas | Nulo | Sim | `panels.rs:117-129` |
| `panel_color` | Cor do Painel | Paleta de fundo do painel | Enum | `black`, `plum`, `graphite`, `navy`, `petrol`, `forest`, `wine`, `violet`, `brown`, `midnight` | `black` | `menu_style.ini`, `LARP_PANEL_COLOR` | Todas | Nulo | Sim | `panels.rs:30-52` |
| `panel_small_detail` | Detalhes no Painel Pequeno | Exibe frametime e 1% low no modo mini | Bool | `0`, `1` | `1` | `menu_style.ini`, `LARP_PANEL_SMALL_DETAIL` | Todas | Nulo | Sim | `panels.rs:16,72-87` |
| `fg_backend` | Backend de Frame Gen | NGX padrão ou Streamline | Enum | `ngx`, `streamline` (`sl`) | `ngx` | `menu_style.ini`, `LARP_FG_BACKEND` | Todas | Médio | Sim | `larp-gpu/src/slfg.rs:80` |
| `mfg_unlocker` | MFG Unlocker | Multi-Frame Gen (RTX 30/40/50) | Bool | `0`, `1` | `0` | `menu_style.ini`, `LARP_MFG_UNLOCKER` | Todas | Alto | Sim | `larp-gpu/src/mfg.rs:78` |
| `advisor` | Avisos de Hardware (Advisor) | Alerta de Shader Heap / RAM XMP | Bool | `1`, `0` | `1` | `menu_style.ini`, `LARP_NO_ADVISOR` (inverso) | Todas | Nulo | Sim | `apps/larp/src/advisor.rs:12` |
| `nv-profile` (`0x001ABC0F`) | NVIDIA Shader Heap | Memória do compilador/heap NVIDIA | CLI Admin | `1024`, `2048` MiB (ou `--remove`) | `512` (driver) | `larp.exe nv-profile --mb <MB>` | NVIDIA | Crítico (evita `0x887A0005`) | Sim (antes) | `apps/larp/src/nvprofile.rs` |

### 9.4 Controles e Háptica (`controls.ini` + `menu_style.ini` + `LARP_*`)

| Nome Interno | Nome Apresentado | Descrição | Tipo | Valores Aceitos | Padrão | Arquivo / Variável | Compat. | Impacto | Reinício | Código-Fonte |
|---|---|---|---|---|---|---|---|---|---|---|
| `controls` / `enabled` | Modo de Entrada | Ativo: Auto, Teclado/Mouse ou Controle | Enum | `auto`, `mnk`, `pad` | `auto` | `LARP_CONTROLS`, `menu_style.ini` | Todas | Nulo | Sim | `gameinput/mouse.rs:40-54` |
| `prompts` | Ícones dos Botões | Ícones exibidos na UI do jogo | Enum | `auto`, `xbox`, `playstation`, `keys` | `auto` | `menu_style.ini`, `LARP_PROMPTS` | Todas | Nulo | Sim | `apps/larp/src/run.rs:638-657` |
| `profile` | Layout de Teclas | Preset do `controls.ini` | Enum | `modern`, `classic`, `custom` | `modern` | `controls.ini` | Todas | Nulo | Sim | `gameinput/mouse.rs:1053` |
| `sensitivity` | Sensibilidade do Mouse | Multiplicador da câmera por mouse | Float | `> 0.05` (ex.: `0.1..5.0`) | `1.0` | `controls.ini`, `LARP_MOUSE_SENS` | Todas | Nulo | Sim | `mouse.rs:990-995` |
| `ads_sensitivity` | Sensibilidade ao Mirar (ADS) | Multiplicador durante mira | Float | `0.1..2.0` | `1.0` | `controls.ini`, `LARP_ADS_SENS` | Todas | Nulo | Sim | `mouse.rs:1106` |
| `invert_y` | Inverter Eixo Y | Inverte movimento vertical da câmera | Bool | `0`, `1` | `0` | `controls.ini`, `LARP_MOUSE_INVERT_Y` | Todas | Nulo | Sim | `mouse.rs:996-998` |
| `wheel_invert` | Inverter Roda do Mouse | Inverte scroll da roda | Bool | `0`, `1` | `0` | `controls.ini`, `LARP_WHEEL_SCROLL_INVERT` | Todas | Nulo | Sim | `mouse.rs:999-1001` |
| `LARP_MOUSE_CAMERA` | Câmera Direta 1:1 | Movimento direto do mouse na câmera | Enum | `direct`, `stick` | `direct` | `LARP_MOUSE_CAMERA` | Todas | Nulo | Sim | `hle/src/mousehook.rs:83` |
| `vehicle_auto_center` | Auto-Centralizar Câmera Veículo | Centralização automática ao dirigir | Enum | `1` (`on`), `auto`, `0` (`off`) | `1` | `controls.ini`, `LARP_VEHICLE_AUTO_CENTER` | Todas | Nulo | Sim | `mouse.rs:1002-1006` |
| `keyboard_driving` | Direção por Teclado | W/S acelera/freia no volante | Bool | `0`, `1` | `0` | `controls.ini`, `LARP_KEYBOARD_DRIVING` | Todas | Nulo | Sim | `mouse.rs:1082-1083` |
| `lmb_melee` | Botão Esquerdo Corpo a Corpo | LMB ataca desarmado a pé | Bool | `0`, `1` | `0` | `controls.ini`, `LARP_LMB_MELEE` | Todas | Nulo | Sim | `mouse.rs:1101` |
| `walk_scale` | Velocidade de Caminhada | Fator do analógico ao segurar `walk` | Float | `0.1..0.95` | `0.4` | `controls.ini`, `LARP_WALK_SCALE` | Todas | Nulo | Sim | `mouse.rs:1113` |
| `stick_drag_range` | Alcance Stick Drag | Contagens de mouse até 100% do stick | Int | `50..5000` | `400` | `controls.ini`, `LARP_STICK_DRAG_RANGE` | Todas | Nulo | Sim | `mouse.rs:1124` |
| `flight_mouse` | Voar com Mouse | Mouse controla arfagem/rolagem no voo | Bool | `0`, `1` | `0` | `controls.ini`, `LARP_FLIGHT_MOUSE` | Todas | Nulo | Sim | `mouse.rs:1119` |
| `LARP_MAP_MOUSE` | Mouse no Mapa | Interação com o mapa mundial | Enum | `1` (completo), `wheel`, `0` | `1` | `LARP_MAP_MOUSE` | `wheel` em v1.2.3+ | Nulo | Sim | `hle/src/mapmouse.rs:129` |
| `ds_triggers` | Gatilhos Adaptativos DualSense | Efeitos de resistência no R2/L2 | Bool | `0`, `1` | `1` | `menu_style.ini`, `LARP_DS_TRIGGERS` | Todas | Nulo | Sim | `playstation.rs:150` |
| `ds_lightbar` | Barra de Luz DualSense/DS4 | Cor dinâmica no controle PlayStation | Enum/Hex | `1`/`auto`, `0`/`off`, hex RGB | `1` | `menu_style.ini`, `LARP_DS_LIGHTBAR` | DS4 em v1.2.3+ | Nulo | Sim | `playstation.rs:244` |
| `ds_haptics` | Háptica DualSense | Vibração de áudio háptica | Bool | `0`, `1` | `1` | `menu_style.ini`, `LARP_DS_HAPTICS` | Todas | Nulo | Sim | `haptics.rs:449` |
| `haptics_gain` | Ganho Háptico (dB) | Intensidade da háptica DualSense | Float | `-12..+18` dB | `8.0` | `menu_style.ini`, `LARP_HAPTICS_GAIN_DB` | Todas | Nulo | Sim | `haptics.rs:200` |
| `ds_trigger_strength` | Força Gatilhos DualSense | Atenuação dos gatilhos adaptativos | Float | `0.0..1.0` | `1.0` | `menu_style.ini`, `LARP_DS_TRIGGER_STRENGTH` | **> v1.2.3 (main)** | Nulo | Sim | `playstation.rs:369` |

### 9.5 Configurações Experimentais (`settings.ini` → `[untested]`)

> **Aviso de risco:** Todas as 63 chaves abaixo pertencem à seção `[untested]` de `settings.ini` (`crates/larp-game/src/settings.rs:559-640`). Seu efeito no host é experimental ou parcialmente mapeado; alterações agressivas (como sombras RT em `ultra` ou escalas de LOD elevadas) podem aumentar significativamente o uso de VRAM ou causar instabilidade em GPUs de 8 GB.

| Chave v1.2.3 (`settings.ini`) | Chave `larp-main` (se renomeada) | Nome Apresentado | Valores Aceitos | Reinício |
|---|---|---|---|---|
| `desired_fps` | *(mesma)* | Taxa de Quadros Desejada (título) | `default`, `30`, `40`, `60` | Não (`Now`) |
| `directional_shadow_quality` | *(mesma)* | Qualidade de Sombras Solares | `default`, `low`, `medium`, `high`, `ultra` | `Reset` |
| `global_illumination_quality` | *(mesma)* | Qualidade da Iluminação Global | `default`, `low`, `medium`, `high`, `ultra` | `Reset` |
| `graphics_quality_preset` | *(mesma)* | Preset Gráfico do Título | `default`, `0`, `1`, `2`, `3` | `Now` |
| `lighting_quality` | *(mesma)* | Qualidade de Iluminação | `default`, `low`, `medium`, `high`, `ultra` | `Now` |
| `local_shadow_quality` | *(mesma)* | Sombras de Luzes Locais | `default`, `low`, `medium`, `high`, `ultra` | `Reset` |
| `mirror_quality` | *(mesma)* | Qualidade de Espelhos | `default`, `low`, `medium`, `high`, `ultra` | `Reset` |
| `particle_quality` | *(mesma)* | Qualidade de Partículas | `default`, `low`, `medium`, `high`, `ultra` | `Now` |
| `reflection_quality` | *(mesma)* | Qualidade de Reflexos | `default`, `low`, `medium`, `high`, `ultra` | `Reset` |
| `subsurface_scatter_quality` | *(mesma)* | Dispersão Subsuperficial (Pele) | `default`, `low`, `medium`, `high`, `ultra` | `Reset` |
| `tessellation` | *(mesma)* | Tesselação Geral | `default`, `low`, `medium`, `high`, `ultra` | `Now` |
| `texture_quality` | *(mesma)* | Qualidade de Textura (título) | `default`, `low`, `medium`, `high`, `ultra` | `Now` |
| `volumetrics_quality` | *(mesma)* | Qualidade Volumétrica | `default`, `low`, `medium`, `high`, `ultra` | `Now` |
| `water_quality` | *(mesma)* | Qualidade da Água | `default`, `low`, `medium`, `high`, `ultra` | `Now` |
| `async_compute_enabled` | *(mesma)* | Async Compute | `default`, `off`, `on` | `Now` |
| `alpha_transmission` | *(mesma)* | Transmissão em Superfícies Finas | `default`, `low`, `medium`, `high`, `ultra` | `Now` |
| `bvh_quality` | *(mesma)* | Qualidade da Estrutura Ray Tracing (BVH) | `default`, `low`, `medium`, `high`, `ultra` | `Now` |
| `damage_models_enabled` | *(mesma)* | Modelos de Dano | `default`, `off`, `on` | `Now` |
| `decal_quality` | *(mesma)* | Qualidade de Decais | `default`, `low`, `medium`, `high`, `ultra` | `Now` |
| `decoration_resolution_shift` | `decoration_texture_shift` | Redução de Textura de Decoração (2^n) | `default`, `0`, `1`, `2`, `3` | `Reset` |
| `deepsurface_quality` | *(mesma)* | Deformação de Superfícies (Areia/Lama) | `default`, `low`, `medium`, `high`, `ultra` | `Reset` |
| `directional_screen_space_shadow_quality` | *(mesma)* | Sombras Screen-Space do Sol | `default`, `0`, `1`, `2`, `3` | `Now` |
| `fur_display_quality` | *(mesma)* | Qualidade de Pelos | `default`, `low`, `medium`, `high`, `ultra` | `Now` |
| `grass_lod` | *(mesma)* | Distância de Detalhe da Grama | `default`, `0.25`, `0.5`, `0.75`, `1`, `1.5`, `2`, `4` | `Now` |
| `hair_gpu_memory_budget` | *(mesma)* | Orçamento VRAM para Cabelos | `default`, `low`, `medium`, `high`, `ultra` | `Now` |
| `hair_simulation_quality` | *(mesma)* | Simulação de Cabelo | `default`, `low`, `medium`, `high`, `ultra` | `Now` |
| `lod_scale` | `object_detail_distance` | Distância de Detalhe de Objetos | `default`, `0.25`..`4` | `Now` |
| `tex_lod_scale_global` | `texture_distance_all` | Distância de Texturas (Global) | `default`, `0.25`..`4` | `Now` |
| `tex_lod_scale_mat_high` | `texture_distance_high_mat` | Distância Materiais Altos | `default`, `0.0625`..`1` | `Now` |
| `tex_lod_scale_mat_med` | `texture_distance_medium_mat` | Distância Materiais Médios | `default`, `0.125`..`2` | `Now` |
| `tex_lod_scale_mat_low` | `texture_distance_low_mat` | Distância Materiais Baixos | `default`, `0.25`..`4` | `Now` |
| `tex_lod_scale_buildings` | `texture_distance_buildings` | Distância de Prédios | `default`, `0.25`..`4` | `Now` |
| `tex_lod_scale_objects` | `texture_distance_objects` | Distância de Objetos | `default`, `0.25`..`4` | `Now` |
| `tex_lod_scale_hd` | `texture_distance_hd_models` | Distância Modelos HD | `default`, `0.25`..`4` | `Now` |
| `tex_lod_scale_orphan_hd` | `texture_distance_lone_hd` | Distância Modelos HD Isolados | `default`, `0.25`..`4` | `Now` |
| `tex_lod_scale_lod` | `texture_distance_distant` | Distância Modelos Distantes | `default`, `0.5`..`8` | `Now` |
| `tex_lod_scale_slod1..4` | `texture_distance_far_1..4` | Distância SLOD 1..4 | `default`, faixas crescentes até `128` | `Now` |
| `small_cull_threshold` | *(mesma)* | Corte de Objetos Pequenos | `default`, `0`, `0.5`, `1`, `2`, `4` | `Now` |
| `max_tex_upgrades_per_frame` | `texture_upgrades_a_frame` | Upgrades de Textura por Quadro | `default`, `1`, `2`, `5`, `10`, `20`, `40` | `Now` |
| `texture_streaming_quality` | *(mesma)* | Qualidade do Streaming de Texturas | `default`, `low`, `medium`, `high`, `ultra` | `Now` |
| `lens_flares_screen_res_div_exponent` | *(mesma)* | Divisão de Resolução de Lens Flare | `default`, `0..4` | `Now` |
| `ped_max_texture_quality` | `people_texture_limit` | Limite de Textura de Pessoas | `default`, `low..ultra` | `Now` |
| `ped_prop_max_texture_quality` | `people_props_texture_limit` | Limite de Textura de Acessórios | `default`, `low..ultra` | `Now` |
| `pom_quality` | *(mesma)* | Parallax Occlusion Mapping | `default`, `low..ultra` | `Now` |
| `rt_directional_shadows` | *(mesma)* | Sombras Solares por Ray Tracing | `default`, `low..ultra` | `Now` |
| `rt_local_shadows` | *(mesma)* | Sombras Locais por Ray Tracing | `default`, `low..ultra` | `Now` |
| `rt_lod_light_shadows` | *(mesma)* | Luzes Distantes por Ray Tracing | `default`, `off`, `on` | `Now` |
| `rt_dynamic_shadows` | *(mesma)* | Sombras Dinâmicas por Ray Tracing | `default`, `off`, `on` | `Now` |
| `shadow_alpha_shadow_quality` | *(mesma)* | Sombras de Transparência | `default`, `low..ultra` | `Now` |
| `shadow_alpha_tinted_shadows` | *(mesma)* | Sombras Coloridas em Transparência | `default`, `off`, `on` | `Now` |
| `shadow_grass_shadows` | *(mesma)* | Sombras da Grama | `default`, `low..ultra` | `Now` |
| `shadow_long_shadows` | *(mesma)* | Sombras Longas | `default`, `off`, `on` | `Now` |
| `shadow_particle_shadows` | *(mesma)* | Sombras de Partículas | `default`, `off`, `on` | `Now` |
| `shadow_soft_shadows` | *(mesma)* | Sombras Suaves | `default`, `low..ultra` | `Reset` |
| `sharpen_intensity` | *(mesma)* | Força de Nitidez (Avançado) | `default`, `0`..`2` | `Now` |
| `ssro_sample_count` | *(mesma)* | Amostras SSRO | `default`, `1`, `2`, `4`, `8` | `Now` |
| `transfer_queues_enabled` | *(mesma)* | Filas de Transferência | `default`, `off`, `on` | `Now` |
| `tree_quality` | *(mesma)* | Qualidade de Árvores | `default`, `low..ultra` | `Now` |
| `tree_tessellation_enabled` | *(mesma)* | Tesselação de Árvores | `default`, `off`, `on` | `Now` |
| `imposter_quality` | *(mesma)* | Qualidade de Imposters | `default`, `low..ultra` | `Now` |
| `vehicle_lod_bias` | *(mesma)* | Viés de Detalhe de Veículos | `default`, `-1`..`1` | `Now` |
| `vehicle_max_texture_quality` | `vehicle_texture_limit` | Limite de Textura de Veículos | `default`, `low..ultra` | `Now` |
| `vehicle_hd_count` | *(mesma)* | Quantidade de Veículos HD | `default`, `0`..`8` | `Now` |
| `volumetrics_lighting_quality` | *(mesma)* | Iluminação Volumétrica | `default`, `low..ultra` | `Reset` |
| `volumetrics_raymarch_resolution_unclamped` | *(mesma)* | Raymarch Volumétrico Sem Limite | `default`, `off`, `on` | `Reset` |
| `water_lighting_quality` | *(mesma)* | Iluminação da Água | `default`, `low..ultra` | `Reset` |
| `water_reflection_res_x` / `res_y` | *(mesma)* | Resolução de Reflexo da Água | `256..2048` / `128..1024` | `Now` |
| `water_reflection_ssr` | *(mesma)* | Reflexo SSR na Água | `default`, `off`, `on` | `Now` |
| `water_simulation_quality` | *(mesma)* | Simulação de Água | `default`, `low..ultra` | `Reset` |
| `water_surface_wave_sim_quality` | *(mesma)* | Simulação de Ondas | `default`, `low..ultra` | `Now` |
| `water_tessellation_quality` | *(mesma)* | Tesselação da Água | `default`, `low..ultra` | `Now` |
| `weapon_max_texture_quality` | `weapon_texture_limit` | Limite de Textura de Armas | `default`, `low..ultra` | `Now` |
| `world_height_shadow_quality` | *(mesma)* | Sombras de Mapa de Altura | `default`, `0..3` | `Now` |
| `map_msaa` | *(mesma)* | MSAA do Mapa | `default`, `off`, `on` | `Now` |
| `vrs_enabled` | *(mesma)* | Variable Rate Shading (VRS) | `default`, `off`, `on` | `Now` |
| `timecycle_quality` | *(mesma)* | Qualidade de Ciclo Temporal (Clima) | `default`, `low..ultra` | `Now` |
| `manual_mip_bias` | `texture_level_bias` | Viés Manual de Mipmap | `default`, `-2`, `-1`, `-0.5`, `0`, `0.5`, `1` | `Now` |


---

## 9. Adendo Técnico v2.0.0 — Logs `INFO` de Pipelines, Streamed Memory, Áudio e XInput

1. **Pipelines PSO (`crates/larp-gpu/src/pipeline/make.rs` + `blobs.rs`):**
   - Em builds release (`CAP = LevelFilter::INFO`), mensagens por pipeline (`from its blob`, `no blob`) vão apenas para o ring-buffer em memória (`TRAIL` em caso de crash) ou `tracing::debug!`.
   - As linhas reais gravadas em `play.log.err` são:
     - `pipelines: those of the title's creations in earlier runs are queued listed=88697 queued=88697 quad_mask_variants=447 without_a_stored_shader=0 ms=2198`
     - `pipelines: every queued one is made, the title gets its input made=89144 resident_graphics=3541 loaded_with_blob=6223 skipped_with_blob=82921 created_without_blob=0`
2. **Orçamento de Streaming (`crates/larp-gpu/src/pager.rs`):**
   - Em GPUs `< 10 GiB` (como placas de `8 GB` de VRAM), o LARP reduz automaticamente `--stream-budget` (ex.: `3977 MB → 2376 MB`) e contabiliza `streamed memory: N refusals ...`. Trata-se de **controle normal de orçamento** para evitar spill para RAM via PCIe e TDR `0x887A0005`, e não erro fatal.
3. **Áudio Espacial (`apps/larp/src/hooks.rs` / `crates/larp-game/src/hooks.rs`):**
   - O aviso `audio: the title found no audio output it could use` indica falha do hook `ISpatialAudioClient` no momento da sessão. O Nexus v2.0.0 consulta os dispositivos `Win32_SoundDevice` ao vivo separadamente do registro histórico no log.
4. **Controles XInput vs `SDL3.dll` (`gameinput.rs:1076-1084` + `apps/larp/src/run.rs:626-705`):**
   - `XInputGetState` cobre nativamente controles Xbox e **8BitDo Ultimate 2.4G (X-Input)** sem `SDL3.dll`.
   - Hotplug funciona durante o jogo (slots verificados a cada 1 s), porém `LARP_PROMPTS=auto` fixa os ícones uma única vez na inicialização. Definir `LARP_PROMPTS=xbox` mantém botões Xbox mesmo ligando o controle depois.
