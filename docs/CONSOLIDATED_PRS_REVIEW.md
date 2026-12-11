# Consolidated fork PRs (excluding #405)

Sources: #436, #442, #443, #447, #448, #449, #450, #455, #456.
#447–#449 are included transitively by #450.

## Automatically resolved overlapping hunks

| PR | Path | Resolution | Note |
| --- | --- | --- | --- |
| #436 | Cargo.lock | ours | hunk 1 |
| #436 | Cargo.lock | ours | hunk 2 |
| #436 | Cargo.lock | ours | hunk 3 |
| #436 | Cargo.lock | ours | hunk 4 |
| #436 | Cargo.lock | ours | hunk 5 |
| #436 | Cargo.lock | ours | hunk 6 |
| #436 | Cargo.lock | ours | hunk 7 |
| #436 | Cargo.lock | ours | hunk 8 |
| #436 | Cargo.lock | ours | hunk 9 |
| #436 | Cargo.toml | ours | hunk 1 |
| #436 | crates/omsi-app/src/settings.rs | theirs | hunk 1 |
| #436 | crates/omsi-app/src/view_sync/vehicle.rs | theirs | hunk 1 |
| #436 | crates/omsi-app/src/view_sync/vehicle.rs | theirs | hunk 2 |
| #436 | crates/omsi-app/src/view_sync/vehicle.rs | theirs | hunk 3 |
| #436 | crates/omsi-app/src/view_sync/vehicle.rs | theirs | hunk 4 |
| #436 | crates/omsi-cfg/src/flags.rs | theirs | hunk 1 |
| #436 | crates/omsi-render/src/mirror_occlusion.rs | theirs | hunk 1 |
| #436 | crates/omsi-render/src/mirror_occlusion.rs | theirs | hunk 2 |
| #436 | crates/omsi-render/src/mirror_occlusion.rs | theirs | hunk 3 |
| #436 | crates/omsi-render/src/mirror_occlusion/visibility.rs | theirs | hunk 1 |
| #436 | crates/omsi-render/src/mirror_occlusion/visibility.rs | theirs | hunk 2 |
| #436 | crates/omsi-render/src/mirror_occlusion/visibility.rs | theirs | hunk 3 |
| #436 | crates/omsi-render/src/mirror_occlusion/visibility.rs | theirs | hunk 4 |
| #436 | crates/omsi-render/src/mirror_occlusion/visibility.rs | theirs | hunk 5 |
| #436 | crates/omsi-render/src/mirror_occlusion/visibility.rs | theirs | hunk 6 |
| #436 | crates/omsi-render/src/mirror_occlusion/visibility.rs | theirs | hunk 7 |
| #436 | crates/omsi-render/src/mirror_occlusion/visibility.rs | theirs | hunk 8 |
| #436 | crates/omsi-render/src/mirror_occlusion/visibility.rs | theirs | hunk 9 |
| #436 | crates/omsi-render/src/mirror_occlusion/visibility.rs | theirs | hunk 10 |
| #436 | crates/omsi-render/src/mirror_occlusion/visibility.rs | theirs | hunk 11 |
| #436 | crates/omsi-render/src/mirror_occlusion/visibility.rs | theirs | hunk 12 |
| #436 | crates/omsi-render/src/mirror_occlusion/visibility.rs | theirs | hunk 13 |
| #436 | crates/omsi-render/src/pipelines/scene.rs | theirs | hunk 1 |
| #436 | crates/omsi-render/src/pipelines/scene.rs | theirs | hunk 2 |
| #436 | crates/omsi-render/src/pipelines/scene_constants_tests.rs | theirs | hunk 1 |
| #436 | crates/omsi-render/src/pipelines/scene_constants_tests.rs | theirs | hunk 2 |
| #436 | crates/omsi-render/src/render.rs | theirs | hunk 1 |
| #436 | crates/omsi-render/src/shaders.rs | theirs | hunk 1 |
| #436 | crates/omsi-render/src/shaders.rs | theirs | hunk 2 |
| #436 | crates/omsi-render/src/shaders.rs | theirs | hunk 3 |
| #436 | crates/omsi-render/src/shaders/enhanced/01_brdf_shadow.wgsl | theirs | hunk 1 |
| #436 | crates/omsi-render/src/shaders/scene/09_vanilla.wgsl | theirs | hunk 1 |
| #436 | crates/omsi-render/tests/mirror_visibility.rs | theirs | hunk 1 |
| #436 | docs/DEBUG_FLAGS.md | theirs | hunk 1 |
| #436 | docs/DEBUG_FLAGS.md | theirs | hunk 2 |
| #436 | docs/DEBUG_FLAGS.md | theirs | hunk 3 |
| #436 | docs/MIRROR_OCCLUSION_CULLING.md | theirs | hunk 1 |
| #443 | crates/omsi-app/locales/app.be.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.ca.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.cs.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.de.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.es.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.fr.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.hi.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.hu.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.id.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.it.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.ja.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.ka.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.kk.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.ko.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.ms.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.nl.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.pl.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.pt-pt.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.pt.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.ru.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.sr.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.sv.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.th.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.tl.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.tr.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.uk.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.vi.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.zh-tw.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/locales/app.zh.yml | locale-key-union | hunk 1 |
| #443 | crates/omsi-app/src/settings.rs | theirs | hunk 1 |
| #443 | crates/omsi-app/src/settings/resolution.rs | ours | hunk 1 |
| #443 | crates/omsi-app/src/settings/resolution.rs | ours | hunk 2 |
| #443 | crates/omsi-app/src/settings/tests.rs | theirs | hunk 1 |
| #455 | crates/omsi-app/locales/app.be.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.ca.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.cs.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.de.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.es.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.fr.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.hi.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.hu.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.id.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.it.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.ja.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.ka.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.kk.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.ko.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.ms.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.nl.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.pl.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.pt-pt.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.pt.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.ru.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.sr.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.sv.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.th.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.tl.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.tr.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.uk.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.vi.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.zh-tw.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/locales/app.zh.yml | locale-key-union | hunk 1 |
| #455 | crates/omsi-app/src/settings.rs | ours | hunk 1 |
| #455 | crates/omsi-app/src/settings/resolution.rs | ours | hunk 1 |
| #456 | crates/omsi-app/locales/app.be.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.ca.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.cs.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.de.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.es.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.fr.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.hi.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.hu.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.id.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.it.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.ja.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.ka.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.kk.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.ko.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.ms.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.nl.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.pl.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.pt-pt.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.pt.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.ru.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.sr.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.sv.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.th.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.tl.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.tr.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.uk.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.vi.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.zh-tw.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/locales/app.zh.yml | locale-key-union | hunk 1 |
| #456 | crates/omsi-app/src/game_lists/options/environment.rs | ours | hunk 1 |
| #456 | crates/omsi-app/src/game_lists/options/environment.rs | ours | hunk 2 |
| #456 | crates/omsi-app/src/settings.rs | theirs | hunk 1 |
| #456 | crates/omsi-app/src/settings.rs | theirs | hunk 2 |

## Validation

No compilation or test execution was performed by this Git-only workflow.
Compilation, static checks, runtime checks and benchmarks await the user's approval.
Textual conflict selections require review when compilation is authorized.
PR #405 was not fetched or merged.

All expected named feature markers were present.

## Manual integration corrections

- Reconciled all 288 public Settings fields with the desktop initializer; restored seven defaults missing after merging mobile settings with renderer, weather and audio settings.
- Preserved the METAR solar toggle beside the mobile camera drag, arrow and return toggles in the same options module.
- Preserved the renderer PR's performance comparison and optional DX12 diagnostic workflow changes.
- Corrected the destination matrix cell-size order to width × height in the missing-font replacement code.
- Removed the temporary Git-only consolidation workflow and script; no pull request was opened.
- Verified that the integrated branch remains based on the current main and that the translated mobile, METAR and font settings are present in Brazilian Portuguese.

Compilation, Rust tests, formatting checks, benchmarks and runtime validation have deliberately not been started, pending explicit user authorization.
