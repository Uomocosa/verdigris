use bevy::prelude::{Commands, MessageReader, Query};

use crate::BATTLEFIELD;
use crate::Did;
use crate::EXILE;
use crate::GRAVEYARD;
use crate::STACK;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::zones;

/// 400.7j If an effect causes an object to move to a public zone, other parts of that effect can
/// find that object. If the cost of a spell or ability causes an object to move to a public zone,
/// that spell or ability’s effects can find that object.
///
/// # See also
///
/// 400.7. An object that moves from one zone to another becomes a new object with no memory of, or
/// relation to, its previous existence. This rule has the following exceptions.
///
/// # Notes
///
/// 603.7d If a spell creates a delayed triggered ability, the source of that delayed triggered
/// ability is that spell. The controller of that delayed triggered ability is the player who
/// controlled that spell as it resolved.
///
/// The follow-up runs with the moved object’s controller when it has one (a spell on the stack
/// carries its caster as its controller), falling back to its owner. A `Modes` follow-up is
/// not performed here (the performer does nothing for `Modes`, `kind_and_targets`):
/// `r608_2_r608_2c_resolve` returns it as the resolving spell's next instruction, where
/// `expand_mode` follows the next chosen mode (700.2).
pub fn r400_7j_perform_follow_up_on_moved_object(
    mut moves: MessageReader<Did<events::MoveToZone>>,
    mut commands: Commands,
    left_zones: Query<&zones::LeftZone>,
    owners: Query<&cards::Owner>,
    controllers: Query<&cards::Controller>,
    answers: rules::Rules,
) {
    for moved in moves.read() {
        let Some(follow_up) = &moved.then else {
            continue;
        };
        if follow_up.modes().is_some() {
            bevy::log::debug!(
                target: "verdigris::700.2",
                "a modal follow-up on a moved object: resolution resumes the modes itself"
            );
            continue;
        }
        let public_zone = answers.zones.contains(BATTLEFIELD, moved.to)
            || answers.zones.contains(EXILE, moved.to)
            || answers.zones.contains(GRAVEYARD, moved.to)
            || answers.zones.contains(STACK, moved.to);
        if !public_zone {
            continue;
        }
        let Ok(left) = left_zones.get(moved.object) else {
            continue;
        };
        let Ok(owner) = owners.get(moved.object) else {
            continue;
        };
        let permanent = **left;
        let mut context = rules::EffectContext::for_event(&**moved, &answers, &[], &[]);
        context.controller = controllers
            .get(moved.object)
            .map_or(players::PlayerId(***owner), |controller| **controller);
        let context = context.with_created(vec![permanent]);
        rules::EffectPerformer.perform_and_write(follow_up, &context, &mut commands, &[]);
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::prelude::*;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::mana;
    use crate::testing::*;
    use magic_vocabulary::card_text::{activated, put};
    use magic_vocabulary::terms::arg_ref::OWNER;

    #[test]
    fn a_follow_up_finds_the_object_an_effect_moved_to_the_battlefield() -> TestResult {
        const GRAVEYARD_WANDERER: Card = Card {
            name: TestCardName("Graveyard Wanderer"),
            definition: || {
                card! {
                    cards::creature("Graveyard Wanderer", cost![G], pt!(1, 1));
                    activated(
                        cost![G],
                        put(magic_vocabulary::terms::ArgRef::from(THIS))
                            .into(BATTLEFIELD.under(OWNER))
                            .then(|_| draw(1)),
                    )
                    .functions_in(GRAVEYARD),
                }
            },
        };
        let (mut game, [p1, p2]) = MockGame::new([
            P1.graveyard([GRAVEYARD_WANDERER]).mana_pool(mana![G, G]),
            P2,
        ]);
        let [wanderer] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(GRAVEYARD_WANDERER)?;
        let hand_before = game.player(p1).cards_in(HAND).count();

        game.play([p1.activate_ability(wanderer.activated_ability())])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();

        assert!(game.player(p1).cards_in(BATTLEFIELD).has(GRAVEYARD_WANDERER));
        assert_eq!(game.player(p1).cards_in(HAND).count(), hand_before + 1);
        Ok(())
    }
}
