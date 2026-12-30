## 2026-12-30 (mirrorworks-c3: the full card like the print)

### Agreed with the user

- Brief `mw/brief-c3.md`: `Shape::Full` drawn like `printed()` in `mockups/print.js` (values the user approved): outer card, colour field with large lower corners, coloured backing, art, title and type bars with elliptical ends and inset edges, set symbol, mana cost with drop shadows, credits, and the sunken power/toughness plate. Changed type line and power/toughness colours follow `Change` (gained/raised blue, lost/lowered red, a lost type line struck through).
- Colours for White, Black, Red, Gold, Artifact and Land measured from Scryfall scans (`frame:2015 -is:fullart -is:showcase border:black`), three cards each, median of flat areas; Green and Blue keep the mock-up's measured values. `Credits` gains `rarity: Option<char>`.
- The text box stays C4's: this job passes its rectangle, colours and lines only.

### Changed

- `crates/mirrorworks/src/full/`: `page.rs` shells plus `mtds/page/{svg,bar_svg,bar_text_svg,field_path,fit_text_size,art_svg,mana_svg,set_symbol_svg,plate_svg,credits_svg}.rs` rewritten to the print values; `constants.rs` gains bar/backing/field geometry; `frame_colors.rs` gains the measured White/Red/Gold/Artifact/Land values (Black keeps its mock-up values; the new scans agree with them except the field strip, which sits in the frame's edge shadow) with noise picked by measured field contrast.
- `crates/mirrorworks/src/__basic__/credits.rs`: `rarity: Option<char>`; the two constructions that build a `Credits` (in `card_face.rs`'s and `page.rs`'s tests) pass `Some('C')`. Credits render "C 0646" / "J25 • EN  Jesper Ejsing" / "™ & © 2024 Wizards of the Coast", with missing parts leaving no gap, and nothing drawn without credits.
- Name and type line shrink by measurement until they fit beside the mana cost / set symbol (floor 4 units, needed by the longest real card name with a five-symbol cost). Power/toughness shrinks to stay inside its plate (`10/10`, `*/1+*`).
- Shots in `~/.local/share/delta-orch/mw/shots/c3/`: `dreadmaw.png`, `drake.png`, `compare.png`, `frames.png`, `edge-cases.png`, `timing.txt`. Measured against a headless render of `mockups/print.html`: name and type ink boxes within 1 unit, credits and copyright boxes within 3, flat-area means within 6 per channel except the blue field strip (red channel 13 over, a texture-tile effect at the blue noise frequency).

### Touched outside the home area

- `crates/mirrorworks/src/__basic__/credits.rs` (the shared `Credits` type named in the brief) and its two construction sites in `crates/mirrorworks/src/card_face.rs` and `crates/mirrorworks/src/full/page.rs` (the second is in this job's own `full/`). No other crate constructs a mirrorworks `Credits` today (grep for `Credits {` over `crates/` finds only these).
- No `Cargo.toml`, `lele.toml`, justfile or hook touched.

### Heads-up for other branches

- C6 (and anything building a `Credits`) must pass the new `rarity` field; `Some('C')` for a common printing.
- Measured scan colours for White/Black/Red/Gold/Artifact/Land are in `~/.local/share/delta-orch/mw/scans/index.json` with the scans beside it; the per-frame medians are in `frame_colors.rs`. Land has no power/toughness plate on real lands, so its plate colours are derived from the same scans' bar/text-box flats and recorded as such in the report.
- Timing (release, best of 5, on a contended PC): full card at 300 px 17.5 ms with real art, 7.0 ms bare; the art JPEG decode in the shared `svg_options` resolver is about 6 ms of the full-card time and the text box's per-piece measuring about 4 ms — both outside this job's files, recorded as follow-ups in the report.
