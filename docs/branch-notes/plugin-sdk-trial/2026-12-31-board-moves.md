## 2026-12-31 (board-moves: every move of a game by clicking on the board)

### Agreed with the user

- One way to act: everything goes through `View.moves`. The board never builds an engine `Action`; it holds one source it gets views from and answers with (`revision`, move numbers, amounts). In this job the source is a local `MagicMatch` (seat 0 is the player; seat 1 is auto-passed by the source); the next job adds the connection as a second source behind the same interface. A click never waits for an answer inside the handler: `take` returns, then the view is refreshed.
- Clicks: one move for a card is taken at once; several open the small list beside the card. A question with maximum 1 takes a candidate at once; with more allowed, candidates are marked and the orange button confirms between minimum and maximum. Attackers are marked ("Attack"/"No attack"), blockers are own-creature-then-attacker pairs with a brass line ("Block"/"No block"), divided damage uses −/+ steppers starting with everything on the first receiver ("Done" at 0 left), and modes/numbers/other board-less moves are lines in the middle list.
- Glow: blue for a card with a move, orange for a candidate of the open question or a marked card; while a question is open other cards are darker and blue glows are off. The orange button says "Pass" when nothing else is asked; "Pass until something happens" and "Attack with all" keep their meanings (the latter marks all attackers and confirms). Concede is a quiet button under "New game" needing a second click within 3 seconds; "New game" is always active in a local game.
- The stack is drawn at the right (newest on top, orange border on top), the mana pool beside each portrait, attackers/blockers stand 24 design px toward the middle, the command zone sits by the library (only when not empty) and exile is a count under the graveyard. Phone layout (390x844): stack under the opponent's portrait, lists nearly full width, everything clickable at least ~40px high, long-press (500ms) inspects instead of playing.
- One clickable list (`BoardView::clickables`) gives every clickable thing with name, place, card id and window rectangle; the drawing uses the same rectangles. Tests click by name from that list, never by position.

### Changed

- `crates/ui`: `BoardView` no longer holds an `EngineHost`. It holds the local `MagicMatch` source and a `View`; all clicks, buttons and questions resolve through `View.moves` (`take_moves(revision, numbers, amounts)`), refusals show in the existing toast. Deleted from the server: `EngineHost::action_for_click`, `EngineHost::action_for_choice`, `CardSnapshot::click_action` and `BoardView::attack_action` (and their tests; the scripted numbered-move games cover the same play). `MagicMatch::from_engine_host(host, starting_seat)` (ticks the prepared game) is how previews/tests build a board from a prepared position.
- `crates/server` messages: `NumberedMove` gains `target_player`, `target_stack`, `damage_source`, `damage_receiver_card`, `damage_receiver_player`, `damage_total` so the board never reads a player target, a stack item or a damage pair out of move text (filled in `magic_match` offers). Question texts are player words now ("Discard 1 card", "Choose 1 mode for ..."); the board no longer looks for "/discard".
- New overlays: question pill above the own portrait (with "1 of 2"/"3 left"), stack panel, mana pills, card list, middle list, damage steppers, blocker lines, commander zone cards, exile counts, concede button. Attackers/blockers lift toward the middle; selected cards glow orange (the battlefield shadow canvas now takes a glow colour, 0 = none).

### Touched outside the home area

- `crates/server/src/engine_host.rs` tests that used `action_for_click`/`action_for_choice` (two click-translation tests deleted; the discard answer in the hot-seat test now submits `Choose` directly), `crates/server/mtds/engine_host/snapshot.rs` (playable flag no longer calls `action_for_click`; it checks the priority holder directly), and preview/test helpers in `crates/ui` that drove `view.engine` (now `view.game.host_mut()` in testing code only).
- Type changes other crates read: `NumberedMove` new fields (additive; `web` needed no changes), `CardView` flags bits `IS_SELECTED`/`IS_DIMMED`/`IS_LIFTED` with `is_selected()`/`is_dimmed()`/`is_lifted()`.

### Heads-up for other branches

- The board source interface for `board-online`: `BoardView::from(MagicMatch)` / `BoardView::local_game()`, `take_moves`, `refresh_from_source`, `click_by_name` (tests), and the clickable list. Replace the local `MagicMatch` field with the connection behind the same three operations (view by revision, take numbers+amounts, refresh without blocking).
- `MagicMatch::from_engine_host` ticks the game once; a prepared position that needs no tick should not be wrapped twice.
- Known limits recorded in the report: order-of-triggers/replacement questions still offer only Concede (server-side, unchanged); the own command zone sits above the library instead of one card left of it (off-board at x=32); portrait quiet buttons are 82 design px tall (40px at 390 wide).

## 2026-12-31 (board-moves round 2: colours, glow, stuck local game, texts, steppers, phone)

### Agreed with the user

- Round 2 fixes from the orchestrator's look at the pictures: blue panels from `rgb()` on RRGGBBAA colours, orange glow on unpickable creatures, local game stuck when seat 1 begins, mode list showing "Choose mode 1", damage steppers covering each other, combat cards overlapping at 1280x800, phone stack/list/pass-until sizes, and the two-trample-attackers known bug recorded as an ignored test (CR 702.19b, 510.1c), not fixed.

### Changed

- Colours: every `rgb()` on an 8-digit RRGGBBAA value is now `rgba()` with a named constant (`PANEL_BACKGROUND`, `LIST_LINE_BACKGROUND` added; `BADGE_BACKGROUND`, `GOLD_RIM`, `GOLD_WASH`, `TEXT_BORDER`, `TEXT_SUBDUED`, `SELECTED_GLOW` reused), including the older `battlefield_card.rs` badge.
- Glow: the orange-everywhere cause was the rotated-image cache — `shadow_source` gave every glow variant the same picture key, so the first glow rendered for a card picture stuck to all later ones. The glow colour is now part of the key (`crates/ui/mtds/tilted_image/shadow_source.rs:26`); flags already followed the brief (orange = candidate/marked, blue = playable) and now have a two-state test.
- Local game: `settle` takes the viewing seat; the first-main guard no longer stops at the other seat's first main, and `BoardView`'s local source (`drive_seat_one`, set by `local_game`/`new_game_from_source`) plays seat 1's passes and no-declaration passes in `refresh_from_source` until seat 0 can act, for either starting player.
- Texts: mode moves now carry the printed mode text rendered from the card definition (`mode_text`/`mode_filter_words` in the server; damage modes render, others fall back to "Choose mode N for X"); the target question names its source via `thing_name` ("Choose a target for Lightning Bolt"); card-menu lines read "Tap for green"/"Attack" with the card's name as the list title (Alegreya 19, cream).
- Damage steppers: centred on the card, or 10 design px right of the portrait for a player; the starting amount goes to the leftmost receiver on screen (`init_damage_amounts`, now delegated).
- Landscape attacker/blocker lift is 10 design px (`LANDSCAPE_ATTACKER_LIFT`), portrait stays 24.
- Phone: stack at the left edge 12 design px under Concede, middle list width = screen minus 32 centred, quiet-button text at least 12 real px (wraps to two lines).
- Known bug recorded: `two_blocked_trample_attackers_can_both_assign_excess_to_the_defending_player` in `crates/server/mtds/magic_match/take.rs`, ignored with the CR 702.19b/510.1c quotes; seen failing first at `choice_action` (and at the engine's `assigned_damage`).

### Touched outside the home area

- `crates/server` settle signature (`settle(viewer)`) and its call sites; `view.rs` question source naming; `mana_moves`/`combat_offers` texts (tests updated to the new words, per the brief).
- New `BoardView.drive_seat_one` flag (local games only) and the dummy-driving loop in `refresh_from_source`.

### Heads-up for other branches

- `MagicMatch::settle` is viewer-aware: `view(seat)` passes `Some(seat)`, so a view for one seat can advance the other seat's auto-passes (but never its declarations — settle still breaks at DeclareAttackers/DeclareBlockers). Equal-revision views hold unless the other seat auto-passes.
- Move texts changed: mana moves read "Tap for green", attacker moves read "Attack" (find attackers by kind/card, not by text); mode moves read the printed text for damage modes. Play/Cast/Activate texts still name the card (reverted shortening: "Cast" matched the wrong card in tests).
- The trample known bug needs an engine-side decision (sum per source+target in `assigned_damage`, merge duplicate targets in `choice_action`) before the ignored test can be re-enabled.
