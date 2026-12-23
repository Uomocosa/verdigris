## 2026-12-22 (attraction: Attraction deck, Visit, Space Sculptor, 717/702.159/701.51/701.52/702.158)

### Agreed with the user

- Brief-driven (kw epic, job `attraction` = survey J40 + J41 in one): a player opens
  Attractions from an Attraction deck, rolls to visit them at the precombat main phase, and
  sectors are assigned by Space Sculptor. Sources: the CR text in the brief (701.51,
  701.52, 702.158, 702.159, 703.4g, 704.5u, 717), Scryfall for the three cards' oracle text
  and Information Booth 218a's lit numbers [2, 6], and Space Beleren's rulings
  (2022-10-07, wotc) for sector assignment order and loss. No ruling contradicts the CR.

### Changed

- Vocabulary: `ZoneName::Command` + `COMMAND` (400.1), `ATTRACTION` subtype (205.3g),
  `JACE` subtype (205.3j); events `OpenAttraction` (701.51) and `RollToVisit` (701.52);
  definitions `VISIT` (702.159a) and `OPEN_AN_ATTRACTION` (701.51c, on the entering move);
  keywords `visit([lit…], effect)` (702.159) and marker `space_sculptor()` with
  `ALPHA_SECTOR`/`BETA_SECTOR`/`GAMMA_SECTOR` (702.158); `EffectKind::OpenAttraction` with
  the `open_attraction()` card-text builder.
- Rules: `r701_51a_r701_51b_r701_51c_open_attraction` (top card of the command-zone deck
  onto the battlefield under the opener, 110.2a; opening triggers read the caused move),
  `r717_4_roll_to_visit` (one seeded d6 at PrecombatMain, after lore counters per 703.4g),
  `r701_52a_roll_to_visit` (records the roll, queues visit triggers), and
  `r704_5u_sector_designations` (702.158c asks, non-sculptor controllers first; 702.158b
  removal when no sculptor remains).
- MockGame: `PlayerSetup::attraction_deck([...])` (top card first) in the new per-player
  command zone. Fixtures: Information Booth, Deadbeat Attendant, Space Beleren (its loyalty
  abilities are not modelled; see Heads-up).
- Shared fix found on the way (blocker for Visit): `eval_count_condition` now reads
  `ArgAmount`/`ArgCounter` from the trigger snapshot (`resolve_trigger_arg`), so a
  resolution-time intervening-if (608.2a) sees the trigger event's amount — the visit
  ability's lit-number check failed resolution before this. Also `Choice::Number` counts
  as found by a state-based check, so the ask queue dedupes sector asks (identical Number
  asks cannot legitimately queue twice at once; asks are answered one resolution at a time).
- Red first: the four new rule tests failed before registration (open: resource panic /
  booth missing; visit: no draw on a lit roll; sector: no designation). Exact failing lines
  and the rule table are in the job report (`report-attraction.md`).
- Checks: `just fmt`, `just lint`, check-quotes (mismatches: 0), `just clippy`, `just test`
  (exact Summary in the job report).

### Touched outside the home area

- `crates/vocabulary/src/terms/zone_name.rs` + `datalog/symbols.rs` + history recorder:
  the new `Command` zone kind every crate matches on.
- `crates/rule-engine/src/actions/choice.rs`: Number asks dedupe in the ask queue.
- `crates/rule-engine/mtds/rules/eval_count_condition.rs`: snapshot fallback above.
- `crates/rule-engine/__rules__/r601_2e_legality.rs`: Command joins the owned-zone match.
- `crates/rule-engine/src/lib.rs`, `keywords/mod.rs`, testing fixtures/registries: re-exports.

### Heads-up for other branches

- Space Beleren's loyalty abilities (+1 same-sector blocking, −1/−5 choose a sector,
  702.158d) are not modelled: loyalty activations have no fixture yet and +1 needs a
  same-sector blocking restriction. Recorded in the keyword file's `# Notes`.
- 717.6 (Astrotorium cards go to the command zone instead of other zones) and 717.2's
  deck construction/shuffle are not modelled; the Attraction deck is MockGame setup only.
- A roll to visit is announced once per controlled Attraction (same result), so each visit
  ability reads `THIS.provided(VISIT)`; `Did<RollToVisit>` is therefore per Attraction.
- 701.52 says "roll to visit" also happens outside 717.4 (Command Performance's mode);
  no card-text builder for rolling exists yet.
- Known bug (recorded, not fixed): none found in the modelled ordinary play. The rarer
  701.51c case is met by construction (the opening trigger reads the performed move).
