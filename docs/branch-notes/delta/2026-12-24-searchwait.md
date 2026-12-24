## 2026-12-24 (searchwait: the rest of a search waits for the pick, 608.2c / 701.23a)

### Agreed with the user
- The search's rest waits for the answer through the same hold as the untargeted `Choose`
  (no second mechanism). Test: the typecycling shuffle test asserts the pick is open and no
  shuffle happened yet. The seeded library order did not need to change.

### Changed
- `split_at_choose` also splits at `EffectKind::Search` (`crates/vocabulary/mtds/effect/split_at_choose.rs`).
- `write_outputs` counts `AnyEvent::Search` outputs as outstanding answers, like `RequestChoose`
  (`crates/rule-engine/__rules__/r608_2_r608_2c_resolve.rs`).
- `events::Search` and `SearchCheck` carry `spell` (the stack object that searches, as for
  `ChooseRequest`). `search_outputs` fills it from `SPELL_OR_ABILITY`.
- `ResolutionMayState` moved from `src/stack/__basic__/resources.rs` to
  `src/stack/resolution_may_state.rs`, with a `#[atomic_delegates]` method `answer_choose`
  (body in `mtds/resolution_may_state/answer_choose.rs`). It returns true for the last answer.
- `r701_23a` releases the hold on every path (no player, no destination, after the move).

### Touched outside the home area
- `crates/vocabulary/src/events/search.rs`: one field (`spell`), shared type.

### Heads-up for other branches
- A search's `then` (found cards handed to a follow-up) and the 701.20a reveal are NOT done.
  `.then(|found| put(found))` and `.for_(one(..))` are the next job (searchtext).
- Known gaps (not chased): a search answer that is rejected or never arrives keeps the spell
  held; a replacement that prevents the `Search` event leaves no pick and no release.
