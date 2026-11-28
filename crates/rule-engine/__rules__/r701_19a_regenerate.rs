use bevy::prelude::{Commands, MessageReader, Query, ResMut};

use crate::Resolve;
use crate::effects;
use crate::events;
use crate::rules;

/// 701.19a If the effect of a resolving spell or ability regenerates a permanent, it creates a
/// replacement effect that protects the permanent the next time it would be destroyed this turn.
/// In this case, “Regenerate [permanent]” means “The next time [permanent] would be destroyed this
/// turn, instead remove all damage marked on it and its controller taps it. If it’s an attacking or
/// blocking creature, remove it from combat.”
///
/// # See also
///
/// 701.19b If the effect of a static ability regenerates a permanent, it replaces destruction with
/// an alternate effect each time that permanent would be destroyed. In this case, “Regenerate
/// [permanent]” means “Instead remove all damage marked on [permanent] and its controller taps it.
/// If it’s an attacking or blocking creature, remove it from combat.”
///
/// 701.19c Neither activating an ability that creates a regeneration shield nor casting a spell
/// that creates a regeneration shield is the same as regenerating a permanent. Effects that say
/// that a permanent can’t be regenerated don’t preclude such abilities from being activated or
/// such spells from being cast; rather, they cause regeneration shields to not be applied.
///
/// # Notes
///
/// The replacement's result is not performed yet: “instead remove all damage marked on it and its
/// controller taps it. If it’s an attacking or blocking creature, remove it from combat.” The
/// `RegenerationApplied` event has no performer, so no shield is consumed and none of those
/// results happen when a shielded permanent would be destroyed.
pub fn r701_19a_regenerate(
    mut regenerates: MessageReader<Resolve<events::Regenerate>>,
    mut commands: Commands,
    shields: Query<&effects::RegenerationShield>,
    mut timestamp: ResMut<effects::Timestamp>,
) {
    for regenerate in regenerates.read() {
        let Ok(shield) = shields.get(regenerate.permanent) else {
            commands.entity(regenerate.permanent).insert(effects::RegenerationShield(1));
            commands.spawn(effects::ContinuousEffect {
                affected: regenerate.permanent,
                source: None,
                modification: effects::Modification::Rule(rules::RuleChange {
                    target: rules::Target::event::<events::Destroy>(),
                    change: rules::Change::Instead {
                        holder: events::Destroy::PERMANENT.into(),
                        when: rules::has::<effects::RegenerationShield>()
                            .of(events::Destroy::PERMANENT),
                        then: rules::Then::Events(vec![
                            rules::EventTemplate::RegenerationApplied {
                                what: events::Destroy::PERMANENT.into(),
                            },
                        ]),
                    },
                }),
                until: effects::Duration::UntilEndOfTurn,
                timestamp: timestamp.advance(),
            });
            continue;
        };
        commands
            .entity(regenerate.permanent)
            .insert(effects::RegenerationShield((**shield).saturating_add(1)));
    }
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::{BATTLEFIELD, HAND};

    #[test]
    fn casting_regenerate_creates_a_shield_and_one_replacement() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REGENERATE]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
            P2,
        ]);
        let [regenerate] = game.player(p1).cards_in(HAND).exactly::<1>(REGENERATE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(regenerate).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(
            game.get::<effects::RegenerationShield>(bears),
            Some(effects::RegenerationShield(1))
        );
        let continuous = game.with_query::<&effects::ContinuousEffect, Vec<_>>(|found| {
            found.iter().filter(|effect| effect.affected == *bears).cloned().collect()
        });
        assert_eq!(continuous.len(), 1);
        assert_eq!(continuous[0].until, effects::Duration::UntilEndOfTurn);
        assert_eq!(
            continuous[0].modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::Destroy>(),
                change: rules::Change::Instead {
                    holder: events::Destroy::PERMANENT.into(),
                    when: rules::has::<effects::RegenerationShield>()
                        .of(events::Destroy::PERMANENT),
                    then: rules::Then::Events(vec![rules::EventTemplate::RegenerationApplied {
                        what: events::Destroy::PERMANENT.into(),
                    },]),
                },
            })
        );
        Ok(())
    }

    #[test]
    fn two_regenerates_raise_one_shield_to_two_without_a_second_effect() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REGENERATE, REGENERATE])
                .battlefield([GRIZZLY_BEARS])
                .mana_pool(mana![2, G, G]),
            P2,
        ]);
        let [regenerate_1, regenerate_2] =
            game.player(p1).cards_in(HAND).exactly::<2>(REGENERATE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(regenerate_1).targeting(bears),
            p1.cast(regenerate_2).targeting(bears).pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(
            game.get::<effects::RegenerationShield>(bears),
            Some(effects::RegenerationShield(2))
        );
        let continuous = game.with_query::<&effects::ContinuousEffect, usize>(|found| {
            found.iter().filter(|effect| effect.affected == *bears).count()
        });
        assert_eq!(continuous, 1);
        Ok(())
    }
}
