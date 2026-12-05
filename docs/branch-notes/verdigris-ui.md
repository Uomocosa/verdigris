# verdigris-ui

## 2026-12-04

### Agreed with the user
- Job A of the Arena-faithful UI brief: procedural playmat with vignette and red seam, centred avatars/life plates, fanned opponent hand, side-edge piles with round count badges, compact phase strip and one glowing primary button (landscape and portrait). Local hand fan curve/hover and battlefield tile glow/shadows belong to jobs B and C and were left alone.

### Changed
- `1bddbc45` Arena board backdrop, seat layout, piles and action bar (Job A).

### Touched outside the home area
- None; all edits are under `crates/ui/` apart from this branch note.

### Heads-up for other branches
- `views::ClickHandler` is now `Rc<dyn Fn…>` rather than `Box<dyn Fn…>` so one action handler can back both the primary and secondary button; handler construction sites use `Rc::new`.
- `ActionBar` has a new `has_priority` field; `views::PlayerArea::life_badge` was replaced by `avatar` and `opponent_seat`.
- New palette constants live in `crates/ui/src/constants.rs` and `crates/ui/src/views/__basic__/constants.rs`; gpui `rgba()` takes `RRGGBBAA`, not ARGB.
- `LANDSCAPE_PILE_HEIGHT`/`PORTRAIT_PILE_HEIGHT` are now 70px; `rows_available_height` opponent expectation updated from 220 to 262.
- `views/HandFan::render` no longer draws the "Hand (N)" label; job B should keep it removed when changing the fan curve.

## 2026-12-04

### Agreed with the user
- Job B of the Arena-faithful UI brief: local hand is a curved fan (190px cards, -12°..+12° rotation requested, 30px parabolic end sag, 55% stride, bottom 35% clipped), hovered card lifts 120px/scales 1.25/spreads neighbours 24px and 12px with 150ms-in/120ms-out springs, local avatar centred 6px above the fan's visible top edge, playable cyan ACTIONABLE_GLOW box-shadow, slider restyled as a plate, "Hand (N)" stays removed.
- Rotation was dropped by the brief's own fallback: gpui 0.2.2 (zed rev 9fa23a0) exposes `Transformation::rotate` only on `Svg` (`gpui/src/elements/svg.rs:279`, setter at `:69`); `Div`/`Styled` have no rotate/scale/transform API. Arc + overlap carry the fan shape.

### Changed
- `d4c19b1c` Curved hand fan, hover motion and local avatar placement (Job B). Fast gate green; `just test` 1583 passed / 23 skipped; hand_fan and board_view previews regenerated and reviewed.

### Touched outside the home area
- None; all source edits are under `crates/ui/`. This branch note and the local report under `.local-run/orchestrator/2026-12-04-ui-arena-look/report-Job-B.md` are the only other files written (report is gitignored).

### Heads-up for other branches
- `views::PLAYABLE_GLOW` was removed (no users left); use `views::ACTIONABLE_GLOW` with `CARD_GLOW_BLUR`/`CARD_GLOW_SPREAD` box-shadows instead.
- New `pub(crate)` delegates: `CardView::actionable_shadows`, `HandFan::fan_card`, `PlayerArea::local_insets`; bodies live in `mtds/card_view/actionable_shadows.rs`, `mtds/hand_fan/fan_card.rs`, `mtds/player_area/local_insets.rs`.
- `HAND_CARD_HEIGHT` is now 190px and also feeds `PILE_CARD_HEIGHT`; `HAND_FAN_EDGE_DROP` is 30px, `HAND_FAN_HOVER_LIFT` is 120px. `rows_available_height` local expectation changed 152→114 for the taller fan block.
- `hand_fan_hover` preview timeline is 60 frames @ 30fps; `PreviewPointer::fan_point` now includes an exit segment after frame 30 so the hover return is visible.

## 2026-12-04

### Agreed with the user
- Job C of the Arena-faithful UI brief: lit playmat with a strong vignette and soft warm highlights, 3px red midline with a 40px fading glow and 15% end fades, 24px seam clearance for battlefield rows, 110x100 tiles with black frames/name strips/P-T plates/cyan attack glow, humanised phase step names, and the big right-side inspect panel (already present from Job A). Rotation was kept out per job B's gpui finding; the tap animation stays as-is at 70% brightness.

### Changed
- `76c3500e` Arena battlefield tiles, mat polish and phase labels (Job C). Fast gate green; `just test` 1589 passed / 23 skipped; board_view and card_view previews regenerated and reviewed.

### Touched outside the home area
- None; all source edits are under `crates/ui/`. This branch note and the local report under `.local-run/orchestrator/2026-12-04-ui-arena-look/report-Job-C.md` are the only other files written (report is gitignored).

### Heads-up for other branches
- `BoardView::midline` now takes `(width, height)`; callers must pass both (`crates/ui/src/board_view.rs`, `crates/ui/mtds/board_view/render.rs`).
- New names: `layout::BATTLEFIELD_SEAM_GAP`, `constants::MAT_HIGHLIGHT`, `BoardView::step_label` (body in `mtds/board_view/step_label.rs`). `views` no longer re-exports `FIELD_ART_WIDTH`/`FIELD_ART_HEIGHT` (no external users).
- `CardSnapshot.playable` on a battlefield card now means "this creature can attack this turn" (`DeclareAttackers`, active player has priority, untapped, has P/T) rather than "click has an action"; hand cards are unchanged.
- Preferred battlefield tiles are 110x100 (were 104x96); `CARD_BORDER` is true black (gpui `rgb()` reads `0x00RRGGBB`, not `RRGGBBAA`), `FIELD_TILE_RADIUS` is 8, `TAPPED_CARD_OPACITY` is 0.70. Three `tile_scale` rstest expectations changed with the new preferred size; no test was weakened.

## 2026-12-04

### Agreed with the user
- Job D of the Arena-faithful UI brief: at 1280x800 with few permanents landscape tiles render 1.0–1.3x of 110x100 (measured 132x120 = 1.2x with 2 creatures + 1 land group per side), shrinking when the row's slots or rows need it; 12px horizontal tile gap, 16px row gap and the 24px seam clearance from job C kept. The seam's 15% end fades must be smooth — gpui 0.2.2's `linear_gradient` was confirmed in its source and used for the bright core, with 24 opacity strips per end for the dim glow.

### Changed
- `5eeb3d61` Grow battlefield tiles and smooth the seam fade (Job D). Fast gate green; `just test` 1592 passed / 23 skipped; board_view previews regenerated and all four requested captures reviewed.

### Touched outside the home area
- None; all source edits are under `crates/ui/`. This branch note and the local report under `.local-run/orchestrator/2026-12-04-ui-arena-look/report-Job-D.md` are the only other files written (report is gitignored).

### Heads-up for other branches
- New flat layout names: `layout::LANDSCAPE_MAX_TILE_SCALE = 1.2`, `layout::FIELD_TILE_GAP = 12`, `layout::FIELD_ROW_GAP = 16`; portrait still caps at `MAX_TILE_SCALE = 1.5`. `tile_scale` now subtracts those gaps from its width/height budgets before dividing.
- `rows_available_height` for the local half is 262px at 1280x800 (was 114): it no longer reserves the whole hand-fan block, only the pile strip plus a 26px slider when the hand exceeds `hand_visible_max`. Its `test_usage` expectations changed 114→262 by design.
- At 1.2x the local lands row overlaps the centred local avatar in landscape; moving the avatar or shrinking the fan block is a follow-up, not part of this job. Portrait is unaffected. A single permanent still renders 110px because an empty half pins the shared scale to 1.0.

## 2026-12-04

### Agreed with the user
- Job E of the Arena-faithful UI brief: the local battlefield must not overlap the local avatar. The battlefield's available height ends 16px above the avatar's top edge (mirrored: begins 16px below the opponent's life-plate bottom), the tile scale follows from that height (landscape still capped at 1.2x, shrink if needed), portrait uses the same rule, and a single permanent uses the larger scale when the other half is empty. Acceptance: fast gate and `just test` green, all previews regenerated and reviewed, commit and push.

### Changed
- `45ad2fc1` Keep battlefield rows clear of the avatar and grow single permanents (Job E). Fast gate green; `just test` 1593 passed / 23 skipped; all previews regenerated with Telegram disabled and the eight requested landscape/portrait captures plus the hover MP4 reviewed.

### Touched outside the home area
- None; all source edits are under `crates/ui/`. This branch note and the local report under `.local-run/orchestrator/2026-12-04-ui-arena-look/report-Job-E.md` are the only other files written (report is gitignored).

### Heads-up for other branches
- New flat `views` constants: `AVATAR_FIELD_CLEARANCE = 16`, `OPPONENT_SEAT_TOP = 8`; `OPPONENT_SEAT_TOP` now backs the opponent seat's absolute top inset in `render_once_render`, replacing a bare 8.0.
- `rows_available_height` no longer reserves the pile strip/slider block: it computes the row region from the 24px seam gap to the avatar clearance (150.5 local / 272 opponent at 1280x800; 390.5 / 512 at 800x1280). Its `test_usage` expectations changed 262→150.5 and 262→272 by design.
- `tile_scale(0, 0, …)` now returns the orientation cap (1.2 landscape / 1.5 portrait) instead of 1.0, so an empty half no longer pins a single permanent to the preferred size. The `tile_scale` empty-case expectation changed 1.0→1.2 by design.
- The local `PlayerArea` flex container lost its 4px `.gap`: the effective row gap is now the documented 16px, so two rows consume exactly the height `tile_scale` budgets. Portrait rows moved up 4px; avatar and hand fan positions are unchanged.

## 2026-12-04

### Agreed with the user
- Job F of the Arena-faithful UI brief: `CardSnapshot` carries the printed card data (mana pips, type line, rules text, colours, printed P/T, counters) so jobs G/H can draw a card frame from data with no visual change yet. `ManaPip::from_cost` emits X, Generic(n), W/U/B/R/G in printed order, with Phyrexian(c) replacing one coloured pip. Rules text comes from bundled `<snake_name>.oracle.txt` (one line per paragraph, missing file → empty). Red-first acceptance: Grizzly Bears in hand must have `[Generic(1), Colored(Green)]`, `Creature — Bear`, base P/T 2/2 and no counters.

### Changed
- `7a7681d4` Printed card data on `CardSnapshot` (Job F). `just fmt`, `just clippy`, `just lint` green; `just test` 1597 passed / 23 skipped. No previews regenerated.

### Touched outside the home area
- None; all source and asset edits are under `crates/ui/`. This branch note and the local report under `.local-run/orchestrator/2026-12-04-ui-arena-look/report-F.md` are the only other files written (report is gitignored).

### Heads-up for other branches
- `CardSnapshot` has six new public fields: `mana_cost: Vec<ManaPip>`, `type_line: String`, `rules_text: Vec<String>`, `colors: Vec<cards::Color>`, `base_power_toughness: Option<PowerToughness>` and `counters: Vec<CounterSnapshot>`. All are re-exported from the crate root. Any literal `CardSnapshot` construction outside `from_zone` must set them (the only current one is in `mtds/board_layout/rows.rs` tests).
- `ManaPip` lives in `src/snapshot/mana_pip.rs`, not `__basic__/enums.rs`, because it owns `from_cost` and LELE020 keeps types with impls in their own file. `brief-F2.md` plans to replace it with vocabulary `ManaSymbol` later.
- The engine's Grizzly Bears fixture has no Bear subtype (`crates/vocabulary/src/testing/cards/grizzly_bears.rs:4`), and `SubtypeId` values are CR IDs (`205.3i/forest`). The UI therefore bundles `assets/cards/type_lines.txt` (`<snake_name>=Printed — Line`) and falls back to formatting `CardDefinition.type_line` for other cards. No vocabulary/parser files were edited.
- Counter labels are UI-side: `CounterId` values are CR IDs (`122.1a/plus-one-plus-one`); `CardSnapshot::counter_label` prints `+1/+1`, `-1/-1`, `Poison`. Counters are read read-only from `verdigris_rule_engine::counters::Counters` on the live card entity and sorted by label.
- `assets/cards/forest.oracle.txt` holds exactly `({T}: Add {G}.)`; `grizzly_bears.oracle.txt` is empty (vanilla). More cards need their own oracle files to show rules text.

## 2026-12-04

### Agreed with the user
- Job F2: mana symbol types live in vocabulary, not the UI. Full CR 107 `ManaSymbol` variants plus a `Symbol`/`LoyaltyCost`/`NotManaSymbol` family, `Cost::printed_symbols`, `Display for TypeLine`, a real Bear subtype for Grizzly Bears, and a definition-backed `CardSnapshot` with a test/preview-only `PreviewCard` builder. Previews must be byte-identical. Red-first work from Job F was reused; the F2 checkpoint (parts 1–7) was committed green before parts 8–9.

### Changed
- `70b9e58c` CR 107 mana symbols, Symbol, printed_symbols, TypeLine Display, Bear subtype and UI switch to vocabulary symbols. Fast gate green; `just test` 1598 passed / 23 skipped.
- `ab6d3dfc` Definition-backed `CardSnapshot` and `PreviewCard` builder (parts 8–9). Fast gate green; `just test` 1603 passed / 23 skipped; one `just previews board_view` run produced 16 byte-identical files, all visually inspected.

### Touched outside the home area
- `crates/vocabulary/src/**` and `crates/vocabulary/mtds/**` (new term types, `Cost::printed_symbols`, `Display for TypeLine`, `BEAR` constant, real Grizzly Bears fixture).
- `crates/parser/mtds/oracle_card/card_shell.rs` — added `("Bear", BEAR)` to `KNOWN_SUBTYPES` so the Scryfall `Creature — Bear` line still parses to the fixture.
- `crates/rule-engine/src/cards/mana_pool.rs` — exhaustive `ManaSymbol::plus` match extended with the new variants.
- `crates/vocabulary/Cargo.toml` + `Cargo.lock` — added `thiserror.workspace = true` for `NotManaSymbol`.
- This branch note and `.local-run/orchestrator/2026-12-04-ui-arena-look/report-Job-F2.md` (gitignored) are the only other files written.

### Heads-up for other branches
- `ManaSymbol` now has `Variable(VariableName::{X,Y,Z})`, `Snow`, `Hybrid`, `TwoHybrid`, `ColorlessHybrid`, `Phyrexian`, `PhyrexianHybrid`, `Half(Option<Color>)` and `Infinity`. `Symbol`, `LoyaltyCost`, `NotManaSymbol` and `VariableName` are exported from `terms`/`prelude`.
- Engine gaps from the exhaustive-match fix: `Cost::plus` maps `Variable(_)` to `with_variable()` and `Phyrexian(c)` to `with_phyrexian(c)`; Snow/Hybrid/TwoHybrid/ColorlessHybrid/PhyrexianHybrid/Half/Infinity are ignored (return `self`) in both `Cost::plus` and `ManaPool::plus`. Y/Z lose their name to `Cost.variable`. The parser still rejects those symbol strings as header errors. No panic, no `unreachable!` was added.
- `logic::TypeLine` now implements Display (`Creature — Bear`, `Basic Land — Forest`) by decoding subtype IDs after `/` and capitalising hyphen-separated words; a multiword ID with literal spaces would need a data table.
- `CardSnapshot` is now `entity + definition + current_power_toughness + counters::Counters + visibility + private tapped/playable`; fields `name`, `is_land`, `power_toughness`, `mana_cost`, `type_line`, `colors`, `counters` are gone — callers use `name()`, `is_land()`, `power_toughness()`, `mana_cost()`, `type_line()`, `colors()`, `counter_labels()`. Only `CardSnapshot::from_engine` writes the two private flags; use `crate::testing::PreviewCard` in tests/previews.
- `power_toughness()` returns current-or-printed; `printed_power_toughness()`/`is_buffed()`/`is_weakened()` are new. `CounterSnapshot` remains in `snapshot/__basic__/structs.rs` and is produced by `counter_labels()` from CR counter IDs.
- `LoyaltyCost` is colocated in `terms/symbol.rs` (LELE048 companion rule); `NotManaSymbol` has a second user via `impl TryFrom<Symbol> for Cost` so the linter allows its own file. `terms/` is a `no_tests` folder, so term behaviour is tested in `logic/cost.rs`.
- The UI no longer bundles `type_lines.txt`; `assets/cards/SOURCE.txt` documents only the images and oracle files.

## 2026-12-04

### Agreed with the user
- Job G of the Arena-faithful brief: hand cards are drawn from `CardSnapshot` data (only the art is an image), with flat files under `crates/ui/src/cards/` and delegate bodies paired in `mtds/`. The hand fan keeps its cyan glow, sizes, hover, curve and springs; inspect panel and battlefield stay unchanged (job H). Preview fixture card for the icon exercise is a fixture-only **Symbol Test**, named in the report.

### Changed
- `570a9c95` Data-drawn `CardFrame`, `NameBar`, `ManaSymbolIcon`, `TypeBar`, `TextBox`, `PtBox` and `HandCard`; hand fan uses `HandCard` for face-up cards. `just fmt`, `just clippy`, `just lint` green; `just test` 1615 passed / 24 skipped. `just previews hand` and `just previews board_view` passed with Telegram disabled; all new previews were read. Full report: `.local-run/orchestrator/2026-12-04-ui-arena-look/report-G.md` (gitignored).

### Touched outside the home area
- None; every source and asset edit is under `crates/ui/`. This branch note and the gitignored report are the only other files written.

### Heads-up for other branches
- New UI-only domain `crates/ui/src/cards/` re-exports `CardFrame`, `NameBar`, `ManaSymbolIcon`, `TypeBar`, `TextBox`, `PtBox`, `HandCard` and `PrintedSymbol`; `HandCard` takes `mana_symbols: Vec<cards::ManaSymbol>` separately so previews can show hybrid symbols that `Cost` cannot store.
- Linter shape: `#[atomic_delegates]` bodies must live at `crates/ui/mtds/<type>/<method>.rs` (not `mtds/cards/...`), simple `match`/`if` bodies are inlined in the type file, and `PrintedSymbol` lives in `cards/__basic__/enums.rs` (LELE001/014/020). `PrintedSymbol` mirrors the needed part of vocabulary `terms::Symbol` because the UI cannot import that type without a new workspace dependency and a `lele.toml` change.
- `PreviewCard::with_current_power_toughness(power, toughness)` is additive and is how the buffed preview gets blue P/T from `is_buffed()`.
- `HandFan::spread_for(fan_index, hovered_slot)` is a new `pub(crate)` method used by the fan card delegate; hover spread values are unchanged.
- Fixture-only `crates/ui/assets/cards/symbol_test.oracle.txt` is documented in `SOURCE.txt`; rules text is still bundled per card, not generated by the engine.

## 2026-12-04

### Agreed with the user
- Job G2 fix round from the orchestrator review: in the enlarged buffed preview the P/T box hung outside the frame with a low-contrast number, and in the resting hand fan the right side of each card (mana symbols) was covered by the next card. Decided: P/T sits inside the frame's bottom-right, above the rim; the hand fan only adds a floating dark cost plate at each card's top-left, keeping the in-bar symbols for hover/inspect.

### Changed
- `9260d7dd` P/T box inset inside the frame with parchment fill, black rim, dark-blue buffed / red weakened bold text; new fan-only `CostPlate` with the card's mana icons. `just fmt`, `just clippy`, `just lint` green; `just test` 1616 passed / 24 skipped. Re-rendered `just previews hand` and `just previews board_view` with Telegram disabled and read the acceptance PNGs plus extracted hover frames. Report: `.local-run/orchestrator/2026-12-04-ui-arena-look/report-G2.md` (gitignored).

### Touched outside the home area
- None; every source edit is under `crates/ui/`. This branch note and the gitignored report are the only other files written.

### Heads-up for other branches
- New UI-only type `cards::CostPlate` (`crates/ui/src/cards/cost_plate.rs`, body at `crates/ui/mtds/cost_plate/element.rs`) is used ONLY by `HandFan` through the new `HandFan::scaled_card_face` delegate; standalone `HandCard` previews and the inspect panel keep only the in-bar mana symbols.
- `BUFFED_TEXT` is now `0x1f6fd1` and `WEAKENED_TEXT` `0xc0392b`; `PT_TEXT_RATIO` is 0.08, `PT_RADIUS_RATIO` 0.03, `PT_BOTTOM_INSET_RATIO` 0.02. `PT_OVERHANG_RATIO` and the unused `PARCHMENT_FLAT` constant were removed.
- The P/T box is a sibling of the frame inside `HandCard`'s tile (painted after it), so the frame rim stays continuous underneath. Cost plates are appended after the card in the fan stack so they remain visible over overlapping neighbours; lands get none because `mana_cost()` is empty.

## 2026-12-04

### Agreed with the user
- Job H of the Arena-faithful brief: battlefield permanents are drawn from `CardSnapshot` data on a black rounded tile (cream name bar with the name only, big art, bottom-right P/T box, counter badge), using the current layout tile size and the existing cyan attack glow, tap spring and land-group `xN` badge. Inspect shows a 300px data-drawn `HandCard` with the orange rim; a 120px `StackCard` view and preview were added even though no stack zone is on screen yet. Numbers use bold Inter (Cinzel's variable bold face is not selected by gpui); hand-fan cost icons grow to 0.11W. `CardView`/`CardFace` and their bodies are removed except the pile/card-back image path.

### Changed
- `2f1b7570` New `cards::BattlefieldCard`, `cards::InspectCard` and `cards::StackCard` (flat files, bodies in `mtds/`), generalized `CardFrame`/`NameBar`/`PtBox` metrics, moved the glow helper to `CardFrame::actionable_shadows`, and removed `CardView`/`CardFace`, their `mtds/`, the two obsolete preview fixtures and the now-unused view constants. Fast gate green; `just test` 1616 passed / 26 skipped. Three Telegram-disabled preview runs (narrow `battlefield_card`, narrow `inspect_card|stack_card`, then full `just previews` 22/22) all passed; every acceptance PNG and the tap MP4 frames were read. Full report: `.local-run/orchestrator/2026-12-04-ui-arena-look/report-H.md` (gitignored).

### Touched outside the home area
- None; every source edit is under `crates/ui/`. This branch note and the gitignored report are the only other files written.

### Heads-up for other branches
- New UI-only types `cards::BattlefieldCard { card, width, height, on_click }`, `cards::InspectCard { card, width }` and `cards::StackCard { card, width }`; bodies live in `crates/ui/mtds/{battlefield_card,inspect_card,stack_card}/render_once_render.rs`. `StackCard` and `STACK_CARD_WIDTH` are re-exported from `lib.rs` only because there is no on-screen stack zone yet and clippy denies unconstructed private types.
- `CardFrame`, `NameBar` and `PtBox` now take explicit `height`/`corner_radius`/`padding`/`rim_width`, `height`/`text_size` and `corner_radius`/`border_width`/`bottom_inset`/`right_inset` instead of deriving everything from one card width; hand-card call sites pass the same values as before, battlefield passes `T/110`-scaled ones.
- `views::CardView`, `views::CardFace`, the crate-root `pub use views::CardFace`, `mtds/card_view/*` and fixtures `card_view_for_preview`/`animated_card_view_for_preview` are gone. `BoardView::inspect_panel` is now an inline two-statement method in `src/board_view.rs` (the linter rejects a one-line delegate). Card backs/pile underlayers still use `CountStack::back_layer` (`crates/ui/src/views/count_stack.rs:42`) with `assets/cards/card_back.jpg`.
- `views` no longer re-exports `PILE_CARD_HEIGHT`, `FIELD_TITLE_HEIGHT`, `LAND_TINT`, `CREATURE_TINT` or `INSPECT_CARD_HEIGHT` (their only users were `CardView`); the height constants now live in `cards::INSPECT_CARD_WIDTH = 300` and `cards::STACK_CARD_WIDTH = 120`.
- The tap MP4 preview moved from `card_view_tap__untapped_to_tapped` to `battlefield_card_tap__untapped_to_tapped` (scene `battlefield_card_tap`); the spring key, 70% brightness and 45% art darkening are unchanged.

## 2026-12-04

### Agreed with the user
- Job I of the Arena-faithful UI brief: the phase plate (turn/step text plus cyan priority dot) moves from bottom-right, where it overlapped the full hand, to the left end of the red midline seam. Its left edge is 16px from the window's left, its centre y is the seam y, the plate style/text/dot are unchanged, it paints above the seam glow, and portrait uses the same rule. The pending-choice prompt stays where it is.

### Changed
- `a9b39ca0` Phase plate moved to the seam's left end as a root-level gpui element; prompt/toast/action bar keep the bottom-right cluster. `just fmt`, `just clippy`, `just lint` green; `just test` 1616 passed / 26 skipped. `TELEGRAM_BOT_TOKEN= TELEGRAM_CHAT_ID= just previews board_view` passed; every landscape/portrait PNG plus the extracted hover MP4 frames was read, and the plate was measured at x=17, centre y=399 (landscape 1280x800) and centre y=639 (portrait 800x1280).

### Touched outside the home area
- None; all source edits are under `crates/ui/`. This branch note and the gitignored report under `.local-run/orchestrator/2026-12-04-ui-arena-look/report-I.md` are the only other files written.

### Heads-up for other branches
- `BoardView::phase_bar` now takes `viewport_height: f32` and returns `Vec<gpui::AnyElement>` (seam plate first, status bar second); `render.rs` inserts both with `.children(...)` after `midline`, so the plate paints above the seam glow.
- gpui 0.2.2 positions `.absolute()` children against their immediate parent even when that parent is a zero-size flex wrapper; nesting the plate in a wrapper made it invisible. Root-level absolute children are required for seam-relative placement.
- With Telegram disabled and no prior baseline, the preview pipeline stashes fresh captures under `crates/ui/ui_preview/_unsent/` instead of overwriting the delivered PNGs; the reviewed acceptance images were copied from there to `crates/ui/ui_preview/*.png`.


## 2026-12-04

### Agreed with the user
- Job J of the Arena-faithful UI brief: the local avatar moves out of the column above the hand to the window's bottom-left, beside the fan; its bottom is 12px above the window bottom and its nominal centre is 24px left of the leftmost visible card's left edge, raised when needed so it never overlaps the hand, the piles or a hovered card's lift path. The local battlefield ends 16px above the hand fan's visible top (not above the avatar), so two landscape rows must render at least 110px-wide tiles. The opponent avatar stays top-centre, portrait follows the same rule, and floating hand cost plates move above the card frame so they no longer cover the name start.

### Changed
- `5a1f4825` Local avatar beside the hand, fan-relative field clearance and cost plates above the frame (Job J). `just fmt`, `just clippy`, `just lint` green; `just test` 1617 passed / 26 skipped. One narrow `TELEGRAM_BOT_TOKEN= TELEGRAM_CHAT_ID= just previews board_view` and the final full `TELEGRAM_BOT_TOKEN= TELEGRAM_CHAT_ID= just previews` (22/22) passed; all requested landscape/portrait PNGs plus both hover-sweep MP4 frame sets were read. Measured: avatar circle x=213-284, top y=716 with an 8-card hand at 1280x800 (x=86-157, top y=1196 in portrait); landscape tiles 121px wide (74px before), portrait 165px; plates fully above the frames with the name starts visible. Full report: `.local-run/orchestrator/2026-12-04-ui-arena-look/report-J.md` (gitignored).

### Touched outside the home area
- None; all source edits are under `crates/ui/`. This branch note and the gitignored report are the only other files written.

### Heads-up for other branches
- New flat `views` constants: `AVATAR_BOTTOM_INSET = 12`, `AVATAR_FAN_CENTRE_OFFSET = 24` (nominal, raised to clear the hover path), `AVATAR_SIDE_CLEARANCE = 8`. `AVATAR_HAND_GAP` and `cards::COST_PLATE_OVERLAP` are gone; `cards::COST_PLATE_ABOVE_GAP = 2` replaces the overlap.
- `PlayerArea::local_insets` now returns `(pile_bottom, fan_drop)`; new `PlayerArea::local_avatar_insets(layout, viewport_width) -> (avatar_left, fan_shift)` with its body in `mtds/player_area/local_avatar_insets.rs`. `PlayerArea::rows_available_height` no longer takes `layout`: callers pass only `viewport_height`.
- `rows_available_height` local expectations changed 150.5→236.5 (1280x800) and 390.5→476.5 (portrait), still with `AVATAR_FIELD_CLEARANCE = 16`; opponent is unchanged at 272/512. Two landscape rows now scale to 1.1025 (121px tiles) instead of 0.6725 (74px).
- Cost plates stay inside each fan card's animated stack so they lift and scale with the card. At the previewed 1-2 pip costs no later card paints over a plate, so no separate top layer was added; a card with many pips may still lose its rightmost pip under the next card (G2 open question).


## 2026-12-04

### Agreed with the user
- Job K of the Arena-faithful UI brief: `Cost::plus` must not silently drop a mana symbol it cannot represent (CR 107.4, 202). Decided design: `Cost::plus(ManaSymbol) -> Result<Self, UnsupportedManaSymbol>`, represented symbols keep their exact old behaviour, `TryFrom<Symbol>` gets a two-variant enum error, the parser propagates to its existing `ParseError::Header`, and the `cost!` macro stays restricted to its supported token set so an unsupported symbol is a compile error. The `{C}` → `generic` mapping was check-and-report only; no code change.

### Changed
- `a77456c9` `Cost::plus` rejects Snow/Hybrid/TwoHybrid/ColorlessHybrid/PhyrexianHybrid/Half/Infinity with a typed error; macro and call sites adapted. Red first (existing `cost.rs` test made to fail on `is_err()`), then green. `just fmt`, `just clippy`, `just lint` green; `just test` 1617 passed / 26 skipped. Full report: `.local-run/orchestrator/2026-12-04-ui-arena-look/report-K.md` (gitignored).

### Touched outside the home area
- `crates/vocabulary/**` (shared bottom layer; small additive API change, listed above), `crates/parser/mtds/oracle_card/parsed_cost.rs` and one test call site in `crates/ui/mtds/board_layout/rows.rs`. No `lele.toml`, `clippy.toml`, justfile or hook was changed.

### Heads-up for other branches
- `Cost::plus` now returns `Result<Self, terms::UnsupportedManaSymbol>` instead of `Self`; every direct caller must handle the error. `impl TryFrom<Symbol> for Cost` now fails with `logic::CostFromSymbolError` (`NotManaSymbol` or `UnsupportedManaSymbol`), so callers that matched the old `terms::NotManaSymbol` error must be updated.
- `terms::UnsupportedManaSymbol` is a new error newtype carrying the rejected `ManaSymbol` (`#[error("unsupported mana symbol: {0:?}")]`); `logic::CostFromSymbolError` is its colocated companion in `cost.rs`. Both are re-exported from `terms/mod.rs`, `logic/mod.rs` and the vocabulary prelude.
- The `cost!` macro still yields a `Cost`, not a `Result`, for its closed token set (W/U/B/R/G/C/numeric literal, X), but its expansion no longer calls `Cost::plus`: it folds direct field updates at `crates/vocabulary/src/card_text/macros.rs:34-59`. Any future change to `Cost`'s fields or pip semantics must update those arms. `cost![W/U]`, `cost![Snow]`, etc. are compile errors ("no rules expected `/`"), not runtime errors.
- `ManaPool::plus` was deliberately left unchanged (it still ignores unrepresentable symbols); payment and `ManaPool` belong to `verdigris-rule-engine`.
- Open CR gap (report only): `cost.rs:69-72` still maps `ManaSymbol::Colorless` (`{C}`) into `generic`, so `{C}` can be paid with any colour through `mtds/mana_pool/pay.rs:17-44`. CR 107.4c (`docs/MagicCompRules-20250919.txt:499`) says `{C}` is payable only with one colorless mana, while CR 107.4b (`:497`) and the glossary (`:7826`) reserve "any type" for numerical/variable symbols. Proposed fix for `verdigris-rule-engine` (payment owner): add a distinct `colorless: u32` field to `Cost`, map `Colorless` to it, require `pool.colorless >= cost.colorless` and spend it first in `pay`, and update the `cost!` macro's `C` arm. Coordinate with the parser (`parsed_cost.rs` already reads `C` as `Colorless`) and UI printed-symbol rendering.


## 2026-12-04

### Agreed with the user
- Job A of the card-tilt brief: `cards::TiltedImage` rotates a card's `__normal.jpg` scan on the CPU because gpui `9fa23a0` can transform only SVGs. Decided shape: `{ path, degrees: f32, width, height }`, whole-degree cache, exact `imageops::rotate*` for 0/90/180/270 and premultiplied bilinear inverse mapping otherwise, transparent corners, layout box stays `width×height`. No fan or tap changes in this job.

### Changed
- `feat(ui): add TiltedImage CPU card rotation and known-limitations doc` (this commit). `just fmt`, `just check-crate verdigris-ui`, `just t tilted_image` (12/12), full crate nextest (197/197), and one `just previews tilted_image` run all green; five PNGs read and described. Full report: `.local-run/orchestrator/2026-12-04-card-tilt/report-A.md` (gitignored).
- `fix(ui): rotate card scans at display size and mask scan corners` (A2 review fix, this commit). Decode+mask cached per scan, downscale cached per display size, frame cached per (path, whole degree, width, height); rounded-rectangle alpha mask removes the scan's square-corner specks. Debug 45° at 292×408: decode ≈23 ms once, resize ≈8 ms once, rotate ≈19 ms per new angle (was 283 ms). `just fmt`, `just check-crate verdigris-ui`, `just t tilted_image` (29/29) green; one preview run, all five PNGs and zoomed corners read.

### Touched outside the home area
- Root `Cargo.toml` `[workspace.dependencies]` gained pinned `image = "=0.25.10"` (jpeg only) and `smallvec = "=1.16.6"`; `Cargo.lock` gained those two dependency lines for `verdigris-ui`. `docs/KNOWN_LIMITATIONS.md` is new, this branch note was appended, and the gitignored report is under `.local-run/`. No `lele.toml`, `clippy.toml`, justfile, prek.toml, hook or other repo was changed.
- Scope exception: `crates/ui/src/lib.rs:17` re-exports `TiltedImage` from the crate root; without it clippy's `dead_code` (denied) rejects the private-module type. It is an additive public path only.

### Heads-up for other branches
- New element: `crate::cards::TiltedImage { path, degrees, width, height }` (also `verdigris_ui::TiltedImage`). `rotated(&Path, i32)` normalises with `rem_euclid(360)` and caches one `Arc<RenderImage>` per `(path, whole degree)` in a thread local; callers pass whole degrees (`TiltedImage::whole_degrees` is crate-private for f32 callers).
- `rotated()` returns `None` when the scan is missing/unreadable and the element then renders an empty `width×height` div. A fan/tap caller must keep the live card when there is no `__normal.jpg` scan.
- The rotated picture overflows the unrotated layout box to its `ceil()` bounding box; the fan/tap caller must not clip the overflow. Positive `degrees` is clockwise on screen, negative counter-clockwise.
- Measured cold-cache 45° rotate of `grizzly_bears__normal.jpg`: 283 ms in a debug build (`cards::tilted_image::tests::rotating_grizzly_bears_scan_by_45_degrees` prints it). Cache is never evicted, so use whole degrees only.
- A2 API change: `TiltedImage::rotated` now takes `width_px: u32, height_px: u32`. Callers pass display pixels (`logical size × window.scale_factor()`, rounded); the render body does this itself, but jobs B/C must use the four-argument form if they call `rotated` directly. There are separate cached stages for decoded+masked scan, display-size downscale and rotated frame, so a new angle only pays the ≈19 ms rotate.
- `cards::RotatedFrameKey` is a public type alias (clippy shape) internal to the private `cards` module; it is not crate-root API. New crate-private delegates: `TiltedImage::{decoded_source, display_source, rounded_corner_coverage, fixed_point_index, blend_opaque, blend_premultiplied}`.

## 2026-12-04

### Agreed with the user
- Job B of the card-tilt brief: resting hand-fan cards use their printed `<snake_name>__normal.jpg` scan rotated about its centre, linear from -12° at the left edge to +12° at the right edge with the centre card straight; a hovered card was first specified with today's live data-drawn face. The scan carries its own printed cost, so no floating `CostPlate` is drawn on a tilted card; opacity/brightness, lift, spread and slot springs stay unchanged. Rotation reuses Job A's `cards::TiltedImage`.
- B2 review decision: the hover style pop was too strong, so the fan keeps the same scan when hovered and only straightens it (with the live card's glow when playable). The live data-drawn face remains only for card backs and cards without a scan.

### Changed
- `feat(ui): tilt resting hand-fan cards like a held hand` (this commit). `just fmt`, `just check-crate verdigris-ui`, `just t hand_fan` (82/82) and one `TELEGRAM_BOT_TOKEN= TELEGRAM_CHAT_ID= just previews hand_fan` run (11/11) are green; full `just test` is 1657 passed / 27 skipped. The acceptance PNGs and eight frames extracted from each MP4 under `crates/ui/ui_preview/_unsent/` were read and described.
- `fix(ui): keep the hand-fan scan on hover and straighten it smoothly` (this commit). Orchestrator review finding: hover swapped scan → parchment live face and hover-leave popped back to a tilted scan. Fast gate, `just t hand_fan` (82/82) and one Telegram-disabled `just previews hand_fan` run (11/11) green; 14 hover-sweep frames spanning hover-enter and hover-leave read, hovered card straight/lifted/glowing scan with no pop. `docs/KNOWN_LIMITATIONS.md` Consequences bullet updated.

### Touched outside the home area
- None beyond the leash: `crates/ui/src/views/__basic__/constants.rs`, `crates/ui/src/views/mod.rs`, `crates/ui/src/views/hand_fan.rs` (shells), `crates/ui/mtds/hand_fan/**` (two new delegate bodies), and `crates/ui/mtds/mod.rs` via `just sync-methods`. This branch note and the gitignored report/captures under `.local-run/orchestrator/2026-12-04-card-tilt/` are the only other files written.

### Heads-up for other branches
- New flat constant `views::HAND_FAN_MAX_TILT_DEG = 12.0`, next to `HAND_FAN_EDGE_DROP`.
- New `pub(crate)` delegates: `HandFan::tilt_at(slot, visible)` (body `crates/ui/mtds/hand_fan/tilt_at.rs`) and `HandFan::fan_card_face(card, slot, spawn_from, page_visible, is_hovered, scale, on_click)` (body `crates/ui/mtds/hand_fan/fan_card_face.rs`). The face logic was extracted from `fan_card.rs` because inlining it took that body over clippy's 100-line limit; no `#[allow]` was added. It still runs inside the `hand-fan-scale` spring.
- A new keyed `("hand-fan-tilt", <entity bits>)` spring shares `FAN_SPRING` with `hand-fan-slot` and interpolates `tilt_at(spawn_from) → tilt_at(tilt_target)`, where the target is `0` while hovered and `tilt_at(slot, visible)` otherwise; because `tilt_at` is linear in the slot, the resting value equals `tilt_at(animated slot)` on every frame, so the scan rotates smoothly while spreading/drawing and straightens on hover. The same scan is kept on hover (no style pop); hovered cards get `cards::CardFrame::actionable_shadows` on the rounded face div, and only card backs / cards without a scan use the live `scaled_card_face`.
- Resting cards with a face-down `CardVisibility` or without a `__normal.jpg` scan keep the live `scaled_card_face` including its `CostPlate`, as before. New delegate call sites must pass `spawn_from` (the slot spring's `from`) for the tilt spring's start.


## 2026-12-04

### Agreed with the user
- Job D1 of the card-tilt brief: draw a battlefield tile on the CPU into an `RgbaImage` using the live tile's constants/colours, then rotate that picture with the existing `TiltedImage` core. Text is rasterised with `swash` from the bundled Cinzel/Inter TTFs; the fan keeps its `TiltedImage { path, .. }` API and scan behaviour. The tap wiring is a later job.

### Changed
- `feat(ui): draw battlefield tiles on the CPU for rotation` (this commit). New `cards::FieldTileFace` (from a `CardSnapshot`, cached draw), `cards::FieldTilePicture` (0°/40° element), `cards::TiltSource::{Scan, Picture}` and `cards::TiltSourceKey` (basic enum). `TiltedImage::rotated` now takes a `TiltSource`; the scan path and per-angle cache are unchanged. `just fmt`, `just check-crate verdigris-ui` and `just t 'cards::|mtds::'` green (drawing unit tests: size, transparent corners, dark name pixels, buffed counter text). Two `just previews battlefield_card` runs; four comparison PNGs and 5× crops were read. Cold draw at 242×220 px (121×110 at 2×) measured ≈28 ms in a debug build. 0° fidelity is still visibly off after one fix attempt (square name-bar corners, clipped name text, larger counter badge) — see the D1 report crops; hand back per the stop rule. Full report: `.local-run/orchestrator/2026-12-04-card-tilt/report-D1.md` (gitignored).

### Touched outside the home area
- Root `Cargo.toml` `[workspace.dependencies]` gained pinned `swash = "=0.2.10"`; `crates/ui/Cargo.toml` uses `swash.workspace = true`; `Cargo.lock` gained the dependency line for `verdigris-ui`. `crates/ui/src/lib.rs` re-exports `FieldTileFace` and `FieldTilePicture` (clippy `dead_code`). `docs/KNOWN_LIMITATIONS.md` gained the CPU-drawn-tile bullet; this branch note and the gitignored report/crops under `.local-run/` are the only other writes. No `lele.toml`, `clippy.toml`, justfile, prek.toml, hook or other repo changed.

### Heads-up for other branches
- `TiltedImage::rotated` now takes `&cards::TiltSource` instead of `&Path`; wrap a scan path as `TiltSource::Scan(path)`. `RotatedFrameKey` is now `(TiltSourceKey, whole degree, width_px, height_px)`; the fan's `TiltedImage { path, degrees, width, height }` construction is unchanged.
- `FieldTilePicture { face, degrees, width, height }` renders a cached drawn tile, rotated through the same core. `FieldTileFace::from(&CardSnapshot)` supplies the face; draw/cached_picture are keyed by the face's fields plus display pixels. The next job can swap this element in for the live tile during a tap.
- The CPU picture currently differs from the live tile: the name bar corners are square, the name text is clipped at the plate edge, and the counter badge is wider than the live badge. Do not wire it into tap until 0° fidelity is accepted.

## 2026-12-04

### Agreed with the user
- Orchestrator review of D1: replace the hand-rolled shape/text rasterisation with an SVG built from `FieldTileFace` and rendered by `resvg 0.49` / `usvg 0.49` / `tiny-skia 0.12`, using only the bundled Cinzel/Inter fonts via a cached `fontdb`. Keep the value type, cache, `TiltSource::Picture` and the fan untouched. Premultiplied tiny-skia bytes go straight to the rotation core because `blend_premultiplied` expects premultiplied input.

### Changed
- `fix(ui): draw battlefield tiles with resvg for faithful rotation` (this commit). Deleted `TileShape`, `TileText` and the five hand-drawn field-tile delegates plus the direct `swash` dependency; added `tile_svg`, `counter_svg`, `pt_svg`, `font_database`, `svg_options` and `measure_text` delegates. Layout mirrors `crates/ui/mtds/battlefield_card/render_once_render.rs:21-91`, including the corrected `inset = (FIELD_PADDING_PX + FIELD_RIM_PX) * scale` (D1 had used a 190-unit scale by mistake). `just fmt`, `just check-crate verdigris-ui` and `just t 'cards::|mtds::' --no-fail-fast` green (898/898). Two `just previews battlefield_card` runs; four PNGs and 5× crops read. Cold draw at 242×220 px measured ≈9.9 ms in a debug build (was ≈28 ms with swash). 0° now matches within ~1–2 px; the 40° picture is one intact rotated tile. Report section D1b: `.local-run/orchestrator/2026-12-04-card-tilt/report-D1.md`.

### Touched outside the home area
- Root `Cargo.toml` `[workspace.dependencies]` dropped `swash` and gained pinned `fontdb = "=0.24.0"`, `resvg = "=0.49.0"`, `tiny-skia = "=0.12.0"`, `usvg = "=0.49.0"`; `crates/ui/Cargo.toml` follows suit; `Cargo.lock` updated. `docs/KNOWN_LIMITATIONS.md` bullet updated, this branch note appended, report/crops under `.local-run/`. No `lele.toml`, `clippy.toml`, justfile, prek.toml, hook or other repo changed.

### Heads-up for other branches
- `FieldTileFace::draw` no longer uses swash; it parses the SVG with a fontdb containing only the two bundled TTFs and renders with `resvg::render` at `(width_px / 110, height_px / 100)`. The art is supplied through a custom `ImageHrefResolver` closure reading `face.art_path`; no filesystem-facing default resolver is needed. Keep `TiltSource::Picture` for the tap wiring.

## 2026-12-05

### Agreed with the user
- Job D2 of the card-tilt brief: a tapped battlefield tile turns smoothly clockwise from 0° to 40° with the existing critically damped spring and rests there; untapping turns it back. Live tile while `FieldTilePicture` would be at a whole 0°, drawn cached picture otherwise; box widens to the rotated bounding width, height fixed; slot uses `min_w` so neighbours shift; tapped land groups drop their upright underlayer rims; `TAPPED_ART_DARKEN`/`TAPPED_CARD_TILE_OFFSET` removed. Orchestrator review approved adding `field_tile_picture_ui_png_preview`, rejected `#[rustfmt::skip]` in favour of helper delegates, and confirmed row fitting is fine.

### Changed
- `feat(ui): turn tapped battlefield tiles to 40 degrees like Arena` (this commit). New constant `views::TAPPED_TILT_DEG = 40.0`; `BattlefieldCard::live_tile` (body `mtds/battlefield_card/live_tile.rs`) and `PlayerArea::field_group_tile` (body `mtds/player_area/field_group_tile.rs`) keep the two delegate bodies small; `field_tile_picture_ui_png_preview` satisfies LELEGPUI001. `just fmt`, `just check-crate verdigris-ui`, `just sync-methods` and `just t 'cards::|mtds::|views::' --no-fail-fast` (938/938) green. Two `just previews battlefield_card` runs (the last one after the refactor) and one `just previews board_view_ui_png` run; tapped PNG, 8 extracted MP4 frames and zoom crops read with no visual change after the delegate split. Full report: `.local-run/orchestrator/2026-12-04-card-tilt/report-D2.md` (gitignored).

### Touched outside the home area
- None: all source edits stay under `crates/ui/` (including the leash-extended `src/cards/field_tile_picture.rs` and `src/views/player_area.rs` shells); `docs/KNOWN_LIMITATIONS.md` and this branch note are the only other edits. The report and crops live under gitignored `.local-run/`. No `lele.toml`, `clippy.toml`, justfile, prek.toml, hook, Cargo files or other repo was changed.

### Heads-up for other branches
- New flat constant `views::TAPPED_TILT_DEG = 40.0`; `views::TAPPED_ART_DARKEN` and `views::TAPPED_CARD_TILE_OFFSET` are gone. The tap spring still lives in `mtds/battlefield_card/render_once_render.rs`, now with only the box/click/id, the spring and the live-vs-picture switch.
- New `pub(crate)` shells: `cards::BattlefieldCard::live_tile(card, width, height)` and `views::PlayerArea::field_group_tile(area, top, count, tile_width, tile_height, face)` (the latter is an associated fn; bodies in `mtds/battlefield_card/live_tile.rs` and `mtds/player_area/field_group_tile.rs`). `just sync-methods` regenerated both mtds indexes.
- `cards::FieldTilePicture` is now constructed from production code, so LELEGPUI001 required a `field_tile_picture_ui_png_preview` test in its defining file; keep that preview when touching the type. Its picture stays fully drawn (P/T, counters) and has no playable glow, as documented in `docs/KNOWN_LIMITATIONS.md`.
- Field slots use `min_w(FIELD_TILE_WIDTH * scale)` so a turned tile widens the row; a group whose top card is tapped has no underlayer rims and sizes its box to the rotated width. `tile_scale` and row fitting were not touched.

## 2026-12-05 (rotation clip fix)

### Changed
- `fix(ui): stop clipping the top and bottom corners of rotated pictures` (this commit). `crates/ui/mtds/tilted_image/bilinear_rotate.rs` per-row x-span for the sine axis had the `cos·oy` term with the wrong sign, so rows far from the centre skipped real pixels: every turned picture (tapped tiles, fan scans) lost its top-most and bottom-most corners. `forty_five_degrees_leaves_the_corners_transparent` now also asserts that a 110×100 picture at 40° keeps ≥ 109·99 opaque pixels (10020 before the fix, 10792 after). Full suite 1675/1675.

### Touched outside the home area
- None.

## 2026-12-05 (Scryfall symbol fallback)

### Agreed with the user
- Phase 1 of the MTG symbols plan: commit a fallback copy of every Scryfall card-symbol SVG, fetched by a manual Python 3 standard-library script. The peer-first/Scryfall-fallback image order and symbol rendering stay planned, not implemented here.
- Symbology requests use `User-Agent: verdigris/0.0.2` and 100 ms spacing between requests; commit and push were requested by the brief.

### Changed
- `chore(ui): commit Scryfall symbol SVGs as offline fallback` (this commit). Adds `scripts/fetch_symbols.py` and 84 SVGs plus `SOURCE.txt`/`symbols.json` under `crates/ui/assets/symbols/` (380K); updates `NOTICE.md` and `README.md`. Two script runs gave byte-identical files (SHA-256 over all 86); every SVG starts with `<svg`. Pre-commit fmt/clippy/lint and pre-push test/previews hooks ran.

### Touched outside the home area
- `scripts/fetch_symbols.py` (new), `NOTICE.md`, `README.md`, this branch note. New assets are all under `crates/ui/assets/symbols/`. No Rust source, Cargo files, `lele.toml`, `clippy.toml`, justfile, `prek.toml` or hook changed.

### Heads-up for other branches
- `crates/ui/assets/symbols/symbols.json` is the token map for rendering: a list of `{symbol, file, english}` from the symbology API. File names come from the API `symbol` field with braces stripped and `/`→`_` (`{2/W}`→`2_W.svg`, `{G/P}`→`G_P.svg`); other non-`[A-Za-z0-9_½∞-]` characters are hex-escaped (`u2009`).
- These SVGs are an offline fallback only; nothing loads them at runtime yet. Re-run the script by hand when the symbology changes — it overwrites existing SVGs but does not delete files for symbols removed upstream.

## 2026-12-05 (Scryfall symbol rendering)

### Agreed with the user
- Job B of the MTG symbols phase: every printed symbol (name-bar cost, inline rules-text mana symbols and {T}) draws the committed Scryfall SVG at the current diameter, with no layout shift and no ring; an unmapped symbol keeps the drawn circle, and unparsed text keeps its pill. No new dependency or config change.

### Changed
- `feat(ui): draw Scryfall mana and tap symbols with drawn fallback` (this commit). New pure `ManaSymbolIcon::svg_path` with a compile-time table of the 84 committed stems and reverse-order hybrid lookup; `ManaSymbolIcon::element` uses gpui `img(path)` at the same diameter; `TextBox::symbol_element` uses `T.svg` for the tap symbol; the old drawn circle is the fallback. 25 mapper tests pass; `just fmt`, `just check-crate verdigris-ui`, `just clippy`, `just lint` and `just test` (1700 passed / 28 skipped) green. `just previews hand_card` and `just previews inspect_card` passed (one run each); both symbol-test PNGs were read and show the official art. Full report: `.local-run/orchestrator/2026-12-05-mtg-symbols/report-B.md` (gitignored).

### Touched outside the home area
- None. All source edits are under `crates/ui/`; this branch note and the gitignored report are the only other files written. `ui_preview/` is gitignored and its 10 fresh hand-card/inspect-card PNGs were copied from `_unsent/` so the acceptance paths show the new art.

### Heads-up for other branches
- `cards::SYMBOL_ASSET_DIR` is the shared path prefix for `crates/ui/assets/symbols/`; the mapper lives at `mtds/mana_symbol_icon/svg_path.rs` and returns `None` for stems not in the committed set (e.g. `Generic(21)`, `Half(Some(Blue|Black|Green))` — only `HW.svg`/`HR.svg` exist). Those keep the drawn circle.
- `VariableName` is not re-exported by `verdigris-rule-engine` and `verdigris-ui` has no direct `vocabulary` dependency, so the mapper reads X/Y/Z from the derived `Debug` of the variable. If `VariableName` gains a text accessor, switch to it.
- Cards get no visual border around the SVG: Scryfall art supplies its own circle. Any future symbol source must keep the same square viewBox or the fixed diameter will letterbox.

## 2026-12-05 (printed-card symbol shadow)

### Agreed with the user
- Orchestrator review fix B2: every SVG symbol drawn via `img()` gets one shared printed-card drop-shadow helper: a relative wrapper at the symbol diameter, an absolute `cards::INK` circle at left `-0.06·d` / top `+0.06·d`, and the image on top at `(0,0)`. Drawn fallback and all sizes unchanged. Commit, branch note and push requested.

### Changed
- `fix(ui): add printed-card drop shadow behind symbols` (this commit). New `ManaSymbolIcon::svg_with_shadow(&Path, f32)` atomic delegate with its body in `crates/ui/mtds/mana_symbol_icon/svg_with_shadow.rs`; both SVG call sites (`mtds/mana_symbol_icon/element.rs:12`, `src/cards/text_box.rs:36` for `{T}`) now use it. `just sync-methods` regenerated the `mtds/mana_symbol_icon/mod.rs` index. `just fmt`, `just check-crate verdigris-ui`, `just clippy`, `just lint` green. `just previews hand_card` ran twice: the exact-value PNG and one diagnostic run with a `0.25·d` offset. Full report: `.local-run/orchestrator/2026-12-05-mtg-symbols/report-B2.md` (gitignored).

### Touched outside the home area
- `docs/branch-notes/verdigris-ui.md` and the gitignored report only. All source edits are under `crates/ui/`; no config, hooks, justfile or other repo touched.

### Heads-up for other branches
- **Visual acceptance not met at the decided offset.** At `-0.06·d / +0.06·d` (1.8 px on a 30 px name-bar symbol) the PNG shows no dark edge around `{W/U}`; the preview tool classified the run `same / drift_within_tolerance`. A diagnostic run at `0.25·d` renders a clearly visible black crescent, so the helper and absolute positioning are correct — the specified offset is simply too small relative to the SVG's anti-aliased edge. The committed code uses the exact decided `0.06` values; increasing the offset (or drawing the shadow slightly larger than the image) is an open decision for the orchestrator.
- `cards::ManaSymbolIcon::svg_with_shadow` is a new public associated fn taking `&Path`; its only callers are inside `crates/ui`.

## 2026-12-05 (card images — job C1)

### Agreed with the user
- Orchestrator plan-C job 1 with decisions applied: pinned workspace deps `dirs =6.0.0`, `futures =0.3.34`, `reqwest =0.12.28` (all verified in `Cargo.lock` before editing); `CardImageCache::offline()` with `path_for`/`request`, `CardImageKind {Normal, ArtCrop}` and `CardImageRequest`; global seeded with `offline()` in `run()`. No OracleText kind, no call-site changes and no network code in this job. `dirs`/`reqwest` stay workspace-only until a job compiles against them.

### Changed
- `feat(ui): add offline CardImageCache path resolution` (this commit). New `crates/ui/src/cards/card_image_cache.rs` with atomic shells and delegate bodies in `crates/ui/mtds/card_image_cache/{path_for,request}.rs`; `just sync-methods` regenerated the `mtds/mod.rs` index; `src/cards/mod.rs` and `src/lib.rs` wire the value and the gpui global. `Cargo.lock` gains only `derive_more`/`futures` on the ui package. `just fmt`, `just sync-methods`, `just check-crate verdigris-ui`, `just clippy`, `just lint` and `just t 'card_image_cache' --no-fail-fast` (4 passed, 1728 skipped) are green. Full report: `.local-run/orchestrator/2026-12-05-mtg-symbols/report-C1.md` (gitignored).

### Touched outside the home area
- Root `Cargo.toml` (`[workspace.dependencies]` only) and `Cargo.lock`, as the job leash permits. `docs/branch-notes/verdigris-ui.md` and the gitignored report are the only other writes. No `lele.toml`, `clippy.toml`, justfile, prek.toml, hook or other repo changed; no config relaxation requested.

### Heads-up for other branches
- `cards::CardImageCache`, `cards::CardImageKind`, `cards::CardImageRequest` are new public names; `CardImageCache` is a gpui `Global` seeded with `offline()` so callers can use `cx.global::<CardImageCache>()` without network. `path_for` currently always returns the committed snake_case path because the name→id index/cache dir arrive in a later job; `request` is a no-op offline.
- LELE001/LELE010 reject direct colocation of the companion types and a single named-field request in this repo's config, so the companions live in a private `image_cache_types` module inside `card_image_cache.rs` and are re-exported from it, and `CardImageRequest` is a `Deref` tuple newtype over `String`. No config change was made. Later jobs should keep that shape or get explicit approval for standalone companion files.
- Cargo prints `unused workspace dependency dirs/reqwest` warnings until jobs 4 and 6 consume them; no gate fails on them.

## 2026-12-05 (card images — job C2)

### Agreed with the user
- Orchestrator plan-C jobs 2+3, images only: every `__art_crop.jpg` / `__normal.jpg` path builder now goes through `cx.global::<CardImageCache>()` and calls `request` on a miss; `From<&CardSnapshot>` stays as the offline wrapper for existing tests. Decision 3 keeps `rules_text.rs` and `card_snapshot.rs` untouched (no OracleText kind). Add the redraw bridge from plan-C §3 with a minimal offline `subscribe` stub. Rendering must stay pixel-identical.

### Changed
- `refactor(ui): load card images through CardImageCache` (this commit). New `FieldTileFace::from_card`; `BattlefieldCard::live_tile` takes a cache; hand card and hand fan render paths read the global; new `BoardView::start_card_image_refresh` bridge and `CardImageCache::subscribe` stub. `just fmt`, `just sync-methods`, `just check-crate verdigris-ui`, `just clippy`, `just lint` and `just t 'field_tile_face|battlefield_card|hand_card|hand_fan|board_view|card_image_cache' --no-fail-fast` (132 passed, 1602 skipped) are green. `just previews 'hand_card|battlefield_card'` ran once; both Grizzly Bears PNGs were read and show the unchanged art. Full report: `.local-run/orchestrator/2026-12-05-mtg-symbols/report-C2.md` (gitignored).

### Touched outside the home area
- `docs/branch-notes/verdigris-ui.md` and the gitignored report only. All source edits are under `crates/ui/` and within the job leash; no config, hooks, justfile, Cargo.toml or other repo changed.

### Heads-up for other branches
- `cards::CardImageCache` now has `impl Default` (= `offline()`) so gpui `App::default_global` can seed it in previews; `&mut App` render bodies call `default_global` then `global`. `hand_fan::fan_card` has only `&Context`, so it uses `try_global` with an offline fallback.
- `CardImageCache::subscribe() -> UnboundedReceiver<()>` is a stub (no sender yet). It needs to become `UnboundedReceiver<ImageReady>` in job 5, which must also re-export `ImageReady` from `src/cards/mod.rs` (outside this job's leash).
- `BoardView::start_card_image_refresh` is `pub`, unused until job 6 wires it once from `run()`. It spawns a detached task that calls `cx.notify()` on each ready signal; no global observers are registered yet.
- No test was added for the bridge (offline stub never sends); `subscribe` has a `test_usage` that asserts the stream is closed.

## 2026-12-05 (card images — job C3 subset: Scryfall fetching pipeline)

### Agreed with the user
- Orchestrator job C3 = plan-C jobs 4+5 with the binding decisions in `plan-C-decisions.md`: approved public names, Scryfall as the only holder of a blocking reqwest client, `/cards/named?exact=<name>` with `image_uris.normal`/`art_crop` and `card_faces[0]` fallback, `verdigris/<CARGO_PKG_VERSION>` User-Agent, JSON/image Accept headers, >=100 ms spacing, atomic temp+rename writes into `<cache>/<scryfall-id>/`, 24 h negative entries for 404, Retry-After capped at 60 s for 429, 5-minute forget for other errors, `ImageReady` payload on `subscribe`, daemon worker, no network or user-cache access in tests. Leash cap of ~16 files: this commit is the coherent job-4 subset; job 5 cache wiring is listed under Heads-up.

### Changed
- `feat(ui): fetch missing card images from Scryfall in a background worker` (this commit). New `cards::traits::image_source::ImageSource` (with a blanket `Fn` impl so tests need no fake type), `cards::ScryfallImageSource`, `cards::CardImageWorker` (daemon thread, injectable sleeper), `cards::CardImageManifest` (JSON round-trip in a caller-supplied dir), `cards::FetchedCardImage`, `cards::ImageFetchError` and their atomic delegates. `CardImageCache::subscribe` now returns `UnboundedReceiver<ImageReady>` and keeps subscriber senders; no sender is created offline. `dirs`, `reqwest`, `serde`, `serde_json` and `thiserror` are now used by the crate, `tempfile` is a dev-dependency; the `dirs`/`reqwest` unused warnings are gone. `just fmt`, `just sync-methods`, `just check-crate verdigris-ui`, `just clippy`, `just lint` and `just t 'card_image|scryfall|manifest' --no-fail-fast` (18 passed, 1728 skipped) are green. Full report: `.local-run/orchestrator/2026-12-05-mtg-symbols/report-C3.md` (gitignored).

### Touched outside the home area
- Root `Cargo.lock` (six lines on the `verdigris-ui` package only) and `docs/branch-notes/verdigris-ui.md`; the gitignored report. One unavoidable leash extension: `crates/ui/src/lib.rs` gained public re-exports for the new types, because `mod cards` is private and clippy `-D dead-code` rejects otherwise-unreachable public items. No wiring into `run()`, no config/hook/justfile/other-repo edits.

### Heads-up for other branches
- Remaining from job 5 / C4: `CardImageCache::from_environment()` (dirs cache dir + sender + manifest), `path_for` cache lookup through the name->id index, `artist(name)`, `apply_ready` (index/artist update), `testing/__fakes__` fake source, and starting the worker plus `start_card_image_refresh` from `run()`. Until then `subscribe()` has no sender in production and the worker is never started.
- `ImageReady` moved out of the `()` stub: `BoardView::start_card_image_refresh` already ignores the payload, so it compiles unchanged. `ImageReady` currently carries `{name, kind}` only; the manifest id is known inside the worker.
- New unapproved internal names introduced as implementation details: `FetchedCardImage` (the trait's fetched-bytes payload), `ManifestEntry`/`EntryMap`, `ReadySenders` and `Sleeper` type aliases. All are companions in private modules and re-exported from `cards`; changes requested by the orchestrator can rename them.
- The manifest stores UNIX seconds as `u64` (`fetched_at`, `negative_until`, `failed_names`) so serde needs no time crate; `CardImageManifest::from(&Path)` replaces a one-argument `load` because LELE036 requires conversions to be `From`. `card_faces[0]` is reached with `.get(0)` (no indexing).
- Pacing is enforced in the worker loop before every source call (one worker = one client), so the fake-source tests assert the 100 ms sleeper call and the 60 s Retry-After cap without sleeping or touching the network. 429 retries the same name once; a persistent 429 is recorded as a 5-minute failure.

## 2026-12-05 (card images — job C4: online cache wiring + artist credit)

### Agreed with the user
- Job C4 = report-C3 "Remaining" items 1–3 + plan-C job 6, with `plan-C-decisions.md` binding: artist credit only in `InspectCard` as `Illus. <artist>` (Inter, INK at 70% opacity, `width * 11 / 760` text size, left-aligned with the text-box padding); no credit for committed fixtures; two-state preview; no `from_environment()` in previews/tests; manifest maps snake name to Scryfall id; no fakes needed because C3's closure-backed `ImageSource` covers tests. Orchestrator review item 2 (`Accept` headers) was already satisfied by C3 at `crates/ui/mtds/scryfall_image_source/fetch.rs:15,56,78-79`; no change.
- Worker stays a daemon, no shutdown signal, no Cargo/config/hook changes, no `lele.toml` relaxation.

### Changed
- `feat(ui): download missing card images at runtime and credit the artist` (this commit). `CardImageCache` gains `cache_dir`, a shared `CardImageManifest`, `from_environment()` (dirs cache dir + reqwest source + worker), `artist(name)` and `apply_ready(ImageReady)`; `path_for` prefers committed fixtures, then `<cache>/<scryfall-id>/<file>`. `run()` installs the real global (offline fallback) and starts `BoardView::start_card_image_refresh` once while creating the window; the bridge applies each ready payload and calls `cx.notify()`. `InspectCard` overlays the credit line; its PNG preview has artist-present (tempdir manifest, Lightning Bolt) and artist-absent states. `NOTICE.md` states that uncached images are downloaded from Scryfall into the user's cache and never redistributed. `just fmt`, `just sync-methods`, `just check-crate verdigris-ui`, `just clippy`, `just lint` and `just t 'card_image|scryfall|manifest|inspect_card|board_view' --no-fail-fast` (44 passed) are green; `just previews inspect_card` ran twice, and both PNGs were read. Full report: `.local-run/orchestrator/2026-12-05-mtg-symbols/report-C4.md` (gitignored).

### Touched outside the home area
- `NOTICE.md` and `docs/branch-notes/verdigris-ui.md` (plus the gitignored report); no Cargo.toml, Cargo.lock, config, hook, justfile, prek.toml or other repo changed. All source edits are under `crates/ui/src/**` and `crates/ui/mtds/**`.

### Heads-up for other branches
- `CardImageCache::from_environment()` is a new public constructor returning `None` when there is no cache dir or no reqwest client; `run()` falls back to `offline()`. It starts the daemon worker once, so calling it in tests or render paths would spawn a thread and touch the user cache.
- `artist(name)` reads the in-memory manifest and deliberately returns `None` when a committed `__art_crop.jpg` fixture exists; `apply_ready` reloads the worker's saved manifest on each `ImageReady`. The worker still owns the on-disk manifest, so a second process could overwrite it (no cross-process locking).
- The credit text is 4.3 px at `INSPECT_CARD_WIDTH = 300` because the decided `width * 11 / 760` formula is literal; the two PNGs differ only in a 46×5 px region at the bottom-left of the placeholder art. Increase the ratio if the orchestrator wants a larger line.
- No `testing/__fakes__` folder was added: C3's blanket `ImageSource` impl for closures plus `CardImageManifest` in a `tempfile` dir covers the tests, so report-C3 item 4 remains unnecessary.

## 2026-12-05 (artist credit legibility fix)

### Agreed with the user
- Orchestrator review: the C4 credit was invisible; inspect width is 300, not 760. Use `width * 11 / 300`, put the credit at the bottom-left inside the text box (like the printed card's bottom credit), INK at 70% opacity, Inter regular, clear of the P/T box. Two more `inspect_card` preview runs, confirm legibility, gate, commit, push, append to report-C4.md.

### Changed
- `fix(ui): make the artist credit legible` (this commit). `crates/ui/mtds/inspect_card/render_once_render.rs:18` now uses `width * 11 / 300`; the credit is absolutely positioned with left `width * (FRAME_PADDING_RATIO + RIM_WIDTH_RATIO + TEXT_PADDING_RATIO)`, right `width * (PT_WIDTH_RATIO + FRAME_PADDING + RIM + TEXT_PADDING)` and `bottom width * (PT_BOTTOM_INSET_RATIO + FRAME_PADDING + RIM)`, so it sits inside the text box and stops before the P/T box. `CREDIT_INK = 0x1a1a_1ab3` (gpui `rgba` takes RGBA bytes; the prior `INK | 0xb3000000` accidentally set 10% alpha and a red channel). The two-state preview now uses Llanowar Elves (a creature with a P/T box and no committed fixture). `just fmt`, `just check-crate verdigris-ui`, `just clippy`, `just lint` and `just t 'inspect_card' --no-fail-fast` are green; `just previews inspect_card` ran twice and both PNGs were read. Full report: `.local-run/orchestrator/2026-12-05-mtg-symbols/report-C4.md`.

### Touched outside the home area
- `docs/branch-notes/verdigris-ui.md` and the gitignored report only; no Cargo/config/hook/justfile/prek or other repo changed.

### Heads-up for other branches
- This supersedes the C4 heads-up line about the 4.3 px credit: the line is now 11 px at `INSPECT_CARD_WIDTH = 300` and legible in both PNGs. It is omitted for committed fixtures as before; no behaviour outside `InspectCard` changed.

## 2026-12-05 (settings.toml and image download mode — job D1)

### Agreed with the user
- Design-D decided: `toml` pinned to the version already in `Cargo.lock`, `Settings { images: ImageSettings { download: DownloadMode } }`, snake_case `as_i_play | decks_now | never`, default `AsIPlay`; `Settings::load` = Missing / Loaded / Unreadable(default, error), atomic `save`, path `dirs::config_dir()/verdigris/settings.toml`, gpui global in `run()` with a warning + defaults when unreadable; `Never` makes `request()` a no-op, `DecksNow` adds a deduping `prefetch(names)` fed from the starting game's libraries + hands. No UI this job.
- `toml 0.8.23` (already in the lockfile) has serde support built in — 0.8 has no `serde` feature flag — so the dependency is pinned `=0.8.23` in workspace dependencies and added to `crates/ui` only.
- Linter-driven shape, no config relaxation: `DownloadMode`/`ImageSettings` live in `settings/__basic__/` with derived `Default` (clippy rejects hand-written derivable impls; LELE020 wants behaviour-free types in a container); the error enum is `settings::Error` (LELE012 rejects `SettingsError` next to a `settings` folder) re-exported at the crate root as `SettingsError`; `settings_path()` is an associated fn because LELE016 bans free `pub fn` in `src/`.

### Changed
- `feat(ui): add settings.toml with the image download mode` (this commit). New `Settings`, `ImageSettings`, `DownloadMode`, `SettingsLoad` and `settings::Error`; `Settings::load`/`save` delegate bodies do missing/not-found, parse and IO classification plus create-parent, temp write and rename. `lib.rs::run()` loads settings into a gpui global, warns and uses defaults on `Unreadable`, passes the download mode to `CardImageCache::from_environment`, collects every card name from `EngineHost::snapshot()` (libraries + hands of both players) and calls `prefetch`. `CardImageCache` now carries a `download` field: `request()` no-ops for `Never`, `prefetch()` requests distinct names only for `DecksNow`, and `from_environment()` returns `None` for `Never`. Tests use `tempfile`/in-memory channels only; the real config dir is untouched. `just fmt`, `just sync-methods`, `just check-crate verdigris-ui`, `just clippy`, `just lint` and `just t 'settings|card_image' --no-fail-fast` (32 passed, 1731 skipped) are green. Full report: `.local-run/orchestrator/2026-12-05-mtg-symbols/report-D1.md` (gitignored).

### Touched outside the home area
- Root `Cargo.toml`, `Cargo.lock`, `crates/ui/Cargo.toml`, `docs/branch-notes/verdigris-ui.md` and the gitignored report. No `lele.toml`, `clippy.toml`, justfile, prek.toml, hook or other repo changed.

### Heads-up for other branches
- `Settings` (plus `DownloadMode`, `ImageSettings`, `SettingsLoad`, `SettingsError`) is now a gpui global and re-exported from `lib.rs`; changing the mode from the About panel must update both the global and `CardImageCache::download` (`pub(crate)`) and save via `Settings::save`.
- `CardImageCache::from_environment(download)` is a breaking signature change from the no-argument C4 constructor; it returns `None` early for `Never`, so that mode has no worker, sender or network client.
- `SettingsLoad::Missing` is deliberately not stored in the gpui global (the global holds `Settings`, as D2 expects); D3's first-run dialog must check `Settings::settings_path()` for file existence.
- `Settings::save` writes a sibling `<file>.toml.tmp` then renames; concurrent writers in two processes could race on that temp path (no lock added).


## 2026-12-05 (About panel and download choice — job D2, part 1)

### Agreed with the user
- Design-D values: one modal language with the game-over overlay (WIN_OVERLAY scrim, PLATE_BACKGROUND plate, 1px GOLD_RIM, radius 14, px 28 / py 18), panel width 460 and max height 80% of the window; title "verdigris" text_2xl WIN_TEXT with v0.0.2 at 60%; legal block = README "License and legal" paragraph 2 verbatim in prose, text_xs TEXT 75% with relaxed line height; Scryfall credit/link in CHOICE_TEXT via `cx.open_url`; "Symbols © Wizards of the Coast"; three radio-like download rows (radius 8, py 8 px 12, border TEXT 15%, selected border GOLD_RIM, bg GOLD_RIM 12%, 10px gold dot, sub text_xs TEXT 60%); cache path text_xs TEXT 60% truncated and a text_sm "Clear image cache" button (px 10 py 4, radius 6, border TEXT 25%, hover GOLD_RIM).
- The choice element is reusable by D3's first-run dialog: it only reports the picked `DownloadMode` through a callback and owns no settings I/O.
- Split per leash (>~10 files): this commit lands `DownloadChoice`, `AboutPanel` and the cache-clear primitive; the board button/overlay follows in part 2.

### Changed
- `feat(ui): add About panel with credits and the download choice` (this commit). New `views::DownloadChoice` (`src/views/download_choice.rs`, body `mtds/download_choice/render_once_render.rs`) with a three-state PNG preview; new `views::AboutPanel` (`src/views/about_panel.rs`, body `mtds/about_panel/render_once_render.rs`) with two-state PNG preview (as_i_play / never). Design colours and dimensions live in `views/__basic__/constants.rs`; callback aliases `DownloadModeHandler` and `KeyDownHandler` and the behaviour-free `AboutHandlers` carrier in `views/__basic__/`. `CardImageCache::clear()` (`mtds/card_image_cache/clear.rs`) removes the cache dir contents and resets the in-memory manifest, and is a no-op for `offline()`; tests use a `tempfile` dir. `just sync-methods`, `just fmt`, `just check-crate verdigris-ui`, `just clippy`, `just lint`, `just t 'about|download_choice|board_view|settings' --no-fail-fast` (35 passed) and `just t 'card_image_cache'` (14 passed) are green. Full report: `.local-run/orchestrator/2026-12-05-mtg-symbols/report-D2.md` (gitignored, completed after part 2).

### Touched outside the home area
- `docs/branch-notes/verdigris-ui.md` and the gitignored report; no Cargo.toml, Cargo.lock, config, hook, justfile, prek.toml or other repo changed. All source files are under `crates/ui/src/**` and `crates/ui/mtds/**`.

### Heads-up for other branches
- `views::DownloadChoice { selected, on_select }` and `views::AboutPanel { download, cache_path, on_download, on_clear_cache }` are public gpui elements; D3 should reuse the former in its first-run dialog and supply a Continue action of its own.
- `CardImageCache::clear()` deletes `cache_dir` recursively and recreates it empty; the running worker keeps its own manifest in memory, so a new fetch after a clear can rewrite `manifest.json`. No worker shutdown signal was added.
- No public API was added outside `verdigris-ui`.

## 2026-12-05 (board information button and About overlay — job D2, part 2)

### Agreed with the user
- Design-D: ⓘ is a 26px circle, PLATE_BACKGROUND, 1px GOLD_RIM at 60%, "i" Inter semibold 14px TEXT; hover full GOLD_RIM; absolute top 92px / right 16px, clear of the opponent's top-right library/graveyard stacks. Clicking toggles `is_about_open` on `BoardView` and shows the centred panel over the same WIN_OVERLAY scrim as the game-over modal; Esc and a click on the scrim close it, clicks inside the panel are consumed. No animation.
- Previews: board with ⓘ visible (closed) plus board with the panel open in as_i_play and never modes, all with offline cache and in-memory settings; no real config or cache dirs.

### Changed
- `feat(ui): add the board information button and About overlay` (this commit). `BoardView` gains `is_about_open` and `about_focus` plus delegate shells for `about_handlers`, `info_button` and `about_overlay`; their bodies live in `mtds/board_view/`. The download choice callback saves `Settings::save(settings.toml)`, replaces the gpui `Settings` global and updates `CardImageCache::download`; the clear button calls `CardImageCache::clear()`. Esc is a `capture_key_down` listener on the tracked focus handle. `render.rs` stayed under clippy's 100-line limit by delegating the About-specific work. `just sync-methods`, `just fmt`, `just check-crate verdigris-ui`, `just clippy`, `just lint`, `just t 'about|download_choice|board_view|settings' --no-fail-fast` (35 passed) are green; `just previews 'about|board_view_ui_png|download_choice'` ran twice (budget 2/2) and every new PNG was read. Full report: `.local-run/orchestrator/2026-12-05-mtg-symbols/report-D2.md` (gitignored).

### Touched outside the home area
- `docs/branch-notes/verdigris-ui.md` and the gitignored report only; no Cargo, config, hook, justfile, prek.toml or other repo changed. All source files are under `crates/ui/src/**` and `crates/ui/mtds/**`.

### Heads-up for other branches
- `BoardView` construction sites must initialise `is_about_open` and `about_focus`; `testing::board_view_for_preview` does so through `BoardView::from`.
- Changing the download mode updates the `Settings` global and the cache's `download` field but does not restart the image worker: switching into `Never` stops new requests via the existing early return, while switching from `Never` to an online mode still has no worker/sender until restart.
- No public API was added outside `verdigris-ui`.

## 2026-12-05 (first-run dialog and mode switching — job D3)

### Agreed with the user
- Design-D first-run values: the About panel's scrim/plate style, title "Card images" text_2xl WIN_TEXT, one text_sm "verdigris downloads card images from Scryfall. How should it fetch them?", the same three `DownloadChoice` rows with as_i_play preselected, and a gold-filled "Continue" bottom-right (bg GOLD_RIM, text plate, px 18 / py 6, radius 8). Esc and outside clicks must not dismiss it; no config dir (`settings_path() == None`) means no dialog. Continuing saves settings.toml, updates the `Settings` global and the cache mode, closes, and prefetches decks when `DecksNow` is chosen.
- D1 open question 1 resolved with the smaller change: `run()` checks `Settings::settings_path()` existence (`lib.rs:41`) instead of carrying `SettingsLoad::Missing` into a global.
- D2 open question 1 resolved: the image worker and sender now exist for every online cache regardless of startup mode; only `request()` gates on `download`. No shutdown/restart API was added.

### Changed
- `feat(ui): ask how to download card images on first run` (this commit). New `views::FirstRunDialog` (`src/views/first_run_dialog.rs`, body `mtds/first_run_dialog/render_once_render.rs`), `views::FirstRunHandlers`, three `BoardView` delegates (`first_run_handlers`, `first_run_overlay`, `finish_first_run`) and two BoardView state fields. `run()` sets `is_first_run_open` from the config-file existence check; the overlay's scrim has no close or Esc handler and the panel consumes clicks. `finish_first_run` saves the chosen mode, replaces the gpui global, updates `CardImageCache::download` and calls `prefetch` with both players' library + hand names in `DecksNow` mode. `CardImageCache::from_worker_parts` (`mtds/card_image_cache/from_worker_parts.rs`) builds the channel/worker/cache for any mode; `from_environment` no longer returns `None` for `Never`. A two-state standalone PNG preview and two board-level PNG previews were added; `just sync-methods`, `just fmt`, `just check-crate verdigris-ui`, `just clippy`, `just lint` and `just t 'first_run|card_image|settings|board_view|about' --no-fail-fast` (61 passed) are green. `just previews 'first_run|board_view_ui_png'` used both permitted runs; every new PNG was read. Full report: `.local-run/orchestrator/2026-12-05-mtg-symbols/report-D3.md` (gitignored).

### Touched outside the home area
- `docs/branch-notes/verdigris-ui.md` and the gitignored report only; no Cargo.toml/Cargo.lock, `lele.toml`, `clippy.toml`, justfile, prek.toml, hook or other repo changed. All source edits are under `crates/ui/src/**` and `crates/ui/mtds/**`.

### Heads-up for other branches
- `BoardView` gains `is_first_run_open` and `first_run_download` (default `AsIPlay`): every construction site must initialise them; `BoardView::from` and the testing fixture do.
- `CardImageCache::from_environment(download)` keeps its signature but now returns an online cache (with worker/sender) even for `Never`; `request()` is the only mode gate. Switching modes in the About panel takes effect without restart. `CardImageCache::from_worker_parts(download, &Path, Arc<dyn ImageSource>)` is injectable for tests and starts a real worker thread.
- The first-run dialog writes settings.toml when Continue is clicked; no other UI element does. Esc/outside clicks intentionally do nothing while it is open.
- No public API was added outside `verdigris-ui`.
