use bevy::prelude::{Commands, Entity, Query, With};

use crate::BATTLEFIELD;
use crate::cards;
use crate::events;
use crate::keywords;
use crate::players;
use crate::rules;
use crate::rust;
use crate::zones;

const CAUSE: rules::EventId = rules::EventId("704.5n/equipment-illegal");

/// 704.5n If an Equipment or Fortification is attached to an illegal permanent or to a player, it
/// becomes unattached from that permanent or player. It remains on the battlefield.
///
/// # See also
///
/// 301.5c An Equipment that’s also a creature can’t equip a creature unless that Equipment has
/// reconfigure (see rule 702.151, “Reconfigure”). An Equipment that loses the subtype “Equipment”
/// can’t equip a creature. An Equipment can’t equip itself. An Equipment that equips an illegal or
/// nonexistent permanent becomes unattached from that permanent but remains on the battlefield.
/// (This is a state-based action. See rule 704.) An Equipment can’t equip more than one creature.
/// If a spell or ability would cause an Equipment to equip more than one creature, the Equipment’s
/// controller chooses which creature it equips.
///
/// # Notes
///
/// The creature-Equipment check below reads the current creature marker, so an Equipment with
/// reconfigure that is attached to a creature — and therefore not a creature while attached — is
/// not made unattached by it. An Equipment attached to a permanent that is not a creature is
/// illegal (301.5c: it can't equip a noncreature), so it becomes unattached when its host stops
/// being a creature. A phased-out Equipment or host is skipped: 702.26g has the Equipment
/// phased out with its host, treated as though it does not exist (702.26b), so it does not
/// become unattached while phased out.
pub fn r704_5n_equipment_illegal(
    mut commands: Commands,
    attached: Query<(Entity, &cards::Enchanting), With<cards::OnBattlefield>>,
    enchanted_zones: Query<&zones::InZone>,
    creatures: Query<(), With<cards::Creature>>,
    moved: Query<(), With<zones::LeftZone>>,
    phased_out: Query<(), With<cards::PhasedOut>>,
    players: players::Players,
    zones: zones::ZoneLookup,
    answers: rules::Rules,
) {
    let reconfigure = keywords::reconfigure(magic_vocabulary::logic::Mana::default()).id;
    for (equipment, enchanted) in attached.iter() {
        if phased_out.contains(equipment) || phased_out.contains(**enchanted) {
            continue;
        }
        let current_subtypes = answers.characteristics(equipment, false).subtypes;
        let is_equipment = current_subtypes.contains(magic_vocabulary::EQUIPMENT);
        let is_equipment_or_fortification =
            is_equipment || current_subtypes.contains(magic_vocabulary::FORTIFICATION);
        if !is_equipment_or_fortification {
            continue;
        }
        let attachment = events::Attach {
            object: equipment,
            target: **enchanted,
            cause: CAUSE,
        };
        let mut is_illegal = players.as_player(**enchanted).is_some()
            || !rust::Evaluator::legal(&answers, &attachment);
        let is_creature_equipment_without_reconfigure = creatures.contains(equipment)
            && creatures.contains(**enchanted)
            && !answers
                .characteristics(equipment, false)
                .keywords
                .iter()
                .any(|keyword| keyword.id == reconfigure);
        if is_creature_equipment_without_reconfigure {
            is_illegal = true;
        }
        if is_equipment && !creatures.contains(**enchanted) {
            is_illegal = true;
        }
        match enchanted_zones.get(**enchanted) {
            Ok(enchanted_zone) if !zones.contains(BATTLEFIELD, **enchanted_zone) => {
                is_illegal = true;
            }
            Err(_) if moved.contains(**enchanted) => is_illegal = true,
            _ => {}
        }
        if is_illegal {
            bevy::log::debug!(
                target: "verdigris::704.5n",
                ?equipment,
                ?enchanted,
                "equipment or fortification became unattached",
            );
            commands.entity(equipment).remove::<cards::Enchanting>();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn an_equipped_creature_dying_leaves_the_equipment_unattached_on_the_battlefield() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BONESPLITTER, GRIZZLY_BEARS]).mana_pool(mana![1]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([
            p1.activate_ability(bonesplitter.activated_ability()).targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.get::<cards::Enchanting>(bonesplitter),
            Some(cards::Enchanting(*bears))
        );

        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;

        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        assert!(game.card(bonesplitter).is_in(BATTLEFIELD).of(p1));
        assert!(game.get::<cards::Enchanting>(bonesplitter).is_none());
        Ok(())
    }
}
