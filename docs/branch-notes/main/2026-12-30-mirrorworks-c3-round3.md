## 2026-12-30 (mirrorworks-c3 round 3: the frame texture is white noise again)

### Agreed with the user

- Brief `mw/brief-c3-3.md`: round 2 regressed the frame texture — rainbow specks in the green frame, purple/teal bands in the blue. The 20b80097 rewrite of `noise_tile.rs` dropped one row of the `feColorMatrix` (15 values instead of 20), so the filter step was invalid and the raw coloured turbulence was drawn. The credits line and the larger blue tile from round 2 stay.

### Changed

- Noise tile matrix (`crates/mirrorworks/mtds/card_face/noise_tile.rs`): the third row is back — `0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 2.6 0 0 0 -.62`, the same 20 values as `mockups/print.js`.
- Tile encoding: round 2's un-premultiply loop is deleted. It was a second conversion: tiny-skia 0.12.0 `PixmapRef::encode_png` already demultiplies (`let demultiplied_data = self.to_owned().take_demultiplied();`, then writes that to the PNG), so the loop double-darkened every texture. The darkening round 2 measured came from the missing matrix row plus this loop, not from raw premultiplied encoding.
- Test (`crates/mirrorworks/src/card_face.rs`, in the existing `test_usage`): decodes the blue (0.006/0.035, seed 9) and green (0.075/0.075, seed 4) tiles and asserts every pixel with alpha > 0 is white (each straight-alpha channel at least 250) and that alpha varies. Seen red first — blue tile pixel straight (0, 0, 0, 5) — then green. `tiny_skia::Pixmap::decode_png` returns premultiplied pixels, so the test demultiplies before the white check.

### Touched outside the home area

- Only `crates/mirrorworks/mtds/card_face/noise_tile.rs` and the test in `src/card_face.rs`. No signature changes; C2's files untouched.

### Heads-up for other branches

- Field means on the same narrow in-field strips as round 2, re-measured after the fix: blue (60, 140, 191) and green (68, 131, 93) — both brighter than round 2's (51, 130, 184) / (63, 124, 90), because the round-2 loop darkened them; green matches the mock-up green (64, 128, 90) within 4 per channel and is identical to the pre-round-2 shot. The round-2 numbers and its encoding explanation are superseded (corrected in the round-2 note).
- The blue 229-unit vertical repeat is now exact (mean absolute difference 0.0 at lag 229, as a tiled pattern must be); still a known limitation, not chased.
- Shots regenerated in `~/.local/share/delta-orch/mw/shots/c3/`: `dreadmaw.png`, `drake.png`, `compare.png`, `frames.png`, and new `texture.png` (green/blue/black/red/white strips x 25-125, y 700-1000, enlarged 4x side by side). Dreadmaw uses the printed rules and flavour text of `shots/c4/dreadmaw.png`; its text bands are identical to C4's (rules 677-783, flavour 818-917).
