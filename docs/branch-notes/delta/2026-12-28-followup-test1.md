## 2026-12-28 (followup-test1: test job for the follow-up helpers refactor)

### Agreed with the user

- Test job for the followup refactor (milestone start `eabda321`): run the whole fast
  suite, prove the refactor changed no behaviour, and fix what it broke without
  changing any test's behaviour asserts.

### Changed

- `crates/rule-engine/mtds/rules_plugin/resolution_pipeline.rs`: the `test_usage`
  system-count pin goes from 140 to 139, with the message naming the one shared
  put-rest-after-cast system for 701.13a and 701.20a in place of their two separate
  after-cast systems. That is the refactor's intended structure (one shared system
  registered once, `resolution_actions_pipeline.rs:57`), not a behaviour change:
  every behaviour test in the suite passes unchanged.
- No production code changed. First `just test` run: 3340 passed, this one count pin
  failed (`left: Some(139), right: Some(140)`). After the pin fix, the second full
  run is green: `Summary [ 100.169s] 3341 tests run: 3341 passed, 76 skipped`.

### Touched outside the home area

- Only the one test file above. No type another crate reads changed.

### Heads-up for other branches

- The resolution pipeline now has 139 systems, not 140 (the shared after-cast system
  replaced two). Anything counting systems must use 139.
- Ignored known bugs re-run once: of the 37 `known bug:` tests in verdigris-rule-engine,
  36 still fail as recorded. The one that passes,
  `game::keyword_tests::aura_swap::aura_swap_cannot_exchange_an_aura_its_controller_does_not_own`
  (`crates/rule-engine/tests/keywords/aura_swap.rs:159`), is recorded there as passing
  for the wrong reason (the Aura is not attached, so the exchange fails either way);
  it was not re-enabled. Its setup fix (attached Aura owned by the opponent) is still
  owed.
- No test in the final suite run took over 60 s.
