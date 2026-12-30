## 2026-12-30 (mirrorworks-c3 round 2: credits line and frame texture)

### Agreed with the user

- Brief `mw/brief-c3-2.md` (orchestrator round 2 on the C3 shots): fix the credits second line, which started about 70 units right of the first line with the artist stuck to "EN", and the frame noise, which repeated every 128 units in the blue field. Everything else in the C3 shots was approved.

### Changed

- Credits (`crates/mirrorworks/mtds/page/credits_svg.rs`): the two lines are now separate `<text>` elements at x 48 (the old `<tspan dy="19">` continued at the end of the first line in resvg, which is the ~70-unit offset). The artist is a tspan with `dx` 8 after "EN" and `font-variant="small-caps"` — resvg does implement small-caps (measured against Chrome), so no manual capital sizing. New constants `CREDITS_LINE_HEIGHT` and `CREDITS_ARTIST_GAP` in `src/full/constants.rs`. New test `credits_lines_align_and_artist_follows_en` in `src/full/page.rs` renders the credits and measures both left edges (49 and 49), the gap after "EN" (11 empty columns, artist at 139) and the artist width.
- Noise tile size (`crates/mirrorworks/mtds/card_face/noise_texture.rs`, `noise_tile.rs`): a tile axis is now at least `NOISE_TILE_SIZE` (128), at least 8 wavelengths of its frequency, and never larger than the field it textures — so low frequencies (blue x 0.006 over the 684-wide field) get a field-sized tile (684×229) and high ones keep 128. The size travels in the `card-noise:` href after the frequencies; the old three-part href still parses as 128×128. The cache key is now the href string. `noise_texture` and `noise_tile` signatures are unchanged (C2 uses them).
- Tile encoding (`noise_tile.rs`): round 3 correction — this bullet was wrong. tiny-skia's `encode_png` already demultiplies the pixmap before writing the PNG, so the un-premultiply loop added here was a second conversion and darkened every texture; round 3 deletes it. The darkening measured below came from that loop plus the dropped `feColorMatrix` row (15 of 20 values), which also drew raw coloured turbulence. `NOISE_TILE_SIZE` in `src/constants.rs` is documented as the minimum tile side.

### Touched outside the home area

- `crates/mirrorworks/mtds/card_face/{noise_texture,noise_tile}.rs` and `NOISE_TILE_SIZE` in `src/constants.rs`, all named in the round-2 brief. No signature changes; C2's battlefield tiles get the same tile sizes their frequencies ask for. (Round 3 correction: there is no encoding fix — `encode_png` demultiplies itself; see above.)
- No `Cargo.toml`, `lele.toml`, justfile or hook touched.

### Heads-up for other branches

- Costs of the larger tiles (release, this PC, best of runs): first generation of the blue full-card tile (684×229) about 69 ms once per texture per process (old fixed 128 tile about 7–11 ms), cached lookups about a microsecond, later draws unchanged within noise (blue full card at 300 px best 12.8 ms, blue battlefield at 161 px 4.9 ms, dominated as before by art decode and text measuring). Memory: the blue tile's PNG is 254,652 bytes in the static cache (a 128 tile is about 23–34 KB); decoded it is 684×229×4 bytes transiently per parse.
- Field means after the fix (narrow strips inside the field edges): blue (51, 130, 184) against the mock-up texture's (44, 136, 197) on the same strips; green (63, 124, 90) against the C3 mock-up green (64, 128, 90). The lag-128 exact repeat is gone (mean absolute difference 0 → 13.8 on the blue left strip); the blue tile still repeats at its 229-unit height, where the difference is 1.2 (fine grain at frequency 0.035). Round 3 correction: superseded — with the matrix row restored and the extra loop deleted the same strips measure blue (60, 140, 191) and green (68, 131, 93), and the lag-229 difference is 0.0 (an exact tile repeat).
- Shots regenerated in `~/.local/share/delta-orch/mw/shots/c3/`: `dreadmaw.png`, `drake.png`, `compare.png`, `frames.png`.
