# r502_1's at_this_untap hand-writes the names-the-active-player check

Seen: 2026-12-29, c6 triggers job adding `Players::names_active`
Where: crates/rule-engine/__comprehensive_rules__/r502_1_phasing.rs (`at_this_untap`), crates/rule-engine/src/players/players.rs (`names_active`)
Why: the match on `logic::Players` (All/You/Opponents against the active player) duplicates the check r603_4/r603_7 now share; its `All` arm is unconditional, while `names_active` also requires the active player to be in turn order, so unifying needs that edge checked first (its caller passes `Game::active_player()`, still in the game).

Before: `at_this_untap` matches `All => true`, `You => controller == active_player`, `Opponents => controller != active_player`.
After: `players.names_active(who, controller, active_player)` once the `All`/turn-order edge is shown unreachable or acceptable.
