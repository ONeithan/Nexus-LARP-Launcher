$llvm=$env:LLVM_BIN
$x=$env:XWIN_ROOT
$rust=Join-Path $env:USERPROFILE ".rustup/toolchains/stable-x86_64-pc-windows-msvc/bin"
$env:Path="$rust;$llvm;"+$env:Path
$env:CC="$llvm\clang-cl.exe";$env:CXX="$llvm\clang-cl.exe";$env:AR="$llvm\llvm-lib.exe"
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER="$llvm\lld-link.exe"
$env:LIB="$x\crt\lib\x86_64;$x\sdk\lib\um\x86_64;$x\sdk\lib\ucrt\x86_64"
$env:INCLUDE="$x\crt\include;$x\sdk\include\ucrt;$x\sdk\include\shared;$x\sdk\include\um;$x\sdk\include\winrt"
# DXC is supplied by the caller.
$env:CARGO_TARGET_DIR=Join-Path $env:TEMP 'nexus-hybrid-target'
