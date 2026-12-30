## 2026-12-30 (c6-ripplecast: a spell cast from the library while resolving obeys effects that prohibit casting)

### Agreed with the user

- Epic c6, job `ripplecast` (brief in the orchestrator work dir): the ignored test
  `a_rippled_cast_rule_of_law_prohibits_stays_in_the_library` goes green for every
  "can't cast" effect (601.3, 608.2g, 702.60a), not only for Rule of Law. Only the
  cast being made is asked about; library cards do not become ordinary cast
  candidates. The four restrictions the effect itself waives stay waived.

### Changed

- `crates/rule-engine/mtds/pending_free_cast/prohibited_reasons.rs`: when the solver
  returns no verdict (`None`, e.g. a card revealed from a library, which the solver
  does not project as a cast candidate), the same question for this one cast goes
  to `rust::Evaluator::illegal_reasons_in_form` instead of returning no reasons.
  The waived list (priority, sorcery timing, not in hand, not owned) is applied to
  either verdict. The debug log now names who was asked (`asked`) and says a
  library card is checked against "can't cast" effects.
- `crates/rule-engine/__comprehensive_rules__/r701_20a_reveal_top.rs`: the
  `# Notes` paragraph on casts from the library corrected (the evaluator fallback,
  and a prohibited rippled card is still offered in the pick but choosing it casts
  nothing and the card goes on the bottom); the known-bug test is un-ignored.

### Touched outside the home area

- None beyond the two files above. No type another crate reads changed.

### Heads-up for other branches

- Every cast during resolution now gets a verdict even when the solver has no row
  for the card (library, and any other zone the solver does not project): cascade,
  suspend, rebound, madness and the reveal casts share `prohibited_reasons`, so a
  "can't cast" restriction on `Cast` (Rule of Law, epic 702.50b) now stops those
  casts too instead of slipping through on a `None`.
