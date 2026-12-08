# Instruções de Compilação — Nexus LARP Launcher (`docs/BUILD.md`)

## 1. Pré-requisitos

- **Node.js** `v20+` (testado com `v24.18.0` / `npm 11.16.0`)
- **WebView2 Runtime** (presente no Windows 10/11; testado com `158.0.4370.61`)
- **Rust** (`rustup`, testado com `rustc 1.100.1`)
- **Toolchain C/Binutils Windows:**
  - **Opção A (sem privilégios de Admin — `x86_64-pc-windows-gnu`):**
    1. Instale o Rust para `x86_64-pc-windows-gnu`:
       ```powershell
       rustup-init.exe -y --default-host x86_64-pc-windows-gnu --default-toolchain stable
       ```
    2. Extraia o pacote portátil `w64devkit-x64` (GCC / `dlltool.exe` / `windres.exe` / `as.exe`) em `%LOCALAPPDATA%\w64devkit-root`.
    3. Mantenha `launcher/src-tauri/.cargo/config.toml` com:
       ```toml
       [build]
       rustflags = ["-C", "link-self-contained=yes"]
       target-dir = "C:/caminho/sem-espacos/nexus-larp-target"
       ```
       *(O `target-dir` sem espaços evita falhas do GNU `windres` ao passar `-I` para o pré-processador.)*
  - **Opção B (Visual Studio C++ Build Tools — `x86_64-pc-windows-msvc`):**
    Instale o **Visual Studio 2022 Build Tools** com o workload *Desenvolvimento para desktop com C++* + *Windows 10/11 SDK* e compile com o target padrão `x86_64-pc-windows-msvc`.

---

## 2. Desenvolvimento e Testes

```powershell
# Na sessão PowerShell usando a Opção A:
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:LOCALAPPDATA\w64devkit-root\w64devkit\bin;$env:PATH"

# Frontend
cd ".\launcher"
npm install
npx tsc --noEmit
npm run build

# Testes Rust
cd ".\src-tauri"
cargo test

# Executar em modo desenvolvimento
cd ".."
npm run tauri dev
```

---

## 3. Gerar Executável Único Standalone

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:LOCALAPPDATA\w64devkit-root\w64devkit\bin;$env:PATH"
cd ".\launcher"
powershell -ExecutionPolicy Bypass -File scripts\build-standalone.ps1 -OutDir "..\dist's\v1.0.0"
```

O script compila o núcleo em modo release (`npm run tauri build -- --no-bundle`), embute `nexus-larp-launcher.exe` e `WebView2Loader.dll` comprimidos no bootstrapper `launcher/standalone-exe` e gera um único executável **`Nexus-LARP-Launcher.exe`** sem necessidade de instalador nem DLL externa.
