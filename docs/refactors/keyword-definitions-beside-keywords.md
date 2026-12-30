# A keyword's own definitions live beside the keyword

Seen: 2026-12-30, byability job (the move was done and reverted there)
Where: `crates/vocabulary/src/definitions/{exploits_a_creature,mutates,roll_to_visit,championed}.rs`, `crates/vocabulary/src/keywords/r702_110a_exploit.rs`, `r702_140a_mutate.rs`, `r702_159a_visit.rs`, `r702_72a_r702_72b_r702_72c_champion.rs`, `crates/verdigris-lint/mtds/definition_named/rule_check.rs`
Why: a keyword's defined term is read in two places (its keyword file's `# Notes` point at the definition file and back), so the CR sentence and the gap notes live apart; VRDG015 flagging every `Definition::new` outside `definitions/` is what keeps them apart.

Before: `EXPLOITS_A_CREATURE` sits in `definitions/exploits_a_creature.rs`; the exploit keyword file's Notes point there.
After: each definition sits in its keyword's file with its quote, `# Notes`, id and private meaning fn; VRDG015 accepts a named definition in a keyword file (const name and `DefinitionId` slug checked against the file's CR ids) the way it checks `definitions/<stem>.rs` today.
