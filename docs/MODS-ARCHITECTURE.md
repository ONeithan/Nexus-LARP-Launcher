# Mods & Boost Reais — Nexus LARP Launcher v1.0.0 (`docs/MODS-ARCHITECTURE.md`)

Todos os módulos em `launcher/src-tauri/src/mods.rs` atuam exclusivamente sobre flags e chaves oficiais verificadas no código-fonte local do LARP (`larp-main`) e na distribuição compilada `v1.2.3`.

---

## 1. Mod Turbo Cache de Shaders & Pipelines (Disco Local + RAM)

- **Problema observado:** mesmo após o pré-carregamento inicial (`Carregando cache de pipelines`), durante o gameplay ao entrar em áreas novas o LARP libera pipelines gráficos após o uso padrão (`keep_graphics_pipelines = false`), exigindo reconstrução de blobs ou esperas em novas combinações de variantes.
- **Mecanismo real (`make.rs`, `blobs.rs`, `mips.rs`):**
  - Grava `keep_graphics_pipelines = on` em `settings.ini` (`[layer]`).
  - Injeta automaticamente na inicialização via `effective_settings.rs`:
    - `LARP_KEEP_GRAPHICS_PIPELINES=1` — retém pipelines gráficos na RAM.
    - `LARP_KEEP_WORLD_LOAD=1` — mantém na RAM pipelines criados durante o carregamento do mundo.
    - `LARP_KEEP_DRAWN_PIPELINES=1` — mantém residentes pipelines já utilizados.
    - `LARP_PIPELINE_HOLD_PRIORITY=normal` — eleva a prioridade dos workers durante a barra de inicialização (sem `LARP_QUAD_PREWARM=1`, evitando criações especulativas extras).
    - `LARP_PIPELINE_BLOBS=1` — garante persistência local em disco dos blobs PSO compilados durante o gameplay.
    - `LARP_PRELOAD_THREADS=medium|high|max` — ajusta a quantidade de threads de pré-carregamento conforme a CPU do sistema.
    - `LARP_KEPT_MIPS_MB=2048|4096|8192` — reserva parte da RAM disponível para reter mipmaps já carregados.
- **Pacote Portátil `.zip` Local:** Permite exportar e importar `cache\shaders` e `cache\pipelines` em disco via IPC assíncrono protegido contra Zip-Slip (`export_shader_cache_pack_cmd` / `import_shader_cache_pack_cmd`).

---

## 2. Mod FPS Boost 30+ / Anti-Gargalo CPU & Streaming (720p)

- **Base diagnóstica:** logs `play.log.err` em gargalos de CPU/streaming mostraram uso moderado de GPU com alto volume de *draws/frame* e recusas de streaming.
- **Ajustes atômicos reversíveis aplicados (com snapshot salvo antes em `fps-boost-snapshot.json`):**
  - `menu_style.ini`: `console = series-s`, `display_mode = borderless`, `stream_budget = 3072`.
  - `options.ini`: `frame_rate = 30` (se trava 30 ativa) ou `60`, `stream_budget = 3072`.
  - `settings.ini [picture]`: `resolution = 1280x720`, `texture_detail = 1 level down`, `upscaler = dlss`, `upscaler_mode = performance`, `reflex = boost`, `frame_generation = 2x` (opcional quando não travado em 30).
  - `settings.ini [untested]` (via `set_setting_compat` com mapeamento legado `v1.2.3`): redução de sombras RT (`low`/`off`), grama (`low`), tesselação de árvores/água (`off`/`low`), SSR na água (`off`), `volumetrics_lighting_quality = low`, `pom_quality = low`, `vrs_enabled = on`, `lod_scale = 0.75`.
- **Reversão garantida:** Ao desativar o toggle, o launcher restaura exatamente os valores originais gravados em `fps-boost-snapshot.json`.

---

## 3. Mod Qualidade + Alto FPS (Todas as Resoluções)

- **Objetivo:** Oferecer ganho real de fluidez e FPS **sem forçar redução de resolução** (`resolution` escolhida pelo usuário é 100% preservada: `720p`, `1080p`, `1440p`, `4K` ou ultrawide) e **sem alterar o Mod FPS Boost 30+**.
- **Perfis internos (`quality-fps-boost-snapshot.json`):**
  - **Qualidade + Fluidez (`quality`):** `texture_detail = full`, `upscaler_mode = quality`, `upscaler_sharpening = 0.25`, `reflex = boost`, corte apenas de custos pesados pouco perceptíveis (`rt_lod_light_shadows = off`, `rt_dynamic_shadows = off`, `shadow_particle_shadows = off`, `shadow_long_shadows = off`, `tree_tessellation_enabled = off`, `water_reflection_ssr = off`, `vrs_enabled = on`).
  - **Alto FPS Real (`high_fps`):** `texture_detail = full`, `upscaler_mode = balanced`, além de alívio adicional de CPU/sombras/partículas/volumétricos para elevar o FPS base em qualquer resolução.
  - **Frame Generation & MFG Unlocker:** Suporta `off | 2x | 3x | 4x` e opção integrada `LARP_MFG_UNLOCKER=1` (`mfg_unlocker = 1`).
