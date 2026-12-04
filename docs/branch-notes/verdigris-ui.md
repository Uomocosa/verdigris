# verdigris-ui

## 2026-12-04

### Agreed with the user
- Job A of the Arena-faithful UI brief: procedural playmat with vignette and red seam, centred avatars/life plates, fanned opponent hand, side-edge piles with round count badges, compact phase strip and one glowing primary button (landscape and portrait). Local hand fan curve/hover and battlefield tile glow/shadows belong to jobs B and C and were left alone.

### Changed
- (pending commit hash) Arena board backdrop, seat layout, piles and action bar (Job A).

### Touched outside the home area
- None; all edits are under `crates/ui/` apart from this branch note.

### Heads-up for other branches
- `views::ClickHandler` is now `Rc<dyn Fn…>` rather than `Box<dyn Fn…>` so one action handler can back both the primary and secondary button; handler construction sites use `Rc::new`.
- `ActionBar` has a new `has_priority` field; `views::PlayerArea::life_badge` was replaced by `avatar` and `opponent_seat`.
- New palette constants live in `crates/ui/src/constants.rs` and `crates/ui/src/views/__basic__/constants.rs`; gpui `rgba()` takes `RRGGBBAA`, not ARGB.
- `LANDSCAPE_PILE_HEIGHT`/`PORTRAIT_PILE_HEIGHT` are now 70px; `rows_available_height` opponent expectation updated from 220 to 262.
- `views/HandFan::render` no longer draws the "Hand (N)" label; job B should keep it removed when changing the fan curve.
