## 2026-12-30 (mirrorworks-c6: every card in the app is drawn by mirrorworks)

### Agreed with the user

- One place in `crates/ui` turns a `CardSnapshot` + `CardImageCache` into a
  `mirrorworks::CardFace`, its `Pictures`, and a drawn `TiltSource::Picture`;
  battlefield, hand, stack and enlarged cards all use it, and the old drawing
  code (`FieldTileFace`, `live_tile`, `CardFrame`, bars, boxes, badge) is gone.
- The face shows current colours (105.2a–c, basic-land colour on the
  battlefield shape), the printed cost always (118.9c), the current type line,
  printed rules text with gained/lost keywords marked (613.1f), raised/lowered
  numbers, counters, badges and the tapped picture; a hand card's plate above
  it shows the cost now (601.2f).
- Hand cards are drawn by `mirrorworks` only at resting/hovered device sizes;
  animation frames scale and tilt that one picture. Whole-card Scryfall scans
  are no longer downloaded or shown.

### Changed

- New `cards::CardPicture` (`crates/ui/src/cards/card_picture.rs`, bodies in
  `crates/ui/mtds/card_picture/`): `from_card`, `face(shape)`,
  `picture(shape, width_px)`, `picture_key`, `actionable_shadows`. The art
  file is read once per path and shared (`Arc`); a missing art file requests
  the download and the picture is remade when it arrives.
- `BattlefieldCard`, `HandCard`, `StackCard`, `InspectCard` and the hand fan
  render `CardPicture` pictures; tapped battlefield tiles tilt 12° with the
  greying/mark drawn by `mirrorworks` (`TAPPED_TILT_DEG`), no extra opacity.
  Battlefield tile height is derived from the preferred width in
  `layout::PREFERRED_FIELD_TILE_HEIGHT` (140:110).
- Deleted: `FieldTileFace`, `FieldTilePicture`, `BattlefieldCard::live_tile`,
  `CardFrame` (its `actionable_shadows` moved to `CardPicture`), `NameBar`,
  `TypeBar`, `TextBox`, `PtBox`, the hand counter badge, `TiltSource::Scan`
  and scan decoding, the `Normal` image kind and its download
  (`FetchedCardImage.normal`), the two committed `__normal.jpg` scans, and
  the `resvg`/`usvg`/`tiny-skia`/`fontdb` dependencies of `crates/ui`.
- New preview state `PreviewBoardState::BusyBoard` (busy board, portrait too).

### Touched outside the home area

- `NOTICE.md` (one paragraph: art crops drawn by `mirrorworks`, credits line,
  no whole-card scans), `crates/ui/assets/cards/SOURCE.txt` (one line),
  `crates/ui/Cargo.toml` + root `Cargo.lock` (the `mirrorworks` path
  dependency and the removed crates). Two metadata lines in lele.toml files,
  no rule relaxed: `mirrorworks` added to `crates/ui/lele.toml`
  `depends_on` and to the root `lele.toml` `members` (LELE047 sync for the
  brief's decided path dependency; trailer in the commit). `crates/mirrorworks`
  is untouched.

### Heads-up for other branches

- Removed public API: `FieldTileFace`, `FieldTilePicture`, `CardFrame`,
  `NameBar`, `TypeBar`, `TextBox`, `PtBox`, `HandCard::counter_badge`,
  `HandCard.mana_symbols`, `TiltSource::Scan`, `TiltSourceKey::Scan`,
  `TiltedImage { path }` (now `{ source }`), `CardImageKind::Normal`,
  `FetchedCardImage.normal`, `TAPPED_CARD_OPACITY` (40° tap → 12°),
  `cards::CARD_REFERENCE_WIDTH` re-export. Fake image sources in tests lose
  the `normal` field; the worker now notifies once per fetch (`ArtCrop` only).
- Follow-up (measured, release): a busy board's first frame with an empty
  picture cache takes ~129 ms for 8 distinct pictures (limit 64), a later
  frame ~1.2 ms. Proposal, not built: draw hand cards at resting size first
  and the hovered size only on first hover.
