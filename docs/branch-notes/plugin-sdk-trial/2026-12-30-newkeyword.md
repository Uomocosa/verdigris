## 2026-12-30 (newkeyword: a plugin brings a new keyword)

### Agreed with the user

A plugin author writes a keyword in one file with its ability, the id carrying
the plugin's name (`moss/overgrow`); a card carries it by calling the fn, and
other cards name it with `with(OVERGROW)`. No registration. Trial approved
2026-12-30 (brief-newkeyword).

### Changed

- `#[keyword]` in vocabulary-macros now expands to `::vocabulary::terms` /
  `::vocabulary::logic` paths (was `crate::…`), so it works in any crate that
  depends on vocabulary; `extern crate self as vocabulary` in vocabulary's
  lib.rs keeps our own ~190 keyword files unchanged. The macro accepts a bare
  `-> Keyword` return and refuses a generated id with no owner or no name
  (`""`, `"overgrow"`, `"/overgrow"`, `"moss/"`); const-given ids are unchecked.
  `keyword` already reached authors via `vocabulary::prelude::*`.
- Guest fixture: new `overgrow.rs` with `#[keyword("moss/overgrow")] overgrow`
  and its event `OVERGROWS` (`Definition<events::Mill>` + `by_ability(OVERGROW)`)
  below the fn; Moss Librarian has `overgrow(2)` and a whenever-OVERGROWS gain;
  Quiet Lantern now gives +1/+1 to creatures `with(OVERGROW)`. Guest rebuilt:
  89,611 bytes.
- `KnownCards::replace` refuses a new version whose other face shares a name
  with ANOTHER known card (201.2a), naming both cards; row added to the
  known_cards table test.

### Touched outside the home area

`crates/vocabulary/src/lib.rs` (one `extern crate self as vocabulary;` line)
and `crates/vocabulary-macros` (the macro expansion paths, return check, id
check and its tests). No engine rule changes, no new dependency.

### Heads-up for other branches

- The `#[keyword]` expansion text changed from `crate::…` to
  `::vocabulary::…`: any crate using the macro must depend on a crate named
  `vocabulary` (ours does; the guest depends on it directly).
- A keyword trigger on `Definition<events::Mill>` compiles and crosses as data
  but does not fire in play yet: no host rule pushes provided triggers for a
  mill, and the mill's cause may not be the keyword id. Recorded as a known bug
  (ignored test in sdk::wasm_cards); fixing it is engine work outside this trial.
  (Round 2 fixed this: see below.)
- Keyword ids are not yet checked for collisions between plugins (see report
  task 4 proposals); two plugins using `moss/overgrow` with different abilities
  today both load, last card list wins per card, keywords are card data.

## 2026-12-30 round 2 (newkeyword: a trigger on a mill fires)

### Agreed with the user

Round 1's unmet goal: the ignored `whenever_this_creature_overgrows_it_gains_life`
test must pass. Landing on `plugin-sdk-trial` as in round 1.

### Changed

- New rule `r701_17a_mill_triggers` (`__comprehensive_rules__/`): reads
  `Did<events::Mill>` and calls `TriggerQueue::push_provided`, mirroring
  `r119_9_life_gain_triggers`; registered in the settle pipeline trigger chain
  beside it. No stamping added: a resolving keyword ability already writes its
  keyword id as the mill's cause (608.2, `r608_2_r608_2c_resolve`).
- The two overgrow scenarios in `sdk::wasm_cards` merged into the one
  `whenever_this_creature_overgrows_it_gains_life` test (life 21, +1/+1
  counter), un-ignored.
- Guest `overgrow.rs`: the round-1 "Known gap" doc paragraph removed; guest
  rebuilt (89,611 bytes, as round 1; only line-number data shifted).

### Heads-up for other branches

- `events::Mill` still carries no source and no actual count milled (only the
  instructed amount), so a mill from an empty library triggers as written;
  whether that is a mill event is unsettled by 701.17 (see the rule's
  `# Notes`). Both are follow-ups, not done here.
- No native mill-watcher card exists yet (no `MILL` definition in vocabulary,
  no fixture): proposed in the round-2 report (Lo and Li, Royal Advisors),
  outside this round's leash.
