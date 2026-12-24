## 2026-12-24 (searchtext: a search returns the found cards, a `put` moves them)

### Agreed with the user

- K7: a search returns the found cards; a separate `put` moves them. Card text reads `YOU.search(LIBRARY.of(YOU)).for_(one(filter)).then(|found| put(found).into(ZONE)) & YOU.shuffle()`.
- The old `search(count, zone, filter, destination)` form is deleted; no second form stays.

### Changed

- `crates/vocabulary/src/logic/found.rs` (new): `logic::Found`, the found cards as `ArgRef::Created`; `logic/mod.rs` exports it; `logic/put_object.rs` adds `From<logic::Found> for PutObject`.
- `crates/vocabulary/src/card_text/effects.rs`: `search(zone)` returns `SearchZone`, `.for_(Selection)` gives `SearchEffect`, `.then(|found| ..)` gives the search effect; `SearchZone::by` sets the searching subject.
- `crates/vocabulary/src/logic/you.rs`: `YOU.search(zone)` (inline in the `#[rustfmt::skip]` block).
- `crates/vocabulary/src/events/search.rs`: `destination` becomes `then: Option<Box<logic::Effect>>`.
- `crates/vocabulary/src/terms/effect_kind.rs`, `terms/cast_form.rs`: `EffectKind::Search` loses `destination` and gains `then`. The follow-up sits in the kind because `Effect & Effect` keeps only the kind of a later effect (`logic/effect.rs:53`), so a `then` on a search that is not first would be dropped.
- `crates/rule-engine/__rules__/r701_23a_r701_23b_r701_23e_search.rs`: `find_chosen_cards` applies `then` once with `Created` = found (skipped when nothing is found), then writes `Did` and releases the hold. The destination move is gone (the `put` moves). The follow-up's `YOU` is the searching player (702.124i).
- `crates/rule-engine/src/actions/__basic__/search_check.rs`, `mtds/search_check/synthetic.rs`, `mtds/effect_performer/search_outputs.rs`: `then` replaces `destination`.
- Users: `keywords/r702_71a_transfigure.rs` and `keywords/r702_124i_partner_with.rs` use `#[keyword(..)]`; `keywords/r702_53a_transmute.rs` and `keywords/r702_29a_r702_29e_r702_29f_cycling.rs` keep their shell; `testing/cards/brave_the_wilds.rs` uses the new form.

### Touched outside the home area

- `crates/vocabulary/src/logic/mod.rs`, `logic/put_object.rs`, `logic/you.rs`, `card_text/effects.rs`, `events/search.rs`, `terms/effect_kind.rs`, `terms/cast_form.rs`: vocabulary types changed (`Search` event and `EffectKind::Search` lose `destination`, gain `then`). Other branches reading them must use `then`.

### Heads-up for other branches

- `events::Search::destination` and `EffectKind::Search::destination` are gone. A search's found cards reach a follow-up only through `.then(|found| ..)`.
- `card_text::search(count, zone, filter, dest)` is gone: use `YOU.search(zone).for_(one(..)).then(..)`.
