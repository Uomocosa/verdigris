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
