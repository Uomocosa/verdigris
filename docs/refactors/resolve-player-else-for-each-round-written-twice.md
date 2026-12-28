# "Resolve the player, else the `for_each` round's player" is written twice

Seen: 2026-12-28, kw8 milestone review (`report-advisor1.md`, "Refactor")
Where: `crates/rule-engine/mtds/effect_performer/attacking_player.rs:12`, `crates/rule-engine/mtds/effect_performer/perform_reference_effects.rs:77` (`BecomeAttacking`)
Why: the same fallback — resolve the reference to a player, else take the round's player when the reference is `EachPlayer` — is spelled once as `attacking_player` and again inline in the `BecomeAttacking` arm; a change to how `EachPlayer` resolves must be made in both places

Before: `context.answers.resolve(*player, context.event).and_then(|value| value.player()).or_else(|| (*player == terms::ArgRef::EachPlayer).then(|| context.players.first().copied()).flatten())` in `perform_reference_effects.rs`
After: `perform_reference_effects.rs` calls `attacking_player(performer, player, context)` for `BecomeAttacking`, as its other callers do
