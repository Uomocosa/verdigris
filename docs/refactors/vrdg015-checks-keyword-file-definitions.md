# VRDG015 checks a definition inside a keyword file, then the exemption goes

Seen: 2026-12-30, byability round 3 (the four keyword definitions moved beside their keywords under an exemption)
Where: `plugins/magic/vocabulary/lele.toml` (`[[rules.verdigris.definition_named.exempt]]` path `src/keywords`), `crates/verdigris-lint/mtds/definition_named/rule_check.rs`
Why: the exemption lets any `Definition::new` under `src/keywords/` pass unchecked, so an inline definition built in a keyword fn body would slip through where definitions/ files are checked for a named const, its id slug and its re-export.

Before: `src/keywords` is exempt from `definition_named` (VRDG015) with a reason pointing at `verdigris-style` §10.
After: VRDG015 accepts a named definition in a keyword file — its `DefinitionId`'s rule number belongs to the file's CR ids, its const is re-exported from `keywords/mod.rs` the way other keyword names are — and the `src/keywords` exemption in `plugins/magic/vocabulary/lele.toml` is deleted.
