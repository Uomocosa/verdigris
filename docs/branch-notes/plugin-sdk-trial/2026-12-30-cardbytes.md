## 2026-12-30 (cardbytes: a card can cross as bytes)

### Agreed with the user

- Brief `cardbytes` (`brief-cardbytes.md`), branch `plugin-sdk-trial` only, after merging
  `main` into the trial branch in its own merge commit. Goal: a `CardDefinition` written with
  the ordinary card words turns into postcard bytes and reads back equal, so the next job can
  hand a custom card from a WASM plugin to the engine. No guest is written here. `serde` and
  `postcard` approved for this branch; no other new dependency.

### Changed

- `Serialize`/`Deserialize` for `logic::CardDefinition` and its whole closure (derived
  wherever a derive works; compiler-driven list in the report). No card definition changed
  its spelling; card/keyword/rule syntax is untouched.
- One shared interning helper for the `&'static str` id types (`KeywordId`, `RuleId`,
  `ComponentId`, `SubtypeId`, `CounterId`, `Designation`, `ArgId`, `ChoiceId`,
  `DefinitionId`, `ResultId`, `EventId`, `RestrictionId`'s two string parts):
  `terms::deserialize_name` over `datalog::Symbols::deserialize_name`, replacing the two
  hand-written copies in `ArgId`/`EventId`.
- Bounded names: callers scope a decode with `Symbols::with_name_budget(remaining, work)`;
  a name already interned is free, a new name spends the budget, names over 128 bytes and a
  host-wide cap of 32,768 new names are refused. The mill guest's host decode
  (`mtds/wasm_mill/decode.rs`) carries each `WasmMill`'s remaining budget over its whole
  life (1,024 new names at load), kept even when an answer is refused.
- Bounded depth: `sdk::DepthLimitedDeserializer` refuses container nesting past 256 (postcard
  has no limit of its own) and is used in the guest decode; accepted trees are shallow
  enough to drop/compare/hash safely.
- Types that needed more than a derive: `Keyword` (`card_text` skipped, reattached by the
  engine on read; `redundant` crosses although equality ignores it), the id types above
  (manual `Deserialize` through the shared helper; `RestrictionId` via an owned intermediate
  so its two `&'static str` parts intern too), `Comparison`'s `frogmyr::CmpOp` fields
  (serde index helpers, frogmyr outside the leash), `Duration::UntilUnattached(Entity)`
  (the existing entity-bit helpers).
- Proof (one test, `testing/cards/all_cards.rs` `test_usage`): all 415 cards of
  `testing::ALL_CARDS` and all 34 keywords of `vocabulary::terms::ALL` round-trip through
  postcard equal, cards also under the depth limit; failures name the card/keyword.
  `serde` added to `rule-engine`'s own dependencies (the depth wrapper lives there);
  the mill guest was rebuilt (30,892 bytes, was 28,363).

### Touched outside the home area

- `crates/rule-engine/Cargo.toml` + `Cargo.lock`: the `serde` workspace dependency only.
- Types another crate reads gained serde impls; no field, variant or meaning changed.
  `WasmMill` gained the `name_budget_left` field and `decode` takes `&mut self`.
- Nothing else outside `crates/vocabulary`, `crates/rule-engine`, the guest fixture, the
  manifests above and this note. `lele.toml` untouched.

### Heads-up for other branches

- A plugin card in the next job should be read in `rule-engine` under
  `Symbols::with_name_budget` with a per-plugin remaining budget (carried like
  `WasmMill::name_budget_left`) and through `sdk::DepthLimitedDeserializer`, the way
  `mtds/wasm_mill/decode.rs` reads the mill guest's answers. Plain
  `postcard::from_bytes` of guest bytes would have neither bound (only the host-wide
  32,768-name and 128-byte caps still apply).
- Two equal `Keyword`s can differ in `is_redundant()` (equality ignores it,
  `logic/keyword.rs`); bytes carry it. `DefinitionRef` equality ignores its meaning
  (bytes carry it too). Details in the job report.
- Open, not code: `frogmyr::CmpOp` has no serde impl and frogmyr was outside this job's
  leash, so `Comparison` crosses its operator as an index (field helpers in
  `logic/comparison.rs`). A serde derive in frogmyr would let the helpers go.
