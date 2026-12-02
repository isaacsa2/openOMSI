# Experimental mX profile qualification

This branch preserves the original graphics paths and pins all mX packages
to an exact, unmerged mX qualification commit. In this experimental fork only, fresh settings select mX Standard. The original wgpu renderer remains the rollback.

## Test the modes

Set `OMSI_MX=on` and `OMSI_MX_PROFILE=standard|bindless|auto` before starting.
Alternatively, add `mx_graphics=1` and `mx_profile=standard|bindless|auto` to
`settings.cfg`. Restart to change a profile. An empty profile with the old mX toggle enabled resolves to Standard. Explicit old wgpu settings are preserved. `OMSI_MX=off` overrides every profile.

- Standard: existing wgpu-shaped renderer, running on mX through the
  custom Standard device where supported, then the original wgpu fallback. Native
  D3D11 is a special case: select `OMSI_BACKEND=dx11` to use the native
  mX renderer's lowered binding path (wgpu has no D3D11 backend identifier).
- Bindless: opt into native mX if the selected adapter supports native
  bindless, otherwise choose the compatibility path. The legacy native
  renderer can still use lowered bindings on its bound tier.
- Auto: capability-based selection, not a benchmark-driven performance
  recommendation. Mobile entry points use the existing native downlevel
  handling without probing before a window/activity exists.
- Baseline: `OMSI_MX=off` uses the original wgpu paths.

The setting is independent of the graphics API and game upscalers. The existing experimental toggle is replaced by a Graphics engine selector in both the launcher and the in-game Graphics menu. The same setting is also available through settings.cfg and environment variables. Existing enabled toggles and legacy profile values migrate to Standard, never Bindless. Auto and Bindless are explicit opt-ins.

## Windows PowerShell examples

```powershell
$env:OMSI_MX = "on"
$env:OMSI_MX_PROFILE = "standard"
$env:OMSI_BACKEND = "dx12"
cargo run --release -p omsi-app --bin openomsi

$env:OMSI_MX_PROFILE = "bindless"
$env:OMSI_BACKEND = "vulkan"
cargo run --release -p omsi-app --bin openomsi

$env:OMSI_MX_PROFILE = "auto"
$env:OMSI_BACKEND = "dx11"
cargo run --release -p omsi-app --bin openomsi
```

Use Linux Vulkan/GL, macOS Metal, and Android/iOS builds where applicable.
Native DX11 is Windows-only. The game still has fallback behavior: inspect
the actual adapter and renderer in the log rather than treating successful
startup as proof that the requested profile was used.

## Comparison checklist

Run the same map, bus, camera, weather, traffic, resolution and graphics
settings with baseline wgpu, Standard, Bindless and Auto. Record actual GPU,
driver, backend, renderer, average FPS, P95/P99 frame time, RAM/VRAM peak,
startup time and graphical failures. Repeat on the same physical adapter,
including a long drive and map/tile streaming. Do not compare different
hardware or settings as a performance claim.

This is an experimental integration. The wgpu-compatible mX wrapper is
not a complete replacement for every wgpu API; in particular, raw HAL
interop, feature/limit parity and advanced effects need separate game
validation. Physical GPU, platform and full game smoke tests are required
before shipping the new default in a production release.

## Strict game A/B run

Build this branch, then run:

```powershell
python tools/mx_port/bench_wgpu_vs_mx.py target/release/openomsi.exe 'C:/OMSI 2' --backend dx12 --runs 3 --out mx-profiles.csv
```

The four requested profiles run with the same executable and isolated settings. The benchmark rejects a missing actual-device profile log, unexpected fallback, unequal adapters/backends or incomplete runs. Use `--expect-bindless-fallback` to qualify a GPU without native bindless; the CSV still records the actual effective profile. DX11 is a native mX-only API; compare it separately rather than treating ANGLE/wgpu as native DX11. The test requires an existing lawful OMSI content installation; hosted CI does not establish game FPS on physical hardware.
