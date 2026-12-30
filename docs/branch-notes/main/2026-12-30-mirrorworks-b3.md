## 2026-12-30 (mirrorworks-b3: avatars, buttons, turn marks, badges and glows in brass and stone)

### Agreed with the user

- The mock-up's values (`mockups/board.html`, `mockups/card.css`) are the look: brass-ringed avatars with a drawn person's outline, an orange main button, quiet dark buttons, five turn marks, brass-edged count badges; every size times the board scale.
- Cyan means only "you can play this now": the playable glow is `#54dcff`/`#35d0ff` at 63% with blur 16 and spread 4, and a hand card is marked playable in the snapshot only when its cost can be paid from the mana pool plus untapped mana sources. Hovering no longer brings the glow out.
- The player who has priority (117.1) is shown by the glow around their avatar, replacing the cyan dot by the turn text and the cyan glow of the main button.

### Changed

- `PlayerArea` gained `has_priority` (from `BoardSnapshot::priority_player`); the avatar is a brass ring with a 74px tinted disc, the person's outline drawn by `PathBuilder`, and a brass-bordered life plate in Alegreya 800.
- `primary_button`/`quiet_button` restyled (orange gradient with light top and dark bottom edges, hover lighter, pressed 1px down; quiet buttons dark gradient with edge room for the text); `ActionBar.has_priority` and the `has_priority` parameter of `primary_button` are gone. The info and "New game" buttons take the quiet style. Alegreya is registered as a GPUI font.
- `phase_bar` draws the five turn marks (500.1) 30px above the turn text with the current phase lit, prompt/toast plates behind the right-aligned texts, and the turn text without the priority dot. `step_label` names each step in short words ("Main phase 1", "Declare attackers", ...).
- Count badges are brass-edged pills below the middle of library/graveyard piles, at the corner of land piles ("×N") and on the opponent's hand strip.
- The playable glow's values live once in `views::__basic__::constants` (`PLAYABLE_GLOW`, `CARD_GLOW_BLUR`, `CARD_GLOW_SPREAD`) and feed both `actionable_shadows` and the tilted shadow picture; the hand fan applies card shadows at rest, not only on hover. `snapshot` now checks mana affordability for hand cards. New `PreviewBoardState::PlayableBoard` and `board_view_b3`/`board_view_b3_wide` previews.
- Deleted constants nothing uses: `ACTIONABLE_GLOW`, `MUTED_TEXT`, `COUNT_BADGE_SIZE`, `PRIMARY_GLOW_BLUR`, `PRIMARY_GLOW_SPREAD`.

### Touched outside the home area

- Nothing outside `crates/ui` and this note, except the copied Alegreya font (and its OFL text) under `crates/ui/assets/fonts/`, taken from `crates/mirrorworks/assets/fonts/`. `src/layout/**` and `mtds/board_layout/**` are untouched (B5's area); `PlayerArea` gained the `has_priority` field, which every constructor in `crates/ui` sets.

### Heads-up for other branches

- B4 (motion): the priority glow is static for now — the pulse between 70% and 100% (1.6s) is motion's to add. The avatar's glow shadows come from `avatar_shadows` in `mtds/player_area/avatar.rs`.
- B5 (portrait): the turn marks hang 30 design px above `turn_text_rect()` in `mtds/board_view/phase_bar.rs` (`marks_rect`); give them a layout rect of their own if portrait wants them elsewhere. All sizes here already follow `layout.scale`.
- M4 (stack/targets): the target glow (`#ff7a45`) is not drawn anywhere yet; `SELECTED_GLOW` is still only the inspect panel's rim.

### Round 2

- Avatar shoulders fixed: GPUI's `cubic_bezier_to` takes the end point first, so the drawn path is now the mock-up's symmetric half-round shape.
- Life totals and the main button use a static ExtraBold Alegreya instanced from our variable file at wght=800 (GPUI/fontdb reads the variable font at its default weight); the OFL text stays beside it and names no Reserved Font Name. Life digits use lining figures (`lnum`).
- Library/card backs and the opponent's hand are shrunk once per device size with Lanczos3 and cached (`back_image`), with the card's round corner on every layer.
- Hand glow asks the time as well as the mana: a land (305.1) or a noninstant spell without flash (117.1a, 702.8a) glows only in the owner's own main phase with an empty stack. Forests now count as green mana sources by their land subtype (305.6).
- Prompt/toast plates hug their text (at least 10px at the sides, wrapping to the plate width, right-aligned in landscape and centred in portrait); turn marks sit 32px above the turn text in portrait.
- Known bugs / follow-up unchanged in kind: `can_afford` and the timing check are still UI approximations (land already played this turn, cards that change timing are not asked); the engine should answer "can this be played now" in M3.
