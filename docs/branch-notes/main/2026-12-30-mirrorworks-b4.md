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

## 2026-12-30 (mirrorworks-b4-2: one clock for every motion)

### Agreed with the user

- Round 2 of B4 (`brief-b4-2.md`): a card that slides and taps at the same time does both (slide keeps the card's angle); a moving card looks exactly as at rest (shadow turned with it, glow, pile badge — last motion frame and first rest frame are the same picture); one motion clock for the board (real time in the app, exactly 1/60 s per frame in a preview; a late frame skips ahead; a motion's pictures are drawn before its time starts); release speed measured per frame kind, limit 8 ms including the first run. Hover springs, the missing stack picture (M4) and resize-ends-motion are accepted as they are.

### Changed

- `BoardView` carries one `MotionClock` (`src/motion/__basic__/structs.rs:83`, fields at `src/board_view.rs:108` `now_us`/`motion_elapsed_ms`/`tick_virtual_clock`): every motion reads elapsed time from it, `with_animation` is gone from flights, taps, slides, life and pulse. While a motion runs, render asks for the next display frame (`window.request_animation_frame` in `mtds/board_view/motion_part.rs:6`); at rest it asks for none, except the pulse's 10 wakes a second (`mtds/board_view/start_pulse_timer.rs:8`, a 100 ms timer task that stops when priority or the virtual clock ends it). In previews `PreviewMotion::apply` ticks the clock by exactly 1/60 s per frame. A new motion is `pending` until its first render has drawn it, then its start is stamped (`begin_motion_if_pending`), so its pictures are drawn before its time runs; elapsed time is computed from the stamp, so a late frame skips ahead instead of stretching.
- Slides keep the card's angle and a slide-plus-tap does both: placements carry each card's rest angle (`PlacedCard::angle_degrees`), flights carry from/to angles, and a tapped card whose rect also moved gets a tap motion over the slide's 200 ms for its rect while the turn itself still finishes in 160 ms (`angle_at`/`grey_at` read `TAP_MS`). Tests at `from_places.rs:419` (does both), `:466` (sliding tapped card keeps 12°), `:520` (land pile slides as one pile).
- Moving cards look exactly as at rest: the battlefield rests' shadow+face drawing is now `BattlefieldCard::visual`/`face_visual`/`shadow_visual` (`mtds/battlefield_card/{visual,face_visual,shadow_visual}.rs`), shared by the rest renderer and the overlay (tap: shadow once, two faces cross-faded). Slides of a land pile are one grouped slide drawn as the pile with its badge (`group_slide_layer.rs:14`); flights to/from a graveyard or library top draw the pile with underlayers and count badge (`pile_layer.rs`); hand cards keep their cost plate and shadow in flight. Flight/slide/tap pictures are drawn at their resting width (`picture_width`), not at every interpolated width, so no picture is drawn inside a motion.
- Life: a second life change mid-count continues from the number shown (`continued.rs:5` retargets `from` through `life_at` and shifts the delay); life and pulse values are computed by `BoardView` from the clock and passed into `PlayerArea` (`life_motion`, `life_elapsed_ms`, `pulse_elapsed_ms`), so the avatar and life plate draw plain values with no animation of their own. Test at `retarget.rs:92`.
- Previews: the six B4 scenes now run at 60 fps with the virtual clock (actions delayed until the fan's entrance springs have settled) plus a new `life` scene (Lightning Bolt, 20 → 17); `board_view_b4_life_mp4_preview` added.
- Deleted: `BoardView::battlefield_picture`, `full_picture`, `at_rect`, `at_centre` and the `mtds/player_area/life_text.rs` delegate (inlined into `PlayerArea`).

### Touched outside the home area

- Only `crates/ui/**` plus this note. `PlayerArea` lost `life_from` and gained `life_motion`, `life_elapsed_ms`, `pulse_elapsed_ms`; `BoardView` lost `motion_start` and gained `clock: MotionClock`; `BattlefieldCard::visual`/`face_visual`/`shadow_visual` are new public helpers (the rest renderer uses them too). `PULSE_STEP_MS` added to the motion constants. No `lele.toml`, justfile, `mirrorworks` or rule-engine change.

### Heads-up for other branches

- B4 round 2 is report-first again (not landed). While a motion runs the board asks for a frame per display refresh; the pulse wakes the board 10 times a second via a detached timer task that ends itself when priority ends or a virtual clock starts.
- Release timing (`motion_frame_timing`, nextest `--release`): flight+slide median ~0.25–0.5 ms, tap ~0.5–1.1 ms, pulse ~3 µs, worst frames under 1.4 ms in both runs (limit 8 ms). The first measurement before the resting-width fix had a 15.4 ms worst flight frame (a new picture size drawn mid-flight); the fix is in.
- Known bug recorded in the report: a card flying onto a land pile lands as a single card — the pile's behind-cards and badge pop in when the flight ends (the flight does not carry its destination slot's members yet).

## 2026-12-30 (mirrorworks-b4-3: flights on top, piles land whole, then land it)

### Agreed with the user

- Overlay order, from below: slides, taps, flights; among flights the one that started last (latest delay) on top, so a tapping card lies above the sliding ones and a flying card above everything.
- No see-through card mid-cross-fade: the old picture stays at 100% while the new one fades in on top, then the old one goes; at every moment at least one layer has opacity 1. The same for the tap's grey, with one shadow/glow, never doubled.
- A land played onto a pile (and tapping into/out of a pile) is fixed now, not a known bug: the pile below stays drawn, the badge counts up at landing, and the last motion frame equals the first rest frame.

### Changed

- `BoardMotion::layer_order` (`mtds/board_motion/layer_order.rs:5`) returns slides, taps, then flights by (delay, index); `motion_overlay` draws in exactly that order (`flight_layer` extracted, `mtds/board_view/flight_layer.rs:9`).
- `flight_opacities` (`flight_opacities.rs:5`) and `tap_opacities` (`tap_opacities.rs:5`): the destination fades in over eased progress 0.4–0.6 while the source stays at 1.0, then the source fades out over 0.6–0.8. The tap draws its shadow once (from the new snapshot card) under the two faces (`tap_layer.rs`).
- `FlightMotion`/`TapMotion` gained `to_members: Vec<PileMember>`, `to_slot_index`, `to_slot_count` (`src/motion/__basic__/structs.rs:34,68`): the other members of the destination battlefield slot, with their old and new rects (`pile_members.rs:6`). Those members are covered by the flight/tap (no separate slide), hidden at rest, and drawn under/over the arriving card by slot index (`pile_members_layer.rs:9`); the badge shows the old count during the motion and the new count once landed (`pile_badge_count.rs`, `pile_badge_layer.rs:10`). A forest tapping out of a pile keeps the round-2 behaviour: the remaining pile slides with its new badge from the start, and the tap carries no members.
- `field_places` slot ids no longer restart per row (two rows could share a slot id, which the first pile-members test caught).
- New `board_view_b4_land` preview (Forest from hand onto a pile of 3; its engine ticks once so a click has priority).

### Heads-up for other branches

- B4 lands with this round. The destination-pile members ride on the flight/tap that lands on them; a retargeted flight keeps the members from the snapshot pair that created it.
- `hover.mp4`/`hover.png` in the orchestrator's shots folder were deleted as briefed (round 1's spring hover); the springs themselves are unchanged.

## 2026-12-30 (mirrorworks-b4-4: no ghost card in a cross-fade)

### Changed

- `card_layer`, `tap_layer` and `pile_layer` called `.absolute()` and then `.relative()`; GPUI keeps only the last one, so the moving pictures stood in the normal flow and the second picture of a cross-fade was drawn one card height below the first. The `.relative()` calls are gone.
- `BoardMotion::flight_angle_at` (`crates/ui/mtds/board_motion/flight_angle_at.rs`): both pictures of a flight share one angle, moving from the old place's to the new one's.
- Test `two_flights_mid_fade_stay_inside_their_rects` (`flight_layer.rs`) draws two flights mid-fade and finds no changed pixel outside their rects (red before: 13636 pixels).

### Heads-up for other branches

- Never write `.absolute()` and `.relative()` on the same element; an absolute element already is the origin of its absolute children.
