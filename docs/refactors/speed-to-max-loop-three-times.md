# Reaching max speed is written three times

Seen: 2026-12-27, kr5 fix1 (advisor milestone review 1)
Where: `crates/rule-engine/__comprehensive_rules__/r702_179d_speed_increases.rs:304`, `:388`, `:478` (the three max-speed tests at `:270`, `:353`, `:435`)
Why: the same ~17-line advance — end both turns, then `pass_to(MAIN_1)` up to three times with up to four priority passes or ticks per turn — is copied into all three tests, so a change to how a turn advances must be made in three places, and the copies can drift.

Before: `game.play([p1.end_turn(), p2.end_turn()])?; for _ in 0..3 { … pass_to(MAIN_1) … for _ in 0..4 { … pass_priority()/tick() … } }` (×3)
After: one test-local helper (`advance_to_p1s_next_main(&mut game, p1, p2)?`) called by all three tests — or, if the user agrees to that builder word, a `MockGame` starting speed.
