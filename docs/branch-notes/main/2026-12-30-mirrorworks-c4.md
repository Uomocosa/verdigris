## 2026-12-30 (mirrorworks-c4: the text box of the full card)

### Agreed with the user

- Brief `mw/brief-c4.md` (drawing job C4 of epic mirrorworks): rules and flavour text in the full card's text box as on the print and in `mockups/print.js` — box fill, noise at 28%, the three inner shadows, padding 12/10/26/10, text centred vertically and never under the power/toughness panel; STIX Two Text 450 at 35.5 with line height 1.045 and letter spacing −.2 in ink `#141010`, real font widths deciding the breaks; shrink in small steps to about 18, flavour dropped first at the limit, rules text never cut; paragraphs 8 apart at full size; reminder text italic, flavour italic under the fine line with `*emphasis*` upright and attribution on its own line; in-text symbols round at .78 of the text size on the text line with `_` for `/` in file names and missing files written as text; Scryfall straight quotes become typographic; gained lines blue, lost lines red and struck through including their symbols; empty box when there is no text. Mock-up numbers win where the plan and the mock-up differ.

### Changed

- `crates/mirrorworks/src/text_box/` and `mtds/text_box/` rewritten around measured pieces: `pieces_of_text` (typographic quotes, parenthesis italics, flavour `*emphasis*` upright, hard lines, symbol pieces with missing files as text), `piece_width`/`space_width` (real widths at full size through the new styled measuring helper, cached per process), `wrapped_rows`, `laid_out` (paragraph gaps, flavour divider, centring, power/toughness-panel narrowing), `background_svg` (fill, noise pattern at .28, gradient inner shadows for the three CSS insets), `rows_svg` (text at the scaled size with proportional letter spacing, symbols at .78, one strike rect per lost row), and `svg` (tokenize once, shrink in .5 steps to 18, flavour out only at the limit). `paragraph_svg` is gone. New plain types `Piece`, `ParagraphPieces`, `LaidRow`, `Layout` in `text_box/__basic__/structs.rs` and `RowKind` in `__basic__/enums.rs`.
- Tests in `src/text_box/text_box.rs`: `test_usage` kept and extended, plus behaviour tests for reminder/flavour italics and hard lines, typographic quotes, symbols without a file, shrinking with flavour dropped last, no row under the power/toughness panel, the fine line position and the empty box, and one ignored known-bug test (text taller than the box even at 18).
- Shots (not in the repo): `shots/c4/{dreadmaw,bears,changed,long,symbols,emphasis}.png` at 744 wide plus timing notes, made with a temporary throwaway test that was deleted before committing.

### Touched outside the home area

- `crates/mirrorworks/src/card_face.rs`: one new shell, `CardFace::measure_styled_text` (style and letter-spacing aware measuring; the existing `measure_text` is unchanged).
- `crates/mirrorworks/mtds/card_face/measure_styled_text.rs` (new file, as the brief allows for a missing helper there) and its one-line index entry in `mtds/card_face/mod.rs` from `sync-methods`.
- No type another crate reads changed: `CardFace` gained an associated function only; `TextBox` is crate-internal.

### Heads-up for other branches

- C6: `TextBox` is still called the same way from `full::Page`, but its method set changed (`paragraph_svg` removed; `piece_width` gained an `is_italic` parameter). The panel-avoidance constants (`PT_PANEL_LEFT` 580, `PT_PANEL_TOP` 923 in `src/text_box/constants.rs`) are absolute full-card coordinates: they assume the full-card rectangle, the only caller today.
- Measured widths are cached for the process in `piece_width`/`space_width`; the cache is keyed by word and style at full size and grows with distinct words seen.
- Timing (throwaway, deleted): the C1 comparison face (no art, short text) draws a full card at 300 px in 7.2 ms best in release, as C1 measured; the real Dreadmaw with art and full text takes 16.3 ms best at 300 px in release — art decoding per draw and per-piece text shaping are the follow-up, not the measuring.
- Known bug (recorded, ignored test in `src/text_box/text_box.rs`): rules text that is still taller than the box at the 18-unit minimum would be clipped by the page's text-box clip; no real card reaches this (The World Spell, 433 characters, fits at about 28).
- No normal-layout Scryfall card carries a plain hybrid symbol such as `{2/W}` in its oracle text (searched), so `symbols.png` uses Birthing Pod (`{1}{G/P}, {T}` plus `{G}` in the reminder); the `{2/W}` → `2_W.svg` naming is covered by a unit test.

### Round 2 (brief-c4-2)

- `background_svg`: the right and bottom light-band rects used swapped positional `format!` arguments (a stray white line across the box, no light edge at right/bottom). All arguments are now named (`{right_band_x}`, `{bottom_band_y}`, …); new test `light_bands_lie_at_the_right_and_bottom_edge`, seen red first.
- `laid_out`: the flavour fine line (and its 15/13 gaps) is now drawn only when rules text precedes the flavour; flavour-only text is centred without it. New test `flavor_without_rules_has_no_fine_line_and_centres_without_its_gaps`, seen red first; `flavor_sits_under_the_fine_line_and_empty_box_is_empty` now lays out rules before flavour.
- Shots re-made (throwaway test, deleted): `dreadmaw.png`, `bears.png`, `emphasis.png` in `shots/c4/`.

### Round 3 (brief-c4-3)

- `laid_out`: new `Layout.centred` flag. It is true when no flavour row is shown and the rules text at its final size is either a single row, or exactly two rows from two paragraphs that each produced one row and neither of whose last pieces ends in a full stop. `rows_svg` then starts each rules row at the rectangle centre (x 372 on the full card) minus half its real measured width, symbols included; the lost-row strike follows `row_start`. All other cases keep the left padding. New tests `short_rules_text_is_centred_sideways_without_flavour` (seen red first: "Flying" rendered at the left padding) and `flavoured_wrapped_and_full_stop_rules_text_stays_left`.
- Shot (not in the repo): `shots/c4/short.png`, six full cards at 372 wide side by side (Storm Crow, Dreadmaw plain / gained Flying / lost Trample + gained Flying, Counterspell, Wind Drake with flavour), made with a temporary throwaway test deleted before committing. Ink centres measured at scaled x 185-186.5 against the 186 centre for the centred cards; Wind Drake's "Flying" ink starts at scaled x 34 (the left padding).
