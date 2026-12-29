# `shared_question` infers from candidate sets which asks belong together

Seen: 2026-12-25, advisor report 1 (Refactor, `shared_question` bullet)
Seen: 2026-12-29, c6 test job — left whole for milestone 2 (the `commander` job in plan.md), because it changes behaviour
Where: crates/rule-engine/mtds/ask_queue/shared_question.rs:7 (joins at :40-46: same player and id, `min == 0`, non-empty disjoint candidates); crates/rule-engine/mtds/choice/first_queued.rs:31-35 (a joined question's `source` becomes `None` when the picks' sources differ)
Why: joining is guessed from the candidate sets, not marked by the asker. Two unrelated asks with disjoint candidates merge into one question and lose their `source`, which devour and enlist need. Only the asks meant to merge (`MAY`, crates/rule-engine/src/constants.rs:52; the 903.9a commander choice, crates/rule-engine/__comprehensive_rules__/r903_9a_commander_returns_to_command_zone.rs:14) should join.

Before: `let joins = next.player == first.player && next.id == first.id && next.count.min == 0 && !candidates.is_empty() && allows_all(next) && offered.is_disjoint(candidates);`
After: an ask carries (or the id names) that it may share a question, and only those ids join; `source` is never dropped by inference.
