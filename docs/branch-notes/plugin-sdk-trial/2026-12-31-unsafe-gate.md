## 2026-12-31 (unsafe-gate: `unsafe` and C functions need the user's yes)

### Agreed with the user

- We don't write `unsafe` or C functions ourselves without the user's explicit yes. Libraries that use them inside are fine.
- No `unsafe_code` lint in `Cargo.toml` for now.

### Changed

- `AGENTS.md` "Code style": one line that points to the gate in the global `lele-rs` skill.

### Touched outside the home area

None.

### Heads-up for other branches

- The three WASM guests still hold the same two hand-written C functions (`plugins/magic/rules-wasm/src/lib.rs`, `plugins/examples/custom-cards/src/wire.rs`, `crates/rule-engine/tests/fixtures/wasm_mill_guest/src/lib.rs`). They are not approved precedent: don't copy them. Their replacement is being planned.
