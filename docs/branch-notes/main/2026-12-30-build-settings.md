## 2026-12-30 (build-settings: faster engine tests, no bench in the suite build)

### Agreed with the user

- `bevy_ecs` at `opt-level = 2` in dev builds; the `legality` bench leaves the suite build and stays available with `just bench`; `panic = "abort"`, if it works.

### Changed

- `Cargo.toml`: `[profile.dev.package.bevy_ecs] opt-level = 2`. Fast suite 70 s to 59 s.
- `justfile`: `test`, `slow` and `previews` build `--tests` instead of `--all-targets`. The list of tests is the same without the 72 entries of the bench. `just clippy` still compiles the bench.
- `panic = "abort"` was tried and left out: the unit tests of `frogmyr-macros` don't compile with it.

### Touched outside the home area

- `Cargo.toml`, `justfile`, `docs/benchmark.md`.

### Heads-up for other branches

- Every build folder rebuilds `bevy_ecs` and what depends on it once, a little over a minute.
