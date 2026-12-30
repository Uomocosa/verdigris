## 2026-12-30 (customcard: a card written in a WASM plugin is played in a game)

### Agreed with the user

The design in the brief (`brief-customcard.md`, decided): the plugin hands its cards over once at
load as postcard bytes of `CardDefinition`s, read through the depth limit and name budget of
`8ceba1cd`; afterwards the engine never calls the plugin for them. Landed on `plugin-sdk-trial`,
never `main`, never `origin` (user-approved experiment, 2026-12-30).

### Changed

Merge of `main` into `plugin-sdk-trial` in its own commit (`07ca8673`, conflicts: none textual;
`Filter::supertype` call sites in the trial's `Game::all`/`ask` tests updated to main's
`card_text::supertype` word). Then one feat commit: guest fixture
`crates/rule-engine/tests/fixtures/wasm_cards_guest/` (Moss Librarian, Quiet Lantern; committed
`custom_cards.wasm`, 82,584 bytes; `Cargo.lock` seeded from the mill guest because the pinned
serde is yanked), host `sdk::WasmCards` beside `WasmMill` sharing `sdk::WasmGuest` (module load +
call), entity refusal while reading in vocabulary's three entity deserializers, element/hint
bounds in `DepthLimitedDeserializer::from_limits`, `MockGame` name lookup (`exactly_named`).
The scenario test is recorded as a known bug (below), not passing.

### Touched outside the home area

`crates/rule-engine/__comprehensive_rules__/r601_2a_cast.rs`: a `# Notes` paragraph recording the
known bug (this job's leash allows `crates/rule-engine`; the note is the AGENTS rule-12 record).
Public API other crates/branches read: `vocabulary::terms::deserialize_entity::{refusing_real_entities, refusal_note}`,
`sdk::{WasmCards, WasmGuest, MAX_PLUGIN_CARD_BYTES, MAX_PLUGIN_CARDS}`,
`DepthLimitedDeserializer::from_limits` (renamed from the draft `with_limits` for LELE036), and
MockGame's `exactly_named`/`matching_named` + `CardQuery::ByName`. No `lele.toml`, justfile, hook
or dependency change; no existing card or card word changed.

### Heads-up for other branches

Cards now cross from a guest and play as data, but casting a loaded Moss Librarian from a hand
that also holds the loaded Quiet Lantern is rejected `CannotCast` in the first-built game (each
card alone casts; both native twins cast from one hand). Recorded as a known bug in
`r601_2a_cast.rs` # Notes and as an ignored test in `sdk/wasm_cards.rs`; suspects are
`mtds/solver/push_cast_actions.rs` (program built from the first candidate) and first-game/global
legal-actions state. Also: a plugin card naming a real entity is refused while reading
(`Entity::PLACEHOLDER` still reads, as cipher/suspend legitimately use it), and plugin card bytes
are bounded at 262,144 bytes / 32 cards / 65,536 elements per decode.
