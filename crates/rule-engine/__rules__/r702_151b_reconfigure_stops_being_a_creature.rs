use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, Query, ResMut, With};

use crate::Did;
use crate::cards;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;
use crate::zones;

/// 702.151b Attaching an Equipment with reconfigure to another creature causes the Equipment to
/// stop being a creature until it becomes unattached from that creature.
///
/// # See also
///
/// 701.3d To “unattach” an Equipment from a creature means to move it away from that creature so
/// the Equipment is on the battlefield but is not equipping anything. It should no longer be
/// physically touching any creature. If an Aura, Equipment, or Fortification that was attached to
/// an object or player ceases to be attached to it, that counts as “becoming unattached [from that
/// object or player]”; this includes if that Aura, Equipment, or Fortification leaves the
/// battlefield, the object leaves the zone it was in, or that player leaves the game.
///
/// 205.1a Some effects set an object’s card type. In most such cases, the new card type(s)
/// replaces any existing card types. However, an object with either the instant or sorcery card
/// type retains that type. Counters, stickers, effects, and damage marked on the object remain
/// with it, even if they are meaningless to the new card type. Similarly, when an effect sets one
/// or more of an object’s subtypes, the new subtype(s) replaces any existing subtypes from the
/// appropriate set (creature types, land types, artifact types, enchantment types, planeswalker
/// types, or spell types). If an object’s card type is removed, the subtypes correlated with that
/// card type will remain if they are also the subtypes of a card type the object currently has;
/// otherwise, they are also removed for the entire time the object’s card type is removed.
/// Removing an object’s subtype doesn’t affect its card types at all.
///
/// # Notes
///
/// The effect is created at the moment the Equipment becomes attached (whatever attached it),
/// only if it has reconfigure at that moment, and lasts until it becomes unattached from that
/// creature (`Duration::UntilUnattached`); it is not a static ability, so losing reconfigure
/// while attached does not end it (Scryfall ruling 2022-02-18, Rabbit Battery). Attaching it
/// straight to another creature ends the old effect and starts a new one with a new timestamp.
/// Becoming unattached by either object leaving the battlefield ends it the same way (701.3d):
/// the ending system reads the current attachment and whether the Equipment has `LeftZone`, not
/// only `Did<Detach>`. Kindred is not
/// modelled, so a creature subtype also shared with Kindred would be removed where 205.1a would
/// keep it.
pub fn r702_151b_reconfigure_stops_being_a_creature() -> ScheduleConfigs<ScheduleSystem> {
    (
        create_effect_when_attached_to_a_creature,
        end_effect_when_unattached,
    )
        .chain()
}

fn create_effect_when_attached_to_a_creature(
    mut attaches: MessageReader<Did<events::Attach>>,
    mut commands: Commands,
    mut timestamp: ResMut<effects::Timestamp>,
    applied: Query<(Entity, &effects::ContinuousEffect)>,
    answers: rules::Rules,
) {
    let reconfigure = keywords::reconfigure(vocabulary::logic::Cost::default()).id;
    let mut created: Vec<(Entity, Entity)> = Vec::new();
    for attach in attaches.read() {
        let equipment = attach.object;
        let host = attach.target;
        let equipment_characteristics = answers.characteristics(equipment, false);
        let has_reconfigure =
            equipment_characteristics.keywords.iter().any(|keyword| keyword.id == reconfigure);
        let is_equipment =
            equipment_characteristics.subtypes.listed.contains(&vocabulary::EQUIPMENT);
        let host_is_creature =
            answers.characteristics(host, false).types.contains(&cards::CardType::Creature);
        if !has_reconfigure || !is_equipment || !host_is_creature {
            continue;
        }
        created.push((equipment, host));
    }
    for (equipment, host) in created {
        for (entity, effect) in applied.iter() {
            if effect.affected == equipment
                && matches!(effect.until, effects::Duration::UntilUnattached(_))
            {
                commands.entity(entity).despawn();
            }
        }
        let stamp = timestamp.advance();
        bevy::log::trace!(
            target: "verdigris::702.151b",
            equipment = ?equipment,
            host = ?host,
            timestamp = stamp,
            "reconfigure equipment stops being a creature until unattached"
        );
        commands.spawn(effects::ContinuousEffect {
            affected: equipment,
            source: Some(equipment),
            modification: effects::Modification::Characteristic(effects::Layered::LoseTypes(vec![
                cards::CardType::Creature,
            ])),
            until: effects::Duration::UntilUnattached(host),
            timestamp: stamp,
        });
    }
}

fn end_effect_when_unattached(
    mut commands: Commands,
    applied: Query<(Entity, &effects::ContinuousEffect)>,
    enchanting: Query<&cards::Enchanting>,
    left_zone: Query<(), With<zones::LeftZone>>,
) {
    for (entity, effect) in applied.iter() {
        let effects::Duration::UntilUnattached(host) = effect.until else {
            continue;
        };
        let still_attached = enchanting.get(effect.affected).is_ok_and(|held| **held == host);
        if !still_attached || left_zone.contains(effect.affected) {
            bevy::log::trace!(
                target: "verdigris::702.151b",
                equipment = ?effect.affected,
                host = ?host,
                "reconfigure equipment became unattached from that creature"
            );
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::effects;
    use crate::events;
    use crate::keywords;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::terms;

    #[test]
    fn attaching_a_reconfigure_equipment_stops_it_being_a_creature_and_the_host_gets_its_bonus()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R]),
            P2,
        ]);
        let [rabbit_battery] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.tick();
        game.tick();
        assert!(game.has::<cards::Creature>(rabbit_battery));
        assert_eq!(game.pt(rabbit_battery), Some(crate::pt!(1, 1)));

        game.play([p1
            .activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
            .targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.last_rejection().is_none());
        assert_eq!(
            game.get::<cards::Enchanting>(rabbit_battery),
            Some(cards::Enchanting(*bears))
        );
        assert!(!game.has::<cards::Creature>(rabbit_battery));
        assert_eq!(game.pt(rabbit_battery), None);
        assert!(
            game.get::<cards::EffectiveSubtypes>(rabbit_battery)
                .is_some_and(|subtypes| subtypes.contains(vocabulary::EQUIPMENT)
                    && !subtypes.contains(vocabulary::RABBIT)),
            "205.1a: losing the creature type also removes its creature subtypes"
        );
        assert_eq!(game.pt(bears), Some(crate::pt!(3, 3)));
        let bears_entity = *bears;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(bears_entity, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::haste().id),
                    "702.151a: the equipped creature has haste"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn unattached_a_reconfigure_equipment_is_a_creature_again_with_its_printed_characteristics()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R, R]),
            P2,
        ]);
        let [rabbit_battery] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
                .targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(!game.has::<cards::Creature>(rabbit_battery));

        game.play([
            p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(1)))
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.last_rejection().is_none());
        assert_eq!(game.get::<cards::Enchanting>(rabbit_battery), None);
        assert!(game.has::<cards::Creature>(rabbit_battery));
        assert_eq!(game.pt(rabbit_battery), Some(crate::pt!(1, 1)));
        assert!(
            game.get::<cards::EffectiveSubtypes>(rabbit_battery)
                .is_some_and(|subtypes| subtypes.contains(vocabulary::RABBIT)),
            "702.151b: unattached, it has its printed creature subtype again"
        );
        assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
        assert_eq!(
            game.did_rows::<events::Detach>()
                .iter()
                .filter(|row| row.arg == *events::Detach::OBJECT)
                .count(),
            1,
            "701.3d: exactly one Detach happened"
        );
        Ok(())
    }

    #[test]
    fn the_unattach_half_cannot_be_activated_while_unattached() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R]),
            P2,
        ]);
        let [rabbit_battery] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: rabbit_battery.into(),
                ability: terms::AbilityIndex(1),
            },
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: rabbit_battery.into()
            })
        );
        assert_eq!(game.get::<cards::Enchanting>(rabbit_battery), None);
        Ok(())
    }

    #[test]
    fn when_the_host_dies_the_reconfigure_equipment_becomes_a_creature_again() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [rabbit_battery] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([
            p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
                .targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(!game.has::<cards::Creature>(rabbit_battery));

        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;

        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        assert!(game.card(rabbit_battery).is_in(BATTLEFIELD).of(p1));
        assert_eq!(game.get::<cards::Enchanting>(rabbit_battery), None);
        assert!(game.has::<cards::Creature>(rabbit_battery));
        assert_eq!(game.pt(rabbit_battery), Some(crate::pt!(1, 1)));
        assert!(
            game.get::<cards::EffectiveSubtypes>(rabbit_battery)
                .is_some_and(|subtypes| subtypes.contains(vocabulary::RABBIT))
        );
        Ok(())
    }

    #[test]
    fn reconfiguring_straight_to_another_creature_ends_one_effect_and_starts_another() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS, GRIZZLY_BEARS]).mana_pool(mana![R, R]),
            P2,
        ]);
        let [rabbit_battery] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;

        game.play([
            p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
                .targeting(bears_1),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.pt(bears_1), Some(crate::pt!(3, 3)));
        assert!(!game.has::<cards::Creature>(rabbit_battery));

        game.play([p1
            .activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
            .targeting(bears_2)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.last_rejection().is_none());
        assert_eq!(
            game.get::<cards::Enchanting>(rabbit_battery),
            Some(cards::Enchanting(*bears_2))
        );
        assert!(!game.has::<cards::Creature>(rabbit_battery));
        assert_eq!(game.pt(rabbit_battery), None);
        assert_eq!(game.pt(bears_1), Some(crate::pt!(2, 2)));
        assert_eq!(game.pt(bears_2), Some(crate::pt!(3, 3)));
        Ok(())
    }

    #[test]
    fn an_equipment_on_a_host_that_stops_being_a_creature_becomes_unattached() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RABBIT_BATTERY, RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R, R]),
            P2,
        ]);
        let [rabbit_1, rabbit_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(RABBIT_BATTERY)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.activate_ability(rabbit_1.activated_ability_at(terms::AbilityIndex(0)))
                .targeting(rabbit_2),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.get::<cards::Enchanting>(rabbit_1),
            Some(cards::Enchanting(*rabbit_2))
        );
        assert!(!game.has::<cards::Creature>(rabbit_1));

        game.play([
            p1.activate_ability(rabbit_2.activated_ability_at(terms::AbilityIndex(0)))
                .targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(
            game.get::<cards::Enchanting>(rabbit_2),
            Some(cards::Enchanting(*bears))
        );
        assert!(!game.has::<cards::Creature>(rabbit_2));
        assert_eq!(
            game.get::<cards::Enchanting>(rabbit_1),
            None,
            "301.5c/704.5n: an Equipment attached to a permanent that is not a creature becomes unattached"
        );
        assert!(game.has::<cards::Creature>(rabbit_1));
        assert_eq!(game.pt(rabbit_1), Some(crate::pt!(1, 1)));
        assert_eq!(game.pt(bears), Some(crate::pt!(3, 3)));
        Ok(())
    }

    #[test]
    fn when_the_host_is_returned_to_hand_the_reconfigure_equipment_is_a_creature_again()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R]),
            P2.hand([UNSUMMON]).mana_pool(mana![U]),
        ]);
        let [rabbit_battery] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [unsummon] = game.player(p2).cards_in(HAND).exactly::<1>(UNSUMMON)?;

        game.play([
            p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
                .targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(!game.has::<cards::Creature>(rabbit_battery));

        game.play([
            p1.pass_priority(),
            p2.cast(unsummon).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;

        assert!(game.moved(bears).to(HAND).of(p1));
        assert!(game.card(rabbit_battery).is_in(BATTLEFIELD).of(p1));
        assert_eq!(game.get::<cards::Enchanting>(rabbit_battery), None);
        assert!(game.has::<cards::Creature>(rabbit_battery));
        assert_eq!(game.pt(rabbit_battery), Some(crate::pt!(1, 1)));
        Ok(())
    }

    #[test]
    fn two_reconfigure_equipments_on_one_host_each_stop_being_creatures() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RABBIT_BATTERY, RABBIT_BATTERY, GRIZZLY_BEARS])
                .mana_pool(mana![R, R, R]),
            P2,
        ]);
        let [rabbit_1, rabbit_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(RABBIT_BATTERY)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.activate_ability(rabbit_1.activated_ability_at(terms::AbilityIndex(0)))
                .targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.activate_ability(rabbit_2.activated_ability_at(terms::AbilityIndex(0)))
                .targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(
            game.get::<cards::Enchanting>(rabbit_1),
            Some(cards::Enchanting(*bears))
        );
        assert_eq!(
            game.get::<cards::Enchanting>(rabbit_2),
            Some(cards::Enchanting(*bears))
        );
        assert!(!game.has::<cards::Creature>(rabbit_1));
        assert!(!game.has::<cards::Creature>(rabbit_2));
        assert_eq!(game.pt(bears), Some(crate::pt!(4, 4)));

        game.play([
            p1.activate_ability(rabbit_1.activated_ability_at(terms::AbilityIndex(1))),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.get::<cards::Enchanting>(rabbit_1), None);
        assert!(game.has::<cards::Creature>(rabbit_1));
        assert!(!game.has::<cards::Creature>(rabbit_2));
        assert_eq!(game.pt(bears), Some(crate::pt!(3, 3)));
        Ok(())
    }

    #[test]
    fn the_stops_being_a_creature_effect_ends_when_the_equipment_leaves_the_battlefield()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R]),
            P2.hand([KROSAN_GRIP]).mana_pool(mana![2, G, G]),
        ]);
        let [rabbit_battery] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [grip] = game.player(p2).cards_in(HAND).exactly::<1>(KROSAN_GRIP)?;
        let rabbit_entity = *rabbit_battery;

        game.play([
            p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
                .targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(!game.has::<cards::Creature>(rabbit_battery));

        game.play([
            p1.pass_priority(),
            p2.cast(grip).targeting(rabbit_battery).pass_priority(),
            p1.pass_priority(),
        ])?;

        assert!(game.moved(rabbit_battery).to(GRAVEYARD).of(p1));
        let remaining = game
            .app
            .world_mut()
            .run_system_once(
                move |applied: bevy::prelude::Query<&effects::ContinuousEffect>| {
                    applied
                        .iter()
                        .filter(|effect| {
                            effect.affected == rabbit_entity
                                && matches!(effect.until, effects::Duration::UntilUnattached(_))
                        })
                        .count()
                },
            )
            .unwrap();
        assert_eq!(
            remaining, 0,
            "701.3d: the Equipment leaving the battlefield counts as becoming unattached, so its effect ends"
        );
        Ok(())
    }

    #[test]
    fn a_reconfigure_equipment_cannot_attach_to_itself() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R]),
            P2,
        ]);
        let [rabbit_battery] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: rabbit_battery.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;
        game.act(p1, actions::Action::Choose(vec![rabbit_battery.into()]))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::NotAllowed(rabbit_battery.into()),
            })
        );
        assert_eq!(game.get::<cards::Enchanting>(rabbit_battery), None);
        Ok(())
    }
}
