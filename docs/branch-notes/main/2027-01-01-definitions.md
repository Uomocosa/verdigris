## 2027-01-01 (definitions: definitions read like their sentence)

### Agreed with the user

Plan M3 (`definition-macro` + `definitions-all`): every definition is written with
`#[definition("..")]` and reads like its sentence; `events::X::happens()` replaces
`Definition::event`, `.with_subject(x)` replaces `event_by`,
`events::MoveToZone::NEW_OBJECT` names the new object of 400.7e, and `put_into` /
`leave` start from the event so `.with_subject` works on them. `DEFINITIONS` gains
`DISCARD`, `LOSE_LIFE`, `MUTATES`. The one `lele.toml` change the user agreed:
`Lele-Config-Request: shall we do an expection in lele.toml then in the future I'll rewatch it and decide what to do`
— a VRDG015 exception for `src/definitions` in `plugins/magic/vocabulary/lele.toml`.

### Changed

`crates/vocabulary-macros`: the `#[definition]` macro (`definition_expansion.rs`).
`plugins/magic/vocabulary`: all 30 definitions in `src/definitions/`, the four
keyword-file definitions (exploit 702.110b, champion 702.72c, mutate 702.140d,
visit 702.159a), `Definition::event`/`event_by` deleted, `happens()` and
`with_subject` added, `put_into`/`leave` on the bare event, the three registrations.
`plugins/examples/custom-cards`: `OVERGROWS`. `crates/rule-engine`: only the
hand-written `OVERGROWS` copy in `wasm_cards.rs`. Skills and the VRDG015 refactor
note updated to the macro form.

Proof nothing changed: the condition of all 35 definitions printed before and
after (temporary tests, deleted); the diff is only the missing `MOVE_TO_ZONE`
wrapper in `CHAMPIONED`, `DIE`, `LEAVE_THE_BATTLEFIELD`, `PUT_INTO_GRAVEYARD`.

### Touched outside the home area

- `plugins/magic/vocabulary/lele.toml`: the agreed VRDG015 exception for
  `src/definitions`; also deleted the `src/keywords` VRDG015 exemption, which
  the conversion made suppress nothing (the linter rejects an unused exemption).
- `plugins/examples/custom-cards/lele.toml`: deleted the `src/overgrow.rs`
  VRDG015 and helpers_are_methods exemptions, likewise unused after the
  conversion (same lint error). No other rule or level changed.
- Types other crates read: `logic::Definition` loses `event`/`event_by` and gains
  `with_subject`; `logic::event::Event` gains `happens()`; `events::MoveToZone`
  gains `NEW_OBJECT`. All call sites were in the vocabulary crate, the example
  guest and the one `wasm_cards.rs` copy.

### Heads-up for other branches

No card or definition widens `MOVE_TO_ZONE` with `counts_as` (checked by grep),
so `put_into`/`leave` no longer nest the named `MOVE_TO_ZONE` definition; a card
that later widens `MOVE_TO_ZONE` will not affect `DIE`/`ENTER`-shaped definitions
built from `put_into`/`leave`. VRDG015 does not check `src/definitions` until it
learns the macro form (see the refactor note).
