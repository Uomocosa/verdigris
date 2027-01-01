## 2027-01-01 (rules-list: 119.3 is `rules![lose_life, gain_life]`)

### Agreed with the user
- Both life rules are joined in the rule file with `rules![..]`.

### Changed
- This commit: `verdigris_plugin::{rules, RuleList, ListedRule}`, new rule shapes `Fn() -> RuleList` and `Fn(&G, E) -> Outcome` (120.3c). `Events::once_per` and `Outcome::plus` are deleted.
- A listed rule takes its event by reference (`&LoseLife`): by value, clippy refuses it, as the event is not consumed.
- `life_rule` stays: it reads the two life messages for the list, which a generic wrapper would have to do as well.
- The WASM guest keeps a read's answer when the same filter is asked a second time in one call, so per-event rules don't reach the 100-read limit.

### Touched outside the home area
- `crates/plugin`, `crates/rule-engine` wiring.

### Heads-up for other branches
- `r119_3_life_loss` is `r119_3_life`. A WASM 704.5f with the test fuel (1,000,000) reaches about 65 creatures; names in each answer are the largest cost.
