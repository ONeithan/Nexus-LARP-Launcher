# Compilar a v1.0.13 no Windows x64

O diretório `hydra/` contém a árvore de fonte do Nexus Hydra v1.3.1-hydra.3, derivada de LarpCity test1 com alterações do VODKA e do Nexus. A licença do motor está em `hydra/LICENSE`. O launcher fica em `launcher/`. Extraia o **Source code** da tag v1.0.13 em uma pasta com permissão de escrita. Não é necessário ter o jogo nem uma instalação do launcher.

## Motor

Use Python 3.11+, Rust x64 MSVC, ferramentas de compilação C/C++ da Visual Studio, Windows SDK e DirectX Shader Compiler (DXC). Abra o Developer PowerShell x64. O código foi compilado com Rust 1.100.1. Use um DXC com suporte a Shader Model 6.6 e aponte `DXC` para o executável se ele estiver fora do PATH. A partir da raiz extraída:

```powershell
$env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-msvc'
python launcher/scripts/build-hydra.py
if ($LASTEXITCODE) { throw 'Falha ao compilar ou empacotar o Hydra' }
```

O Cargo usa o lockfile do Hydra e produz `hydra/target/release/larp.exe`. O DXC e o build do motor geram 243 arquivos de shaders e metadados. O script cria `launcher/standalone-exe/hydra.zip` com o motor recém-compilado e o hash correspondente no manifesto.

O primeiro empacotamento baixa o EXE público da própria v1.0.13 para uma pasta temporária e verifica seu SHA-256. Dele vêm as DLLs distribuídas pelos fornecedores, as licenças e o modelo de controles. As três variantes de compatibilidade DXIL em `heap-2097152` (7c649c422f6208e4, b96880482a17f632 e c4183d3cbee28e8e) são compiladas de `hydra/shaders/compat-heap-2097152/` e foram comparadas byte a byte às variantes publicadas. Para reutilizar um download da mesma release, passe `--reference caminho/para/Nexus-LARP-Launcher.exe`. O empacotador lê esse arquivo como dados. O código do motor e os shaders gerados vêm da compilação local.

## Launcher e standalone

Use Node.js com npm, Rust x64 GNU, MinGW-w64 com `windres` e as ferramentas de link no PATH. Mantenha disponível o runtime WebView2 do Windows para usar o aplicativo. Execute na raiz:

```powershell
$env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-gnu'
Push-Location launcher
try {
  npm ci
  if ($LASTEXITCODE) { throw 'Falha no npm ci' }
} finally { Pop-Location }
$hash = (Get-FileHash launcher/standalone-exe/hydra.zip -Algorithm SHA256).Hash
./launcher/scripts/build-standalone.ps1 -HydraSha256 $hash -OutDir ./out
```

O resultado é `out/Nexus-LARP-Launcher.exe`. Cargo e npm precisam de acesso aos registros públicos de dependências ou caches preenchidos. Uma recompilação pode ter hash diferente do EXE publicado devido a versões de ferramentas, caminhos e metadados de build.
