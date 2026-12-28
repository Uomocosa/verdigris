# Move `put_rest_after_cast` to a 608.2g rule file

Seen: 2026-12-28, advisor review of the follow-up refactor (report-advisor1.md, Refactor 3)
Decided: 2026-12-28, the user: move it to a 608.2g rule file, not now
Where: crates/rule-engine/src/stack/__bevy_systems__/put_rest_after_cast.rs:12 (the system, no CR quote); registered at crates/rule-engine/mtds/rules_plugin/resolution_actions_pipeline.rs:57
Why: the system performs the "then put..." part shared by 701.13a (exile) and 701.20a (reveal), so it acts as a rule system, but it sits outside `__comprehensive_rules__/` and carries no CR text. Lint is green only because VRDG006 checks names, while its text says every rule system lives in `__comprehensive_rules__/` or `__keywords__/`. The brief that created it allowed keeping it where it is; the move is recorded here for later.

Before: shared system in `src/stack/__bevy_systems__/`, registered once in the pipeline.
After: move it to a rule file for 608.2g in `crates/rule-engine/__comprehensive_rules__/`, named by the repo's pattern (`r608_2g_<slug>.rs`), whose doc comment quotes 608.2g from `docs/MagicCompRules-20250919.txt` ("the currently resolving spell or ability continues to resolve"). The verdigris-linter-rules skill should then say where a system shared by two rules goes.
