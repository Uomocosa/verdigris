## 2026-12-23 (rationale: RATIONALE #15 says CR terms are named consts, other phrases compose with `&`)

### Agreed with the user
- Plan decision D1: a CR-defined term gets a named `pub const`; anything else is composed from named pieces with `&`.

### Changed
- `.opencode/skills/verdigris-style/references/RATIONALE.md` #15: rule amended to D1; the "never builds inline" guard kept.
- `.opencode/skills/verdigris-style/references/SMELLS.md` "An inline definition": now says raw event conditions instead of named pieces combined with `&`.
- `.opencode/skills/verdigris-linter-rules/SKILL.md` VRDG015 entry: same wording as #15.
- VRDG015 summary/why/fix in `crates/verdigris-lint/src/rules/definition_named.rs:14-22`: strings rewritten to match amended #15 (no logic). 12 `lele.toml` files: the `# VRDG015` summary comment line replaced with the user-approved text (comment only). Summary shortened to the user-approved sentence; `just lint` green.

### Touched outside the home area
- None (skill files only; `.opencode/` is shared skill text).

### Heads-up for other branches
- Parameterised helpers such as `last_counter_removed(kind)` are allowed by the amended #15 as composed pieces.
- `SMELLS.md` "An inline definition" still shows `LAST_TIME_COUNTER_REMOVED` as the good example; change it when that const is removed.
