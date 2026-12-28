# Where `put_rest_after_cast` lives is the user's decision

Seen: 2026-12-28, advisor review of the follow-up refactor (report-advisor1.md, Refactor 3)
Where: crates/rule-engine/src/stack/__bevy_systems__/put_rest_after_cast.rs:12 (the system, no CR quote); registered at crates/rule-engine/mtds/rules_plugin/resolution_actions_pipeline.rs:57
Why: the system performs the "then put..." part shared by 701.13a (exile) and 701.20a (reveal), so it acts as a rule system, but it sits outside `__comprehensive_rules__/` and carries no CR text. Lint is green only because VRDG006 checks names, while its text says every rule system lives in `__comprehensive_rules__/` or `__keywords__/`. Keeping it where it is is allowed by the brief that created it, so this is unclear, not settled.

Before: shared system in `src/stack/__bevy_systems__/`, registered once in the pipeline.
After: the user's decision, both options named — (a) keep it in `src/stack/__bevy_systems__/` as a shared non-rule system; or (b) move it to a rule file for 608.2g ("the currently resolving spell or ability continues to resolve") in `__comprehensive_rules__/`, quoting that rule. Either way the verdigris-linter-rules skill should then say where a system shared by two rules goes.
