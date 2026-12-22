# 2026-12-22 faceenter: entering with a face (712.13, 712.14a)

## 2026-12-22 (faceenter: MoveToZone.enters_face; daybound enters transformed, 702.145b)

### Agreed with the user

- Brief `kw/faceenter` (plan J-A of `report-plan-faceforms.md`, narrowed):
  only the entering face this job, no new `CastForm` variant (it comes
  with its first user); `MoveToZone` says which face enters; a daybound
  card cast at night enters with its back face up (702.145b, 712.14a),
  replacing enter-front-then-transform.

### Changed

- `events::MoveToZone` gains `enters_face: Option<terms::Face>`
  (`None` = default: stack face for a resolving spell, 712.13; front
  face from any other zone, 712.14); every literal passes `None`.
- New `EnteringModification::EntersFace(Face)` (614.1c `Modify` arm in
  `MoveToZone::modified`, `card_text::statics::enters_with_face`
  builder); `ReplacementStep::of` maps `EntersFace(Back)` to
  `BackFaceUp` (616.1d).
- `enter_battlefield` applies the move's face (explicit `enters_face`,
  else stack face, else front) to the entering permanent.
- `r400_6_move_to_zone`: `enters_face == Some(Back)` on a card that
  isn't double-faced skips the move, no `Did` (712.14a stays).
- Daybound's first static ability in its keyword file: a `Modify` on
  the move to the battlefield, `when` battlefield & night, entering
  with the back face up — so a daybound card cast (or put) onto the
  battlefield at night enters transformed and 702.145c no-ops for it.
  New condition atom `Condition::DayNightIs` (+ `day_night_is`
  builder, `Rules::day_night` query, eval arm; solver translation is
  a recorded gap).
- Test: `r702_145c` cast-at-night test now asserts exactly one
  `Did<Transform>` in the whole scenario (the permanent already on
  the battlefield when it became night), the cast one entering back
  face up with no transform.

### Touched outside the home area

- `terms/entering_modification.rs`, `card_text/{statics,conditions,mod}.rs`,
  `logic/condition.rs`, `mtds/condition/unsupported.rs` (new
  modification, builder, condition atom).
- `mtds/rules/eval_with_proposal.rs`, `src/rules/{rules,mod}.rs`,
  `src/testing/__queries__/sample.rs` (condition eval + gap sample).
- `r614_1a_r614_5_r616_1_replacement_effects.rs` (616.1d step),
  `mtds/zone_lookup/enter_battlefield.rs` (entering face).
- ~29 files: one `enters_face: None` line per `MoveToZone` literal.

### Heads-up for other branches

- Producers that put a card onto the battlefield transformed
  (Disturb, Craft, MTMTE) set `enters_face: Some(Face::Back)` on
  their `MoveToZone` (or grant `EntersFace` as a `Modify`); the
  pipeline and `enter_battlefield` do the rest.
- Known differences recorded in `r400_6_move_to_zone` `# Notes`:
  712.13a (front-on-stack spell entering transformed with an
  instant/sorcery back face goes to the graveyard) and 712.14b
  (modal front face not a permanent stays) are not modelled; no pool
  card reaches either (grep: no modal DFC fixture; only Tavern
  Ruffian enters transformed, back face is a creature).
- Tokens entering with an explicit face are not handled (the stack
  face re-apply stays non-token only).
