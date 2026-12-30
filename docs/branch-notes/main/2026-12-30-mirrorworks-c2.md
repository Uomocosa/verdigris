## 2026-12-30 (mirrorworks-c2: the battlefield card like the mock-up)

### Agreed with the user

- Brief `mw/brief-c2.md`: `Shape::Battlefield` drawn like `tile()` in `mockups/card.js` with `mockups/card.css` (later CSS lines win), as on `mockups/board-slate.png`; the user said "the font for the card on the field is perfect". Shadows and glows outside the card stay the board's work.

### Changed

- `crates/mirrorworks/src/battlefield/` and `mtds/tile/`: black 5/5/9 border with a 1-unit white 18% inner top edge, coloured band (top corners 3, bottom corners 13) with the cached noise and inset top/bottom lines, elliptical name bar (Alegreya 800, 12 units, 10.2 over 17 characters, shrinking to 8 then ending in an ellipsis by measurement), art cropped at 50%/30% from the JPEG's real dimensions (flat frame-colour area without art), power/toughness plate 42x21 growing left past its text plus 8 units a side and coloured by `Change`, keyword badges from x=4 (all 13 redrawn as our own bold light shapes on #14171c; more than 4 shrink so they end before the plate), counters as round blue badges stacked downward (a kind of +1/+1 shows "+N", of -1/-1 shows "-N", any other kind its amount; at most 3 kinds, then an ellipsis badge), and tapped as one feColorMatrix group (saturation 0.25, brightness 0.72) under the full-brightness turn mark. The caller still turns the picture.
- Counter badges are moved inside the card: right edge 3 units from the card edge (the mock-up sticks out 5 units on the right, i.e. centre 133; here centre 125, top still 14), so the picture stays 140x110.
- `Frame::Land` battlefield colours are the channel-wise midpoint of Artifact and Gold, a warm grey-brown whose frame gradient straddles the full card's land field #aa8c75: frame #cabf94 -> #8d8059, bar #f4f2e2 -> #d4ceb2, line #564c31. Lands of one colour still use that colour; the caller chooses the frame.

### Touched outside the home area

- Nothing outside `crates/mirrorworks/src/battlefield/**`, `crates/mirrorworks/mtds/tile/**`, `crates/mirrorworks/mtds/badge_icon/**` and this note. No public API change: `Tile::badges_svg` and `Tile::power_toughness_svg` gained a `Pictures` parameter (crate-internal), and `Tile` gained `band_path`, `name_bar_svg`, `name_text` and `power_toughness_width` shells.

### Heads-up for other branches

- C6 (and anything reading counters) must know the badge text rules: `Counter { label: "+1/+1", amount: 2 }` draws "+2", `"-1/-1"` draws "-1" times the amount, any other label draws just its amount, duplicate labels are summed, non-positive amounts are skipped, and more than three kinds draw three badges plus an ellipsis badge with the stack step squeezed to 23.
- Drawing time at 161 px could not be verified under 4 ms release on this PC during the job (load average 24 from the parallel workers): best measured 6.8-8.7 ms with real art, 4.5 ms without art, of which the shared JPEG decode in `mtds/card_face/svg_options.rs` is about 4 ms (already recorded by C3). Name measuring itself is about 0.1 ms.

### Round 2 (name bar hook, four badges, smooth art)

- The name bar's border path had its bottom-left arc endpoints swapped, drawing a dark hook across the first letter; `Tile::rounded_path(x, y, w, h, rx, ry)` now builds every uniform-corner outline (name bar, its border, the power/toughness plate and its inner ring — the inner ring had the same swap, found by auditing every positional `format!` in `mtds/tile/` and `src/battlefield/`). A tile test checks every outline point and corner endpoint against its rectangle.
- Flying, trample, menace and vigilance badge drawings replaced with the orchestrator's exact shapes; the other nine badges unchanged.
- Art is decoded and resized once per art and target size (`CardFace::sized_art`, averaging Triangle filter, cover-sized, never enlarged, at most 16 kept per thread), encoded as PNG via tiny-skia (the `image` crate here has only the jpeg feature). `svg_options` takes the art's pixel size; `draw` computes it from each shape's art rectangle (battlefield 120x73 units, full card 628x459), so both shapes get smooth art. Crops unchanged. Measuring callers pass no art size.
- Release timing at 161 px (best of 20, this PC under parallel load): first draw 8.80 -> 4.53 ms, later draw of the same art 8.43 -> 4.06 ms; full card at 300 px: 16.57 -> 9.53 ms first, 15.96 -> 9.47 ms later.

### Round 3 (small art too soft)

- `sized_art` now resizes with Lanczos3 instead of Triangle (`mtds/card_face/sized_art.rs:57`).
- `draw` pastes the sized art 1:1 on whole device pixels after the SVG render
  (`CardFace::overlay_art`, `mtds/card_face/overlay_art.rs:51`, called at
  `mtds/card_face/draw.rs:74`): integer clip rect at the art box, focus offsets
  (battlefield 50% x / 30% y, full centre) preserved by integer rounding, rounded
  corners honoured on the battlefield tile. A tapped battlefield card keeps the
  SVG-drawn art so the tapped colour filter still applies.
- `MAX_SIZED_ART` raised 16 -> 64 (`src/constants.rs:20`).
- Sharpness (mean abs neighbour difference over the art area): battlefield 161 px
  reaches 99% of the 483->161 Lanczos reference for all three measured cards; the
  full card at 300 px measures 107-118% of its 900->300 reference, whose needed
  762x557 art exceeds the 626x457 source, so that reference is itself soft (a
  direct Lanczos resize of the source agrees with our full-card art within
  0-8%). Numbers and timings in the c2 report.

### Round 4 (art under badges and plate again)

- The art is back inside the SVG at its drawing-order place; `overlay_art`, `paste_rows` and `inside_rounded` are deleted. `draw` passes the device size down (`CardFace::svg` -> `Tile::svg`/`Page::svg` -> `art_svg`); with it, `art_svg` places the `<image>` on whole device pixels: width/height in card units are the resized PNG's pixels divided by the scale, x/y are the focus position (battlefield 50% x / 30% y, full centre; crops unchanged) rounded to whole device pixels then divided by the scale. Without a device size (tests, measuring callers) the old fractional cover placement is kept. Clip path and dark border stay as they were.
- resvg 0.49 draws a raster image as a pattern (`resvg-0.49.0/src/image.rs`: `OptimizeQuality` -> Bicubic, `CrispEdges`/`Pixelated` -> Nearest), and a 1:1 Bicubic sample still blurred (84% of reference). The placed `<image>` therefore carries `style="image-rendering:crisp-edges"` (usvg 0.49 skips that value as a plain attribute, `parser/svgtree/parse.rs`, and honours it in `style=""`), giving 99-100% of the battlefield reference and 100% of a direct Lanczos resize on the full card. A tapped card's art goes through the tapped filter again and measures 93-95%.
- Lanczos3 and the cache of 64 are unchanged. Timings (release, best of 20, load ~8-11): battlefield 161 px 3.82 ms, full 300 px 9.31 ms — no slower than round 3.
- New tests: a battlefield card with badges, a counter and a plate draws the same plate/counter centre pixels with art as without (badge centre within the 5% its 95% fill opacity lets through), and the full card's dark art border pixel on each of the four sides is the same with art as without.
