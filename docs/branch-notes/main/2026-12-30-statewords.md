## 2026-12-30 (statewords: a state has one word, used everywhere)

### Agreed with the user

A state of an object has one word, the card word (`tapped()`, `token()`, `attacking()`,
`card()`, …), used everywhere — in cards and in engine code. `has::<C>()` /
`points_to::<C>(..)` live inside such a word's definition, and where no word exists yet.
`token()`, `attacking()` and `card()` existed twice (free function and `Filter` method);
the free function stays, the method goes.

### Changed

- Production sites that spelled a state with `has::<C>()` where a word says the same thing
  now use the word: `!tapped()` in `r601_2e_legality`, `tap_others_choice` and the datalog
  solver (its `Solver::untapped()` helper is gone), `ArgId::is_a(permanent())` /
  `is_a(tapped())` / `is_a(commander())` in the cast/attack/block/sacrifice restrictions,
  and `conditions::controlled_by(..)` in `RestrictionFilter`.
- Removed `Filter::token()`, `Filter::card()` and `Filter::attacking()`; their bodies moved
  into the free `card_text::token()`, `card_text::card()` and `card_text::attacking()`, and
  every caller (vocabulary, rule-engine, tests touched anyway) now calls the free word.
- Bug fix (601.2e): a `ReturnToHand` casting cost no longer gets "tapped" added by the
  engine. Only web-slinging (702.188a) says tapped, and its filter already writes
  `tapped()`. New test card Devour in Flames ("As an additional cost to cast this spell,
  return a land you control to its owner's hand") pays with an untapped land; the scenario
  was red before the fix (`CannotPay`) and is green after. Web-slinging's own tests stay
  green, including "no tapped creature ⇒ not offered".
- Known bug recorded, not fixed: a mandatory additional cost has no carrier (118.8,
  118.8b). Devour in Flames' cost is mandatory but every additional cost today rides an
  optional `additional_cost(..).may(..)` carrier, so declining casts it free. The scenario
  is an ignored test in `r601_2e_legality.rs` and the rule file's `# Notes` quote 118.8/118.8b.
- `component_table.rs`: two constructors (`Self::state::<C>()`, `Self::relation::<C>()`),
  one line per component; its test keeps only the checks that can fail (no two entries
  share an id; an unknown id has no entry).
- `verdigris-vocabulary` skill states the one-word-per-state rule beside the constants rule.

### Touched outside the home area

- `.opencode/skills/verdigris-vocabulary/SKILL.md` (the rule, two lines).
- Public API other crates read: `Filter::token()`, `Filter::card()` and
  `Filter::attacking()` no longer exist; use `card_text::token()` etc.
  `Solver::untapped()` (crate-private) is gone.

### Heads-up for other branches

- Left with `has::<C>()` / `points_to::<C>(..)`, deliberately: bare `Creature` in the
  attack/block/activate restrictions (`creature()` also says permanent + card type),
  `SummoningSick` (there is no positive word; only its negation
  `under_your_control_since_turn_began()`), `Blocking` in 510.1c (`creature_blocking(..)`
  also says creature), `RegenerationShield` in 701.19a (no word exists yet), and the
  definitions of the words themselves. `ArgId::is::<C>()` remains the generic spelling.
- Other free-function/`Filter`-method pairs were not changed (counts in the job report):
  `permanent`, `spell`, `controlled_by`, `owned_by`, `card_type`, `color`, `subtype`,
  `supertype`, `enchanted`, `equipped`, `blocking_or_blocked_by`.
