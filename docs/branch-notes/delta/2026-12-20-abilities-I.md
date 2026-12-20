## 2026-12-20 (abilities I: face down clears every ability list)

### Agreed with the user
- Job I of the abilities plan, after A/C1/C2/D/E: the 1b face-down step empties every
  ability list (708.2), not only triggered. `Rules::continuous_abilities` must keep
  equalling `characteristics(entity, false).continuous_abilities`.
- AGENTS.md rule 12: a rarer wrong case is recorded, not chased.

### Changed
- `mtds/characteristics/with_face_down.rs`: clears activated, continuous and
  replacement abilities and `spell_ability` in addition to triggered (which it
  already cleared). Listed keywords are still set as the keyword list, so their
  abilities expand after 1b in `with_keyword_abilities`; later-layer effects still
  apply on top. Extended its `test_usage`: Hateflayer (activated), Always Watching
  (continuous), Felidar Sovereign (triggered), a seeded replacement and Lightning
  Bolt (spell ability) all clear; listed ward expands to one triggered ability.
- `mtds/rules/continuous_abilities.rs` (test only): new
  `face_down_knight_has_no_continuous_abilities` test casts Cyber Conversion on Knight
  of Grace and asserts the shortcut equals `characteristics` and both are empty.
  No production change to the shortcut: it already delegates to `characteristics`
  when face down, when a Characteristic effect is on the entity, or when a printed
  keyword carries a Characteristic modification.
- `__rules__/r708_2a_r708_2b_turn_face_down.rs` `# Notes`: updated for the cleared
  lists; keyword counters recorded as not modelled (122.1b/613.1f).

### Touched outside the home area
- None beyond the job's files. `with_layered.rs` untouched (job B in parallel).

### Heads-up for other branches
- Job B: `Layered::GainAbilities` arrives as a `Characteristic` modification, so the
  shortcut's changed-by-an-effect delegate covers it; a direct continuous grant
  through that variant will not diverge from `characteristics`. Keyword counters
  (613.1f) are a known gap in both answers, recorded in the r708 Notes.
