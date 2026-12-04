# Known limitations

## Card tilt / rotation is a CPU workaround

gpui (pinned rev `9fa23a0`) can only transform **SVG** elements (`Svg::with_transformation`
in `crates/gpui/src/elements/svg.rs:69`). Images (`Window::paint_image` in
`crates/gpui/src/window.rs:5574`, `PolychromeSprite` in `crates/gpui/src/scene.rs:1150`) and divs
have no transform, so a live card can't be rotated on the GPU. Upstream reports the same
limitation (rotating an `<Image>` scales it instead of turning it):
https://github.com/longbridge/nsh/issues/1257

**Workaround:** `cards::TiltedImage` rotates the card scan (`<name>__normal.jpg`) on the CPU
with the `image` crate and caches one frame per whole degree.

**Consequences**
- A tilted card is a flat picture: no live counters, P/T or glow while it is turned.
  The fan straightens the hovered card to the live card; a tapped card at rest
  draws the live PT box and counters upright on top of the sideways picture.
- A card with no `__normal.jpg` scan is not tilted (it falls back to today's look).
- The first frame at each new angle costs a CPU rotate. Measured for
  `grizzly_bears__normal.jpg` at 45°: 283 ms (debug build, single rotation, cold cache;
  measured by `cards::tilted_image::tests::rotating_grizzly_bears_scan_by_45_degrees`).

**Remove when** gpui gets transforms for images or elements. Then delete `TiltedImage`
and rotate the live card instead. Watch the Zed/gpui changelog.
