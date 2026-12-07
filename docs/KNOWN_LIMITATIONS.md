# Known limitations

## Card tilt / rotation is a CPU workaround

gpui (pinned rev `9fa23a0`) can only transform **SVG** elements (`Svg::with_transformation`
in `crates/gpui/src/elements/svg.rs:69`). Images (`Window::paint_image` in
`crates/gpui/src/window.rs:5574`, `PolychromeSprite` in `crates/gpui/src/scene.rs:1150`) and divs
have no transform, so a live card can't be rotated on the GPU. Upstream reports the same
limitation (rotating an `<Image>` scales it instead of turning it):
https://github.com/longbridge/nsh/issues/1257

**Workaround:** `cards::TiltedImage` rotates the card scan (`<name>__normal.jpg`) on the CPU
with the `image` crate. It decodes and masks each scan once, downscales it once to the display
size (`width × window.scale_factor()`), and caches one frame per
`(path, whole degree, display size)`. The mask makes the scan's square JPEG corners transparent
outside a rounded rectangle of radius `0.045 × source width`, so the light pixels outside the
card's printed rounded edge cannot show as corner specks when it is turned.

**Consequences**
- A tilted card is a flat picture: no live counters, P/T or glow while it is turned.
  The hand fan keeps the scan when hovered and straightens it smoothly, adding the
  live card's glow when playable; the live data-drawn face appears there only for
  face-down cards or cards without a scan. A tapped battlefield tile keeps the whole
  face in the turned picture (40° clockwise at rest): no live P/T box, counters or
  playable glow while it is turning or tapped. At 0° the live tile is used.
- Battlefield tiles are also drawn on the CPU while turned: `cards::FieldTileFace` rasterises
  the tile (frame, name bar, art, P/T and counters) into an `RgbaImage`, and `TiltSource::Picture`
  routes that picture through the same rotation core. No playable glow is baked into the picture.
  The tile is an SVG rendered by `resvg`/`usvg` with the bundled fonts; the 0° picture matches
  the live tile within 1–2 px in the preview crops (see the D1 report, section D1b).
  A group whose top card is tapped drops its upright underlayer rims; the `x{count}` badge
  stays at the turned tile's bottom-right.
- A card with no `__normal.jpg` scan is not tilted (it falls back to today's look).
- The first frame at each new angle costs a CPU rotate. Measured for
  `grizzly_bears__normal.jpg` at 45° and 292×408 px (146×204 at 2× scale), debug build,
  cold caches: decode + rounded-corner mask ≈23 ms once per scan; downscale to the display
  size ≈8 ms once per size; the rotation itself ≈19 ms per new angle (three runs: 19.0–19.1 ms).
  The old source-size rotate measured 283 ms; rotating the cached display-size copy is about
  15× faster. Measured by `cards::tilted_image::tests::rotating_grizzly_bears_scan_by_45_degrees`.

**Remove when** gpui gets transforms for images or elements. Then delete `TiltedImage`
and rotate the live card instead. Watch the Zed/gpui changelog.
