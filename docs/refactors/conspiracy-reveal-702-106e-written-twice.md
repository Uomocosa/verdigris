# 702.106e's conspiracy reveal is written in both r104_1 and r800_4a

Seen: 2026-12-29, c6 advisor2 review (Refactor 2), confirmed in this job
Seen: 2026-12-30, onetext job — only the `REVEAL_CAUSE` constant was deduped (`REVEAL_CONSPIRACY`); the reveal loop itself is still written twice, so this refactor stands
Where: `crates/rule-engine/__comprehensive_rules__/r104_1_game_ends.rs:13,45` and `crates/rule-engine/__comprehensive_rules__/r800_4a_priority_of_a_player_who_left.rs:17,71` (same `REVEAL_CAUSE`, same trace target, same reveal of a leaving player's face-down conspiracies)
Why: 702.106e is one CR sentence with two moments (a player leaves; the game ends), but its reveal is implemented twice, so a change to the reveal (cause id, designation handling, who counts as controlling) must be made in both places and can drift.

Before: the reveal loop copied into `r104_1_game_ends` and into `r800_4a_priority_of_a_player_who_left`.
After: one 702.106e rule file holding the reveal system, used by both `r104_1` and `r800_4a`. [rule unclear: verdigris-linter-rules — the file/id mapping for a keyword sentence shared by two game-ending rules needs that skill's answer first]
