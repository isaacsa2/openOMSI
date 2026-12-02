# Single-engine migration: mX

The goal is one game architecture, not permanent parallel wgpu/mX editions.
mX is the target graphics library. Standard is a real conventional-binding
path in mX, not an alias for the old wgpu renderer. Bindless is an optional
optimization of the same engine. The current wgpu path remains a temporary
rollback and reference until the migration gates are met.

## Contracts

- Preserve the user's requested profile independently of the effective
  profile. Standard must never opt into native heap-dependent shaders.
  Bindless may fall back to Standard; Auto initially uses capability
  negotiation, and later may use reproducible per-adapter performance
  measurements. Always allow manual Standard selection even on a capable GPU.
- Resolve the effective profile from the adapter/device actually opened,
  after surface compatibility and backend selection. Re-resolve on device
  recreation; log requested/effective profile, backend, adapter and fallback
  reason. Do not silently change the saved preference.
- Standard must be usable without native bindless features or native heap
  allocation on the selected backend. Conventional bindings on a
  heap-dependent device do not satisfy this goal by themselves.
- Simulation, passenger/traffic AI, map/content loading, network protocols,
  server lifecycle, settings, input and application UI must not be forked
  by renderer. A dedicated headless server uses no GPU, no swapchain and no
  graphics-driver initialization. The explicit mX Noop path is available for
  consumers that need graphics-shaped objects but must not render.
- Game-specific render graph, scene and material semantics belong in
  openOMSI; mX owns resource lifetimes, shader translation, synchronization,
  binding capability negotiation and native API access. Vendor upscaling and
  frame generation remain game features; do not make them a requirement of
  base graphics API conformance.

## Migration sequence

1. Qualify mX in openOMSI-org/mX#25: implement independent conventional
   descriptor sets on Vulkan and tier-1 descriptor tables on D3D12;
   preserve native DX11, GL/GLES, Metal bound tier and native acceleration.
   Do not remove feature requirements until all resource, shader and
   submission paths work without the native heap.
2. Share configuration and application state in the existing omsi-cfg and
   common crates. The first shared GraphicsEngine preference is introduced
   by this PR; it preserves old settings without pulling GPU dependencies
   into config or server code.
3. Migrate the existing renderer through the wgpu-shaped compatibility
   interface while auditing raw HAL access and wgpu-specific features.
   A facade using wgpu's public types is a useful bridge; a remaining
   wgpu-core/hal runtime dependency is not the final architecture.
4. Unify the duplicated app, render, scene, mapdraw, mt, navigator, photo,
   UI, settings-ui, multiplayer-ui, plugin-ui and XR crates incrementally.
   Port missing fixes/features in both directions before deleting a crate.
   Keep shared material/render-graph code with profile-specific bindings
   and draw submission, rather than duplicating the complete game.
5. Validate client and server separately, then make mX the default with
   a rollback path. Remove the old wgpu engine and native dependencies
   only after the release gates are satisfied.

## Release gates

- CI: independent DX11/DX12/Vulkan/GL/GLES/Metal qualification, Standard
  and Bindless equivalence, explicit unsupported-profile fallback, resource
  lifetime and memory stress, shader compilation and validation. A hosted
  Metal build alone is not runtime qualification.
- Standard compatibility: physical GPUs without bindless, modern GPUs
  with Standard forced, old and low-memory adapters, relevant driver
  versions, Android/iOS and Windows/Linux/macOS.
- A/B comparison: same adapter, driver, map, graphics settings and workload.
  Match rendered output and compare frame-time percentiles, CPU/GPU
  overhead, peak/retained RAM and VRAM, streaming, and long-session
  stability. Bindless is optional even if it wins on most hardware.
- Headless: build/start without a display or GPU driver, verify network,
  simulation, passenger/traffic behavior and resource footprint without
  duplicating server implementations.
- Preserve existing wgpu fixes in texture streaming, budgets, recovery and
  error handling. No baseline-supported configuration may disappear
  silently. Do not mark a new profile production-ready on software CI alone.
- PR-introduced failures must be fixed; verified pre-existing main failures
  are tracked separately and not suppressed. No automatic merge.

The current experimental profile routing and compatibility layer are
stepping stones, not proof of the independent Standard backend or of
completed crate consolidation.
