# Nexus experimental engine for v1.0.12

Each patch in this directory applies to LarpCity's Windows NVIDIA test build at commit `d0b5a76e3d3906ccedda8076b4a0872172df71a4`. The patches and corresponding engine source use **GPL-3.0-or-later**. The upstream license and notices apply to the engine. The launcher release contains the launcher only. [Upstream source](https://github.com/larpcity/larp/tree/d0b5a76e3d3906ccedda8076b4a0872172df71a4) · [License](https://github.com/larpcity/larp/blob/d0b5a76e3d3906ccedda8076b4a0872172df71a4/LICENSE)

## Change

### Optional decoded-asset RAM cache

The second patch, `test1-dstorage-ram.patch`, applies to the same upstream commit as the VRAM patch. It adds a process-local cache in front of the DirectStorage decoded-result store. It admits a record only after the existing disk reader checks its key, path and CRC. A lookup must match the current disk-index location, CRC, complete key and path. Each store has its own cache. Entries expire by least recent use, up to 64 entries and 64 MiB of payload and path data by default. Temporary request copies, allocator overhead and metadata are outside this limit.

Select the separate RAM engine variant to enable this behavior. In this variant, setting `NEXUS_DSTORAGE_RAM_MB=0` before starting the process disables the RAM layer. Integer budgets from 1 to 256 are supported. Other configured values disable the cache. Process exit discards the entries. The layer applies to eligible BCPack reads already in the decoded store. Cross-session reuse still depends on the upstream disk cache. Each admitted record is copied once into cache storage. Hits share immutable bytes across concurrent readers. Performance depends on the repetition rate and on memory pressure.

To reproduce, apply both patches to the pinned checkout. Run `cargo test --locked --release -p larp-hle --lib modules::dstorage::store::tests`, then the engine build below. Use the VRAM-only engine for the comparison run.

### VRAM copy reservations

`cardmem::may_place` used a load and a separate increment to account for copies allowed in local GPU memory. Two simultaneous requests could both observe room for the last allocation. Refreshing the WDDM sample could also reset the counter between the comparison and the increment. The patch reserves under the existing sample mutex, releases it before making the D3D12 allocation, and checks the remaining allowance before adding. The GPU placement cap stays at 80% of the sampled budget. Required render targets, texture quality, frame generation and fence ownership keep their upstream semantics. Delayed WDDM accounting and allocations outside this copy pool can still cause pressure.

## Reproduce on Windows x64

Run from the Nexus source directory using an x64 Visual Studio developer shell with the Rust MSVC toolchain, Windows SDK and DirectX Shader Compiler available. Set `DXC` to the full path of the x64 SDK's `dxc.exe` when it is outside the search path. The local build used Rust 1.100.1, clang-cl and lld-link 23.1.7, xwin with Windows SDK 10.0.26100 and DXC 1.10.2611.

```powershell
$patch = (Resolve-Path 'engine-patches/test1-vram-copy-budget.patch').Path
git clone --branch v1.3.1-rc.3-test1 --depth 1 https://github.com/larpcity/larp.git larp-v12-experiment
Set-Location larp-v12-experiment
if ((git rev-parse HEAD) -ne 'd0b5a76e3d3906ccedda8076b4a0872172df71a4') { throw 'Unexpected upstream revision' }
git apply --check $patch
if ($LASTEXITCODE) { throw 'Patch does not match checkout' }
git apply $patch
if ($LASTEXITCODE) { throw 'Patch failed' }
cargo +stable-x86_64-pc-windows-msvc build --locked --release -p larp
if ($LASTEXITCODE) { throw 'Engine build failed' }
cargo +stable-x86_64-pc-windows-msvc test --release -p larp-gpu --lib copy_budget_tests
cargo +stable-x86_64-pc-windows-msvc test --release -p larp-gpu --lib the_alias_pool_switch_is_on_unless_turned_off
cargo +stable-x86_64-pc-windows-msvc test --release -p larp-gpu --lib legacy_windows_blobs_are_ignored_and_incomplete_identity_reuses_only_memory
cargo +stable-x86_64-pc-windows-msvc test --release -p larp-shader --lib user_zero
```

Copy the verified test1-on-rc.2 runtime's `bin` directory into a new `engines/nexus-larp-exp/v1.3.1-test1-nexus-vram.1/` directory. In that **copy**, replace `bin/larp.exe` with the built executable and `bin/shader-replace/` with artifacts from the source checkout's `target/shader-replace/`. With Cargo's default output location the executable is `target/release/larp.exe`. Keep vendor DLLs from the matching official package. The launcher discovers the version from its directory name.

Four targeted tests passed on the local checkout. The experimental executable measured 18,518,016 bytes, SHA-256 `f8a734f2379cb0345fabbaef9936825d1a30b28cdf387a1fca07203300063b02`. Rebuilding on another toolchain or in another directory can change the executable hash. The generated shader directory contained 155 files. Gameplay, visual equivalence and FPS improvements on this build await controlled in-game measurements.
