## 2026-12-30 (mirrorworks-b2: the board is a stone table with a brass edge)

### Agreed with the user

- The green mat and red seam go; the board lies on the dark stone table picture
  from the approved mock-up, with a dark edge, a brass line and corner
  ornaments, and a thin brass midline with a small diamond (brief B2, plan
  "Board, 1280 × 800" rows Table, Light, Edge, Midline, Brass).

### Changed

- `BoardView::mat` now draws the table picture (`ObjectFit::Cover`) and the
  edge over it; `midline` takes the window height and the line's y as
  parameters (the caller passes `height * 0.5` today).
- New `mtds/board_view/{board_scale,table_image,edge,corners,midline_ends}.rs`;
  `BoardView::table_path` is an inline method in `src/board_view.rs` (LELECORE009)
  with `BoardView` shells; the two pictures are copied to
  `crates/ui/assets/table/`.
- Deleted the highlights, vignette and fade strips and their constants;
  `MAT_EDGE` is now the plain stone colour `rgb(76, 79, 82)`.
- `NOTICE.md`: one sentence that the table pictures are our own work.

### Touched outside the home area

- `crates/ui/mtds/board_view/mod.rs` (module and re-export lines for the new
  helper files), `NOTICE.md` (the one sentence the brief allows). Nothing else.

### Heads-up for other branches

- `BoardView::midline` now takes `(width, height, y)`; B1 passes its own y
  later. Removed constants: `MAT_CENTER`, `MAT_HIGHLIGHT`, `VIGNETTE_OPACITY`,
  `VIGNETTE_WIDTH`, `MIDLINE`, `MIDLINE_GLOW`, `MIDLINE_HEIGHT`,
  `MIDLINE_GLOW_BLUR`. New: `TABLE_EDGE`, `BRASS`, `BRASS_LINE_OPACITY`,
  `MIDLINE_OPACITY`, `MIDLINE_THICKNESS`; `MAT_EDGE` changed value.
