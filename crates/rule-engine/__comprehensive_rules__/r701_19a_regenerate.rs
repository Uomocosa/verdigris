use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, ResMut};

use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::damage;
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
/// This regeneration shield is a hand-written `Instead` replacement on `Destroy` (not card text
/// and not a named definition). 614.8 makes regeneration a destruction-replacement effect. It
/// stays hand-written for now; follow-up when the destruction/replacement shape changes.
pub fn r701_19a_regenerate(
    mut regenerates: MessageReader<Resolve<events::Regenerate>>,
    mut did_regenerations: MessageWriter<Did<events::Regenerate>>,
    mut commands: Commands,
    shields: Query<&effects::RegenerationShield>,
    mut timestamp: ResMut<effects::Timestamp>,
) {
    for regenerate in regenerates.read() {
        did_regenerations.write(Did(**regenerate));
        let Ok(shield) = shields.get(regenerate.permanent) else {
            commands.entity(regenerate.permanent).insert(effects::RegenerationShield(1));
            commands.spawn(effects::ContinuousEffect {
                affected: regenerate.permanent,
                source: None,
                modification: effects::Modification::Rule(regeneration_replacement()),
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

fn regeneration_replacement() -> rules::RuleChange {
    rules::RuleChange {
        target: rules::Target::event::<events::Destroy>(),
        change: rules::Change::Instead {
            holder: events::Destroy::PERMANENT.into(),
            when: rules::has::<effects::RegenerationShield>().of(events::Destroy::PERMANENT),
            then: rules::Then::Effects(vec![
                effects::regeneration_applied().object_from(events::Destroy::PERMANENT),
            ]),
        },
    }
}

impl effects::RegenerationShield {
    pub fn applied(
        mut applied: MessageReader<Resolve<events::RegenerationApplied>>,
        mut did_applications: MessageWriter<Did<events::RegenerationApplied>>,
        mut commands: Commands,
        shields: Query<&Self>,
        effects: Query<(Entity, &effects::ContinuousEffect)>,
    ) {
        for regeneration in applied.read() {
            let permanent = regeneration.permanent;
            did_applications.write(Did(**regeneration));
            commands.entity(permanent).insert(damage::Damage(0));
            commands.entity(permanent).insert(cards::Tapped);
            commands.entity(permanent).remove::<(
                cards::Attacking,
                cards::Blocking,
                cards::Blocked,
                cards::HadFirstStrikeAsDamageBegan,
            )>();
            let Ok(shield) = shields.get(permanent) else {
                continue;
            };
            let remaining = (**shield).saturating_sub(1);
            if remaining == 0 {
                commands.entity(permanent).remove::<Self>();
                let replacement = effects::Modification::Rule(regeneration_replacement());
                for (effect_entity, effect) in effects.iter() {
                    if effect.affected == permanent && effect.modification == replacement {
                        commands.entity(effect_entity).despawn();
                    }
                }
            } else {
                commands.entity(permanent).insert(Self(remaining));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn regeneration_replaces_lethal_damage_and_consumes_the_shield() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REGENERATE, LIGHTNING_BOLT, LIGHTNING_BOLT])
                .battlefield([GRIZZLY_BEARS])
                .mana_pool(mana![1, G, R, R]),
            P2,
        ]);
        let [regenerate] = game.player(p1).cards_in(HAND).exactly::<1>(REGENERATE)?;
        let [bolt_1, bolt_2] = game.player(p1).cards_in(HAND).exactly::<2>(LIGHTNING_BOLT)?;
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
        assert!(
            game.did_rows::<events::Regenerate>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Entity((*bears).to_bits()))
        );
        assert_eq!(
            continuous[0].modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::Destroy>(),
                change: rules::Change::Instead {
                    holder: events::Destroy::PERMANENT.into(),
                    when: rules::has::<effects::RegenerationShield>()
                        .of(events::Destroy::PERMANENT),
                    then: rules::Then::Effects(vec![
                        effects::regeneration_applied().object_from(events::Destroy::PERMANENT),
                    ]),
                },
            })
        );

        game.play([
            p1.cast(bolt_1).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
        assert!(game.is_tapped(bears));
        assert_eq!(game.damage(bears), 0);
        assert!(
            game.did_rows::<events::RegenerationApplied>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Entity((*bears).to_bits()))
        );
        assert_eq!(game.get::<effects::RegenerationShield>(bears), None);
        let continuous = game.with_query::<&effects::ContinuousEffect, usize>(|found| {
            found.iter().filter(|effect| effect.affected == *bears).count()
        });
        assert_eq!(continuous, 0);

        game.play([
            p1.cast(bolt_2).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn two_regenerates_raise_one_shield_to_two_without_a_second_effect() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REGENERATE, REGENERATE, DISFIGURE])
                .battlefield([GRIZZLY_BEARS])
                .mana_pool(mana![2, G, G, B]),
            P2,
        ]);
        let [regenerate_1, regenerate_2] =
            game.player(p1).cards_in(HAND).exactly::<2>(REGENERATE)?;
        let [disfigure] = game.player(p1).cards_in(HAND).exactly::<1>(DISFIGURE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(regenerate_1).targeting(bears),
            p1.cast(regenerate_2).targeting(bears).pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();

        assert_eq!(
            game.get::<effects::RegenerationShield>(bears),
            Some(effects::RegenerationShield(2))
        );
        let continuous = game.with_query::<&effects::ContinuousEffect, usize>(|found| {
            found.iter().filter(|effect| effect.affected == *bears).count()
        });
        assert_eq!(continuous, 1);

        game.play([
            p1.cast(disfigure).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        Ok(())
    }
}
