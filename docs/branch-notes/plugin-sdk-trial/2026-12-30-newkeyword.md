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
- Keyword ids are not yet checked for collisions between plugins (see report
  task 4 proposals); two plugins using `moss/overgrow` with different abilities
  today both load, last card list wins per card, keywords are card data.
