## 2026-12-27 (skill: write the verdigris-testing skill)

### Agreed with the user

Plan `2026-12-27-tests-refactor-7` part A, text only: one new repo skill
`verdigris-testing` as the only home for test rules, taking over
verdigris-style §3, §4 (tests) and §6, rules-style §15, and AGENTS rules 6-8,
plus the no-new-code rules T3, T8 and one game per test.

### Changed

- `.opencode/skills/verdigris-testing/SKILL.md`: new skill (uncommitted in
  this checkout; the orchestrator commits it).
- `.opencode/skills/verdigris-style/SKILL.md`: §3, §4 and §6 are now one-line
  pointers to `verdigris-testing` (headings kept, so section numbers do not
  move); §0 load list gains `verdigris-testing`.
- `.opencode/skills/verdigris-rules-style/SKILL.md`: §0 item 4 now points to
  `verdigris-testing` (there was no §15 section; it pointed at
  verdigris-style §6).
- `AGENTS.md`: rules 6, 7, 8 are now one-line pointers keeping their numbers
  and core sentence; the Code style load list gains `verdigris-testing`.
- `.opencode/skills/verdigris-linter-rules/SKILL.md`: VRDG005/VRDG008
  citations now name `verdigris-testing` §3/§1 instead of verdigris-style
  §4/§3.
- Round 2 (user-approved): `verdigris-testing` §4 scopes red-first to bug
  fixes (reuse order for every test; other tests written with the code, run
  in the milestone's test job); verdigris-style §6 heading retitled to match;
  §3 now also says keyword files have no tests (the refreshed line).

### Touched outside the home area

The four files above are outside any `crates/` home area; no Rust file, no
`lele.toml`, no type another crate reads.

### Heads-up for other branches

Test rules moved (one commit-gate sentence from verdigris-style §6 stayed
out, per the brief: when tests run lives in AGENTS "How to iterate").
Round 2 change of meaning, user-approved: red-first now applies only to bug
fixes. Cite `verdigris-testing` for test rules now.
