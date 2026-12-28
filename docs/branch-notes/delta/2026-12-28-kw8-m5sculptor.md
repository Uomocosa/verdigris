## 2026-12-28 (kw8-m5sculptor: space sculptor writes its state-based action)

### Agreed with the user

- Plan batch 11, marker row "space sculptor" (702.158, 704.5u): the keyword file
  says what its rules text says instead of being an empty marker, and the engine
  reads what is written, not the keyword's id. New public names within the plan
  no longer need the user's yes (worker-env update, 2026-12-28); each is listed
  in the job report with a call site.

### Changed

- `space_sculptor()` now writes `choose_sector_designation([ALPHA_SECTOR,
  BETA_SECTOR, GAMMA_SECTOR])` (702.158c) instead of an empty body.
- New carrier, following the `TurnBased`/`Targets` precedents:
  `terms::SectorChoice` (`terms/sector_choice.rs`), `Modification::SectorChoice`
  (`terms/modification.rs:80`), builder `choose_sector_designation`
  (`card_text/effects/sector_choice.rs:4`), collected into
  `Characteristics.sector_choices` (`cards/characteristics.rs:29`,
  `with_keyword_abilities.rs:44`).
- `r704_5u_sector_designations` no longer looks up `keywords::space_sculptor().id`:
  sculptors are permanents whose characteristics carry a written sector choice, and
  the designations offered are the written ones (`written_sectors`, r704_5u:30).
  The three designations of 702.158b are named in that file only for the removal
  pass, when no sculptor remains to write them (702.158b).

### Touched outside the home area

- `crates/vocabulary/mtds/modification/stamp_instance.rs`,
  `crates/rule-engine/mtds/characteristics/from_printed.rs`,
  `crates/rule-engine/mtds/rules/characteristics_in_form.rs`,
  `crates/rule-engine/src/rules/rule_registry.rs`,
  `crates/rule-engine/mtds/rule_registry/keyword_restriction_ids.rs`,
  `crates/rule-engine/src/effects/mod.rs`: the new `Modification` variant's
  exhaustive-match arms and the new `Characteristics` field. No other crate reads
  a changed type; `SectorChoice`/`sector_choices`/`choose_sector_designation` are new.

### Heads-up for other branches

- A granted space sculptor counts exactly as before (702.158b): granted keywords
  land in `Characteristics.sector_choices` through `with_keyword_abilities`.
- Unchanged, recorded: the double-ask known bug (an answered creature is asked
  again before its designation is applied) — ignored test
  `crates/rule-engine/tests/keywords/space_sculptor.rs:5`, `# Notes` in
  `r704_5u_sector_designations.rs:92`. Space Beleren's loyalty abilities remain
  unmodelled (no loyalty activations, no same-sector blocking restriction).
