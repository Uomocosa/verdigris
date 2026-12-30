## 2026-12-30 (mirrorworks-b4: cards fly, turn and make room)

### Agreed with the user

- The motion values from the brief (`brief-b4.md`, plan "Motion"): hover 140 ms is left to the hand fan's existing springs; flights 240 ms ease-in-out, staggered 40 ms, at most 400 ms in all; tap/untap 160 ms ease-out as a cross-fade of the two finished pictures (whole-degree steps); row slides 200 ms ease-out; priority glow 70–100 % over 1.6 s in 16 steps; life counts over 300 ms.
- Motion is drawing only, from snapshot pairs: the snapshot is true at once, a new action mid-flight continues from the card's present place, hidden cards fly as backs (400.2), and a new game shows no motion.
- Identity across zones: 400.7 makes a new object on a zone change, and the engine does not keep the entity (`move_object.rs` spawns a new one and links the old through `LeftZone`). The snapshot builder now walks that chain and stores the first entity as `CardSnapshot::origin_entity`; motion matches old and new snapshots by origin, never by name.

### Changed

- New `motion` domain in `crates/ui` (`src/motion/`, `mtds/board_motion/`): pure placements for both snapshots, the diff (flights, taps, slides, life), curves and retargeting, all with time as a value. Durations and curves stand in `src/motion/__basic__/constants.rs` plus `ease_out`/`ease_in_out` in `mtds/board_motion/`.
- `BoardView` carries the motion (`motion`, `motion_start`, `last_layout`, `last_places`): `refresh`/`submit` retarget it on every action, `new_game` clears it, and render expires it after it ends or on resize. Flights, taps and slides are drawn by one overlay (`mtds/board_view/motion_overlay.rs`) above the board while the cards' real elements are hidden (opacity 0, still clickable); a tap cross-fades the untapped and tapped battlefield pictures under one rotation.
- `last_places` remembers where each card was last seen, so a card cast from hand (absent from the snapshot while on the stack) still flies hand → battlefield when it resolves.
- Priority pulse: `avatar_shadows` takes a strength; the avatar wraps its glow in a repeating 1.6 s animation with 16 steps. Life counts in `mtds/player_area/life_text.rs` over 300 ms.
- `CardSnapshot::origin_entity` (set by `from_zone` from the engine's `LeftZone` chain; preserved through the snapshot rebuilds) and `CardSnapshot::with_tapped` for the tap cross-fade.
- `CARD_CORNER_RATIO` lifted from `views/__basic__/constants.rs` to `src/constants.rs` (LELE019: the board's motion overlay in another top-level dir uses it).
- Previews: `board_view_b4_{play,tap,destroy,draw,pulse}` timelines drive a real `BoardView` (`PreviewMotion`); `player_area_ui_mp4_preview` added for the avatar animations. The player-area PNG preview window is now 1280×800 (at 400 the own seat's parts all stand below the window since B1, so it rendered a blank frame).

### Touched outside the home area

- Only `crates/ui/**` plus this note. `CardSnapshot` gained `origin_entity` (read by the motion code; every other reader ignores it) and `with_tapped`. `PlayerArea` gained `hidden` and `life_from`, `HandFan` gained `hidden`, `CountStack` gained `hidden_top`; every constructor in `crates/ui` sets them. `BoardView` gained `motion`, `motion_start`, `motion_layout`, `last_layout`, `last_places`. No `lele.toml`, justfile, `mirrorworks` or rule-engine change.

### Heads-up for other branches

- B4 is report-first (not landed). The overlay suppresses a flying card's real element with opacity 0 but keeps its hitbox, so clicks work on the new state during a flight; if GPUI ever stops hit-testing transparent elements this needs revisiting.
- A flight's rectangles are fixed at the layout of the action that started it; resizing mid-flight (or within the 500 ms grace after it) clears the motion instead of moving the card.
- The priority pulse repaints at 10 steps/s and only the avatar element animates; measured against the B1 later-frame figure (0.63 ms release) that is well under 5 % of one core even for a full-frame repaint.
- Known bugs recorded in the report: opening-hand snapshot pairs (e.g. the first snapshot after a refresh that spans the stack) fly directly hand → battlefield without showing the stack (the snapshot has no stack zone); hover stays on springs, not the brief's 140 ms ease-out.
