# verdigris-rule-engine

## 2026-12-02

### Agreed with the user

The user asked for the post-merge vocabulary follow-up: add `docs` on `src/events`, `no_tests` on
`src/events` and `src/keywords`, and drop the temporary `no_comments` exemption for events; move or
delete every test module in those folders without losing behavioural coverage. The exact
`lele.toml` change was requested in this conversation and carries the `Lele-Config-Request` trailer.

### Changed

- `chore(vocabulary): docs and no_tests for events and keywords` — adds `///` docs to all public
  event types and restriction/choice consts, removes all `#[cfg(test)]` modules from
  `crates/vocabulary/src/events/` and `src/keywords/`, and moves the behaviour tests into three
  test-only files under `crates/rule-engine/__legality_rules__/`.

### Touched outside the home area

- `crates/vocabulary/lele.toml`, `crates/vocabulary/src/events/*.rs`,
  `crates/vocabulary/src/keywords/*.rs` — shared crate, as requested by the user.
- `crates/rule-engine/__legality_rules__/event_args_tests.rs`, `event_restriction_ids_tests.rs`,
  `keyword_abilities_tests.rs` and `mod.rs` — that folder is owned by `verdigris-datalog`; the
  user explicitly directed these test moves here.

### Heads-up for other branches

- Event arg assertions and restriction-id checks now live in the three new `__legality_rules__/`
  test files; future changes to `EventArgs` derives or restriction ids should update them there.
- Keyword ability-shape tests for haste, hexproof, indestructible, reach, shroud, shadow, defender,
  flash, flying, enchant and vigilance live in `keyword_abilities_tests.rs`; the tautological tests
  for lifelink, trample, deathtouch, double strike, first strike, wither and infect were deleted.
- `crates/vocabulary/lele.toml`: `docs` now includes `src/events`, `no_tests` includes `src/events`
  and `src/keywords`, and the temporary `no_comments` exemption for `src/events` is gone.
