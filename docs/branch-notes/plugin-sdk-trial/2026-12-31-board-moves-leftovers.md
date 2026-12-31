## 2026-12-31 (board-moves leftovers: viewer-free settle, phone buttons, list widths)

### Agreed with the user

- First commit of `board-online`: the three `board-moves` leftovers it names, landed before the online work. (1) Making a view must not move the game: the game settles once, after the start and after everything that changes it, the same for everybody; `view` only reads. (2) On a phone the quiet-button texts wrap to two lines at 12 real pixels inside their buttons. (3) A list is as wide as its longest line needs, at most 560 design pixels, longer lines wrap and grow; a card list is at least 290 wide.

### Changed

- Settle: `MagicMatch::settle` no longer takes a viewer (`crates/server/mtds/magic_match/settle.rs`); `MagicMatch::view` only reads. Settle now runs after `take`, `set_auto_pass` and `restart` (and at construction), and auto-pass never passes the starting seat's first main phase for anyone. Test: `both_seats_see_the_same_revision_and_asking_again_changes_nothing` over seeds with both starting seats.
- Phone buttons: quiet-button labels wrap (`ActionBar::quiet_lines`, balanced two-line split on a phone, 6 real pixels of side space). The portrait pass button is wider and starts further right, the portrait main button narrower, so both labels stay inside and no busy-board part overlaps. Test: `quiet_text_size::test_usage` measures each wrapped line in its own button.
- Lists: `BoardView::needed_list_width` (least 290, most 560 design pixels), `list_wrapped_lines`, and rects built from them (`middle_list_rects`, `card_menu_rects`); list lines grow when they wrap (`list_panel` uses a minimum height). The mode test asserts the Barbed Lightning list width and on-screen fit.

### Touched outside the home area

- `crates/server` settle/view/take/set_auto_pass/restart signatures (the leftover's own points) and `crates/ui` layout constants for the portrait pass/main buttons. `MagicMatch::settle` is `pub(crate)`; no other crate reads it.

### Heads-up for other branches

- `view` no longer advances auto-passed seats: a caller that relied on asking for a view to drive the game must settle (or take passes) itself. The board's local dummy seat 1 still drives through `take`.
