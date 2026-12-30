## 2026-12-30 (mirrorworks-c1 round 2: lint config and land)

### Agreed with the user

- The user approved on 2026-12-30, in answer to "Can I add the new `lele.toml` and these `justfile` entries?": "Yes" — exactly a copy of `crates/frogmyr/lele.toml` with `depends_on = []` (no exemption, nothing relaxed) for the new crate, plus `mirrorworks` in the `lint` crate list and in `check-crate`. The root `lele.toml` and every other crate's stay untouched. Commit trailer `Lele-Config-Request` carries the user's words.

### Changed

- New `crates/mirrorworks/lele.toml` (frogmyr copy, `depends_on = []`) and the two approved `justfile` entries. Enabling the linter on the crate took code-only fixes: domain imports (`use crate::battlefield;`, not the item), one `test_usage` per `mtds/` body or the sanctioned `// no test_usage necessary` ending, test helpers as closures inside the tests, no comments in `src/` (the premultiplied-alpha contract now sits on `MAX_CACHED_PICTURES` in `constants.rs`, the one sanctioned doc place), impl blocks split per visibility group, `Rectangle` moved to `text_box/__basic__/structs.rs`, and the two shape builders renamed to satisfy no-stutter plus the delegate macro's one-folder-per-type rule: `battlefield::Tile` (`mtds/tile/`) and `full::Page` (`mtds/page/`) instead of `BattlefieldCard`/`FullCard`. Public API unchanged.
- Noise drawn once: each texture (frequencies, 3 octaves, seed) is rendered once to a 128×128 PNG tile, cached for the process (`mtds/card_face/noise_tile.rs`), served through the existing image-href resolver and repeated by an SVG `<pattern>`; both shapes only pick frequencies/seed/opacity. Measured again: full at 300 px 33.8→13.9 ms dev and 27.4→6.8 ms release (first draw, tile included); battlefield at 161 px 4.5→4.9 ms dev, 3.5→2.3 ms release.
- Removed the `MIRRORWORKS_SHOTS_DIR` env-var test and the timing test (report pictures now come from throwaway, uncommitted test code — how, in the job report). `picture_key` hashes symbol names and the folder only; it no longer reads symbol files.
- `just lint` and `just clippy` clean with the crate covered; `just tp mirrorworks` green. This commit lands C1 (round 1's commit plus this round) on `main`.

### Touched outside the home area

- `justfile` (the two approved entries only) and this note. No other crate's `lele.toml`; root `Cargo.toml`/`Cargo.lock` untouched this round. Types other crates read are unchanged; the renamed builders are crate-internal (`pub(crate)` modules).

### Heads-up for other branches

- C2 owns `crates/mirrorworks/src/battlefield/` and `mtds/tile/` (`battlefield::Tile`); C3 owns `src/full/` and `mtds/page/` (`full::Page`); C4 owns `src/text_box/` (with `Rectangle` in `src/text_box/__basic__/`) and `mtds/text_box/`. Shared ground (types, pipeline, noise tile cache in `mtds/card_face/noise_tile.rs` + `noise_texture.rs`) stays C1's.
- Every `mtds/` body file ends with `// no test_usage necessary` (behaviour covered by the owner type's `test_usage`); a body with behaviour of its own should gain a real `test_usage` instead.
- The premultiplied-alpha contract for returned pictures is documented on `MAX_CACHED_PICTURES` in `src/constants.rs`.
