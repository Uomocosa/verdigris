use magic_engine::prelude::*;
use verdigris_plugin::Waiting;

/// 507.1. First, if the game being played is a multiplayer game in which the active player’s
/// opponents don’t all automatically become defending players, the active player chooses one of
/// their opponents.
///
/// That player becomes the defending player.
///
/// This turn-based action doesn’t use the stack. (See rule 506.2.)
///
/// # See also
///
/// 506.2a During the combat phase of a multiplayer game, there may be one or more defending
/// players, depending on the variant being played and the options chosen for it. Unless all the
/// attacking player’s opponents automatically become defending players during the combat phase,
/// the attacking player chooses one of their opponents as a turn-based action during the
/// beginning of combat step. (Note that the choice may be dictated by the variant being played or
/// the options chosen for it.) That player becomes the defending player. See rule 802, “Attack
/// Multiple Players Option,” rule 803, “Attack Left and Attack Right Options,” and rule 809,
/// “Emperor Variant.”
pub fn r507_1_choose_defending_player(game: &Game) -> Result<Outcome, Waiting> {
    let Some(attacking_player) = game.active_player() else {
        return Ok(Outcome::nothing());
    };
    let opponents = game.opponents_of(attacking_player.id);
    if opponents.is_empty() {
        return Ok(Outcome::nothing());
    }
    let chosen = game.ask_one_of(ChoiceId("507.1"), attacking_player.id, &opponents)?;
    Ok(Outcome {
        actions: vec![Action::becomes(chosen.0, DefendingPlayer::ID, true)],
    })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use verdigris_rule_engine::BATTLEFIELD;
    use verdigris_rule_engine::CHOOSE_DEFENDING_PLAYER;
    use verdigris_rule_engine::actions;
    use verdigris_rule_engine::players;
    use verdigris_rule_engine::plugins;
    use verdigris_rule_engine::testing::*;
    use verdigris_rule_engine::turns;

    #[test]
    fn the_active_player_chooses_one_opponent_as_the_defending_player() -> TestResult {
        let (mut game, [p1, p2, p3]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1,
                P2.active().battlefield([GRIZZLY_BEARS]),
                P3.battlefield([GRIZZLY_BEARS]),
            ]);
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p2.pass_to(turns::Step::BeginningOfCombat),
            p1.pass_to(turns::Step::BeginningOfCombat),
            p3.pass_to(turns::Step::BeginningOfCombat),
        ])?;
        let Some(actions::Choice::Pick(choice)) = game.pending_choice() else {
            panic!("expected a pick choice");
        };
        assert_eq!(choice.id, CHOOSE_DEFENDING_PLAYER);
        assert_eq!(*choice.player, Entity::from(p2));
        game.play([p2.choose_defending_player(p3)])?;
        game.play([
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.pass_to(turns::Step::DeclareAttackers),
            p3.pass_to(turns::Step::DeclareAttackers),
            p2.declare_attackers([bears]),
        ])?;
        game.play([
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_to(turns::Step::CombatDamage),
            p3.pass_to(turns::Step::CombatDamage),
        ])?;
        game.play([p2.pass_priority(), p3.pass_priority(), p1.pass_priority()])?;

        assert_eq!(game.life(p3), 18);
        assert_eq!(game.life(p1), 20);
        Ok(())
    }

    #[test]
    fn a_player_who_has_lost_cannot_be_chosen_as_the_defending_player() -> TestResult {
        use verdigris_rule_engine::players::DefendingPlayer;

        let (mut game, [p1, p2, p3, p4]) = MockGame::new([P1, P2, P3, P4.life(0)]);
        game.act(p1, actions::Action::Choose(vec![p4.into()]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::NothingToChoose {
                player: players::PlayerId(Entity::from(p1))
            }),
        );
        game.play([
            p1.pass_to(turns::Step::BeginningOfCombat),
            p2.pass_to(turns::Step::BeginningOfCombat),
            p3.pass_to(turns::Step::BeginningOfCombat),
            p4.pass_to(turns::Step::BeginningOfCombat),
        ])?;
        assert!(game.has_lost(p4));
        let Some(actions::Choice::Pick(choice)) = game.pending_choice() else {
            panic!("expected a pick choice");
        };
        assert_eq!(choice.id, CHOOSE_DEFENDING_PLAYER);
        assert_eq!(*choice.player, Entity::from(p1));
        game.act(p1, actions::Action::Choose(vec![p4.into()]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: players::PlayerId(Entity::from(p1)),
                why: actions::ChoiceWhy::NotAllowed(p4.into()),
            })
        );
        assert!(!game.has::<DefendingPlayer>(p4));
        Ok(())
    }

    #[test]
    fn the_active_player_chooses_a_defending_player_from_wasm() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "507.1",
                &wasm_guest_bytes("magic_rules_wasm").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2, p3]) = MockGame::builder()
            .plugins(&[wasm_plugin])
            .turn(2, turns::Step::PrecombatMain)
            .players([P1, P2.active(), P3]);
        assert_eq!(
            game.plugin_error(),
            None,
            "507.1 must load as a WASM replacement"
        );
        game.play([
            p2.pass_to(turns::Step::BeginningOfCombat),
            p1.pass_to(turns::Step::BeginningOfCombat),
            p3.pass_to(turns::Step::BeginningOfCombat),
        ])?;
        game.play([p2.choose_defending_player(p3)])?;
        game.play([p2.pass_priority(), p3.pass_priority(), p1.pass_priority()])?;
        assert!(game.has::<players::DefendingPlayer>(p3));
        Ok(())
    }
}
