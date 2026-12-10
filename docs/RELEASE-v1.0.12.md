## Nexus LARP Launcher v1.0.12

**Nexus Hydra integrado (Windows x64, NVIDIA).** O executável inclui o motor híbrido baseado no LARP test1 da LarpCity e no VODKA v0.4.14. Em **Projetos & Engines**, escolha **Nexus Hydra**, selecione **v1.3.1-hydra.2** e clique em **Usar versão**. A atualização disponibiliza a versão ao lado das existentes. Quem já usava o Hydra anterior também precisa selecionar a nova versão para testá-la.

O motor pode preparar durante o carregamento até 96 variantes adicionais de pipeline identificadas a partir de esperas observadas em duas corridas. A preparação utiliza o catálogo local e respeita a proteção de memória. O teste de gameplay da gravação é anterior a este ajuste. O FPS mínimo desta versão ainda depende de um novo teste de percurso.

Para jogar, o único download desta release é o standalone ou seu ZIP portátil. Os arquivos do jogo continuam sob responsabilidade do usuário. Para **recompilar o launcher**, baixe o asset de desenvolvimento `Nexus-Hydra-runtime.zip` e passe seu caminho a `launcher/scripts/build-standalone.ps1 -HydraPackage`. O código-fonte correspondente do motor está em `Nexus-Hydra-source.zip`.

O OptiScaler agora pode ser instalado e configurado em **Gráficos → Geração de quadros**. O painel oferece entrada e saída de FG, ativação, upscaler DX12, HUD Fix e o menu Insert. Quem já tem um perfil pode editá-lo diretamente. A primeira instalação baixa OptiScaler e Streamline e confere seus hashes.

- **Atualizações.** A Central mostra a pré-release instalada mesmo com o filtro de pré-releases desligado. Confere o executável quando há um hash conhecido e sinaliza divergências. Para a test1 da NVIDIA, o instalador verifica a base rc.2 antes de aplicar o UPDATE.
- **Pressão de VRAM.** No perfil adaptativo com orçamento automático em placas de até 8 GB, três amostras consecutivas de FPS baixo, GPU ocupada e pouca VRAM livre acionam um ajuste na próxima inicialização. A configuração de qualidade visual é preservada.
- **Histórico.** A página Diagnóstico arquiva os logs da missão, permite comparar duas sessões e exporta o registro escolhido. A análise distingue o FPS base amostrado da ativação do XeFG. O FPS exibido após geração de quadros requer medição própria.
- **Canal experimental.** O código-fonte inclui um patch para a reserva concorrente de VRAM pelo motor. Sua compilação e ativação são independentes da instalação oficial. O patch passou pelos testes de regressão específicos. A validação de FPS e estabilidade em gameplay continua em aberto.

**Download para Windows x64:** baixe `Nexus-LARP-Launcher.exe`. O arquivo `SHA256SUMS.txt` contém o hash do executável. Para atualizar uma instalação portátil, feche o launcher e substitua o executável na mesma pasta.

A variante experimental opcional `v1.3.1-test1-nexus-ram.1` acrescenta uma cache de 64 MiB em RAM para releituras de registros DirectStorage já decodificados e verificados. Os dois patches e as instruções de compilação estão no diretório `engine-patches` do repositório. Os dez testes do componente passaram. O ganho de FPS em missão ainda requer uma comparação com o mesmo save e percurso.
