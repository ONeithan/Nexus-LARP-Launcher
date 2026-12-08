# Integração de Controles — Nexus LARP Launcher v2.0.0

## Como o LARP Trata Controles no Windows (Verificado no Código-Fonte)

De acordo com `larp-main/crates/larp-hle/src/modules/gameinput.rs` e `apps/larp/src/run.rs`:
1. **XInput Nativo (Xbox / 8BitDo Ultimate 2.4G em modo X-Input):**
   - O LARP consulta diretamente `XInputGetState` para os slots `0..3` mesmo sem `bin\SDL3.dll`.
   - Portanto, a mensagem `SDL3.dll not loaded` nos logs **não é um erro** para controles XInput como o **8BitDo Ultimate 2.4G Roxo**.
   - Se `SDL3.dll` for adicionada manualmente em `bin\`, o SDL3 assume os gamepads e desativa o suporte nativo `playstation.rs` (gatilhos adaptativos/lightbar do DualSense).
2. **Hotplug vs Ícones de Botão (`LARP_PROMPTS`):**
   - Conectar o controle com o jogo já aberto funciona via polling XInput em segundo plano (slots vazios verificados a cada 1s).
   - **Porém**, `LARP_PROMPTS=auto` decide o estilo dos ícones (Teclado vs Xbox vs PS) **uma única vez na inicialização** (`run.rs:626-705`). Se o jogo abrir com o controle desligado em `auto`, os prompts ficam em teclado por toda a sessão.
   - Solução integrada no Nexus: configuração visível de `LARP_PROMPTS` (`auto`/`xbox`/`ps`/`kb`) + **aviso pré-lançamento opcional** quando clicar em **JOGAR** sem controle conectado (oferecendo ligar/retestar ou forçar `xbox`).
3. **Remapeamento:**
   - `controls.ini` mapeia exclusivamente **teclado e mouse** para botões virtuais Xbox do jogo. O LARP não oferece remapeamento nativo botão-a-botão de gamepads físicos XInput.

## Recursos Implementados no Nexus v2.0.0 (`controller.rs` + `ControlsPage.tsx` + `RoomMode.tsx`)
- Leitura real via Win32 XInput (`Win32_UI_Input_XboxController`: `XInputGetState`, `XInputGetCapabilities`, `XInputGetBatteryInformation`, `XInputSetState`).
- Detecção honesta de modelo via `VID_2DC8` (8BitDo), `VID_045E` (Xbox) ou `VID_054C` (PlayStation), sem inventar fabricante quando o Windows expõe apenas driver genérico XInput.
- Palco visual oficial com imagem transparente `8bitdo-ultimate-24g-purple.png`, hotspots interativos, Modo de Teste ao vivo (botões, analógicos XY, gatilhos LT/RT) e teste de vibração dos motores esquerdo/direito.
- Navegação nativa por controle XInput no **Modo Sala** (D-Pad / Analógico / A / B / LB / RB).
