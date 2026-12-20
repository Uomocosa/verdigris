## 2026-12-20 (abilities-F: the settle loop converges on the layer output)

### Agreed with the user
- Job F of the abilities plan: the settle loop repeats on a layer-changed signal (613.5), not only on announced events, so a static ability granted by another static ability is current in the same settle.
- Suite time matters: an extra pass only when the layer output really changed; measure `just test` before and after.

### Changed
- New `effects::LayerChanged` resource (`src/effects/layer_changed.rs`): stores each object's previous layer output (`cards::Characteristics`); `record` sets the settle signal only when the output differs (or is new), so unchanged outputs cost no extra pass. Registered in `register_messages_and_resources.rs`.
- `r613_1_r613_4c_layers` records every object's computed characteristics after writing its markers; behaviour unchanged (no card grants a static ability yet).
- `settle_events` clears the signal at each pass start and repeats while events announced changed or the signal is set, still bounded by `MAX_SETTLE_PASSES`; the pass trace now logs `layer_changed`.
- `r613` `# Notes`: the 613.5 chained-grant convergence, and 613.6's locked-set sentence (within one pass it is the locked set in `r611_3a`; later passes are 611.3a).
- Tests: `LayerChanged::test_usage`; two stub-system settle tests in `mtds/rules_plugin/settle_pipeline.rs` (one pass when unchanged, three while changing then unchanged). No game test: no card grants a static ability yet (Backup is a later job), and the plan allows the stub test instead.

### Touched outside the home area
- `mtds/rules_plugin/register_messages_and_resources.rs` (register the new resource) and `mtds/rules_plugin/settle_pipeline.rs` (the stub tests; `__bevy_systems__/` files may not hold tests) — both outside the plan's F file list, deliberately.
- `with_face_down.rs` not touched (job I runs beside this one).

### Heads-up for other branches
- Apps running the settle schedule must register `effects::LayerChanged` (the plugin does); `r613` takes it as `ResMut`, so an unregistered app panics there. `settle_events` itself treats a missing resource as "not changed".
- Entries for despawned objects stay in the resource's map (keyed by full `Entity`, generation included, so reuse cannot alias); pruning can come with a long-lived-app need.
- Suite time: `just test` Summary 131.156s (2560 passed) before, 114.406s (2563 passed) after — no regression measured.
