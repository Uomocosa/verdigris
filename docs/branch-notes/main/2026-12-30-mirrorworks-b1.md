## 2026-12-30 (mirrorworks-b1: every part of the board has its place)

### Agreed with the user

- The board's geometry lives in one place, `layout`: from the window size it gives one scale (`min(width/1280, height/800)`, at most 2) and the position of every part in the 1280 x 800 design space of `mockups/board.html`. Opponent parts keep their distance to the top, own parts to the bottom, left group/centre/right group to the left edge/middle/right edge.
- A tapped card's dark drop shadow turns with the card (the light still comes from above); the playable glow turns too. GPUI cannot turn a live shadow, so the shadow is its own turned picture.
- Rows: creatures (also a land or artifact that is a creature now) centred; lands and mana artifacts (605.1a) in the left group of the back row; everything else in the right group. Equal lands pile in groups of at most five, tapped lands apart, a differing land (counters or current characteristics) alone.
- Too many cards shrink their row as a whole, each row for itself, down to half size; below that cards overlap instead of shrinking further.
- Portrait keeps working with the same anchored geometry until the portrait job (B5).

### Changed

- This commit: `layout` holds the design constants and every rect/row computation (`crates/ui/src/layout/`, bodies in `crates/ui/mtds/board_layout/`); `PlayerArea` and `BoardView` place their parts absolutely from it (battlefield rows, avatars, piles, both hands, the right column, prompt/toast, info and "New game" at the midline). Deleted with it: `tile_scale`/`shared_tile_scale`, `rows_available_height`, `local_insets`, `local_avatar_insets`, `opponent_seat`, `field_grid_extent`, the seat constants, and the paged landscape hand (the fan step shrinks past seven cards instead).
- `rows()` classifies with `CardSnapshot::is_creature()` / `is_land()` / the new `CardSnapshot::has_mana_ability()` (current characteristics, else the printed definition), groups equal lands into piles of at most five with an untapped/tapped/mana-artifact order inside the left group.
- Land piles show every card of the pile (front whole, the others behind) with the "xN" badge from three up; the shadow of a battlefield card is a turned picture (`TiltedImage::shadow_source`, built by `shadow_canvas`/`shadow_blur`), glow included for playable cards.
- `busy_board_engine` is the mock-up's board as far as the fixtures go (The Mind Stone stands in for Sol Ring; Grizzly Bears is raised by Giant Growth for want of a +1/+1 counter fixture) and `PreviewBoardState::BusyBoardMany` (10 creatures, 12 lands, 10 in hand) was added with B1 preview scenes at 1920 x 1080 and 2560 x 1080.

### Touched outside the home area

- Nothing outside `crates/ui` and this note. `BoardLayout` gained `viewport_width`/`viewport_height`/`scale`/`table_scale` and the geometry methods; `PlayerArea.tile_scale` became `PlayerArea.layout`; `HandFan.fan_width` became `HandFan.scale`; `ActionBar.on_new_game` moved to a `BoardView` button at the midline. Round 2 rebased this onto B2 (`local/main`): `mat`/`edge`/`corners`/`midline` now take the `BoardLayout`, `BoardView::board_scale` and `midline_ends` are deleted (the portrait table scale lives in `BoardLayout::table_scale` until B5), and every right-column part has its own rect method.

### Heads-up for other branches

- B5 (portrait): portrait currently uses the same anchored design geometry (scale from the width, opponent anchored top, own anchored bottom) with other permanents folded into the creature row as before; `layout` is the one place to change.
- B3 (look): sizes now come from `layout` constants times `BoardLayout.scale` (avatar 84, life plate 62 x 32 at +66, right column 194 wide, buttons 50/30 high, hand cards 150 x 209); `views::HAND_CARD_HEIGHT` is the design 209 and the old seat/size constants in `views::__basic__::constants` are gone. The right column's parts (turn text 20 high with no plate, main/pass/attack buttons, prompt, toast) each sit at their own `BoardLayout` rect, so B3 can restyle and B5 can move them in `layout` alone.
- B4 (motion): the hovered hand card already rises until it is wholly inside the window and straightens/grows; the tap spring now also turns the shadow picture.
- The midline (B2's drawing) now follows `layout.midline_y()`/`midline_range()`: midway between the creature rows in every window size, its ends around the layout's centre at the table scale (x 250-1010 at 1280 x 800, 80-720 in portrait).
