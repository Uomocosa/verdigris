# VRDG015 checks a definition inside a keyword file, then the exemption goes

Seen: 2026-12-30, byability round 3 (the four keyword definitions moved beside their keywords under an exemption)
Where: `plugins/magic/vocabulary/lele.toml` (`[[rules.verdigris.definition_named.exempt]]` path `src/keywords`), `crates/verdigris-lint/mtds/definition_named/rule_check.rs`
Why: the exemption lets any `Definition::new` under `src/keywords/` pass unchecked, so an inline definition built in a keyword fn body would slip through where definitions/ files are checked for a named const, its id slug and its re-export.

Before: `src/keywords` is exempt from `definition_named` (VRDG015) with a reason pointing at `verdigris-style` §10.
After: VRDG015 accepts a named definition in a keyword file — its `DefinitionId`'s rule number belongs to the file's CR ids, its const is re-exported from `keywords/mod.rs` the way other keyword names are — and the `src/keywords` exemption in `plugins/magic/vocabulary/lele.toml` is deleted.

Seen: 2027-01-01, definitions job (M3 readable definitions). Definitions are now written with `#[definition("<rule>/<slug>")]` on a fn; the macro writes the `pub const` and its `DefinitionId`, so the old shape VRDG015 checks (`pub const NAME = Definition::new(ID, default)`, a private `ID`, a private `default`) no longer stands in `src/definitions` source. `src/definitions` is exempt from VRDG015 in `plugins/magic/vocabulary/lele.toml` (user's exception, to rewatch). The `src/keywords` exemption above was deleted in the same job: the four keyword-file definitions now use the macro too, so that exemption suppressed nothing and the linter rejects an unused exemption.

Before: `src/definitions` is exempt from VRDG015 because the `#[definition]` macro writes the const; the rule checks only the old hand-written shape, and the exemption lets any shape pass in `definitions/` files unchecked.
After: VRDG015 accepts the macro form — one `#[definition("<rule>/<slug>")]` fn per `definitions/<stem>.rs`, `slug` = stem with `_` changed to `-`, `rule` = the first CR rule number at the start of the fn's doc comment, the const re-exported from `definitions/mod.rs` — both `src/definitions` exemptions (and `src/keywords`, whose four definitions use the same macro) are deleted.
