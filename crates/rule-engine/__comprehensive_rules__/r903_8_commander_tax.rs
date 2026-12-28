use bevy::prelude::{Commands, MessageReader, Query};

use crate::Did;
use crate::cards;
use crate::events;
use crate::stack;
use crate::zones;

/// 903.8. A player may cast a commander they own from the command zone. A commander cast from
/// the command zone costs an additional {2} for each previous time the player casting it has
/// cast it from the command zone that game. This additional cost is informally known as the
/// “commander tax.”
///
/// # Notes
///
/// The cast permission itself is the widened `NOT_IN_HAND` restriction in
/// `__restrictions__/r601_2a_cast.rs` (903.8 permits casting a commander from the command
/// zone); this file owns the tax: `r601_2f` adds {2} per previous cast from the command zone
/// when locking in the total cost, and the system below records each cast from the command
/// zone on the spell as it becomes cast (601.2i, `Did<Cast>`), so the count follows the card
/// through later zone changes (903.3).
pub fn r903_8_commander_tax(
    mut casts: MessageReader<Did<events::Cast>>,
    mut commands: Commands,
    spells: Query<
        (
            Option<&cards::CommanderCastsFromCommandZone>,
            Option<&stack::CastFromZone>,
        ),
        bevy::prelude::With<cards::Commander>,
    >,
    zones_lookup: zones::ZoneLookup,
) {
    for Did(cast) in casts.read() {
        let spell = cast.spell;
        let Ok((casts_from_command_zone, cast_from)) = spells.get(spell) else {
            continue;
        };
        let Some(cast_from) = cast_from else {
            continue;
        };
        let Ok((_, zone_name, _)) = zones_lookup.get(**cast_from) else {
            continue;
        };
        if *zone_name != zones::ZoneName::Command {
            continue;
        }
        let previous = casts_from_command_zone.map_or(0, |count| **count);
        bevy::log::trace!(
            target: "verdigris::903.8",
            ?spell,
            previous_casts_from_command_zone = previous,
            "903.8: this commander has now been cast from the command zone"
        );
        commands.entity(spell).insert(cards::CommanderCastsFromCommandZone(
            previous.saturating_add(1),
        ));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::COMMAND_ZONE;
    use crate::GRAVEYARD;
    use crate::HAND;

    use crate::cards;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn casting_a_commander_from_the_command_zone_again_costs_two_more() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([GRIZZLY_BEARS]).mana_pool(mana![4, G, G]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [commander] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(commander).pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.mana_pool(p1),
            mana![3, G],
            "903.8: the first cast from the command zone has no additional cost"
        );
        let [commander] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(
            game.get::<cards::CommanderCastsFromCommandZone>(*commander),
            Some(cards::CommanderCastsFromCommandZone(1)),
            "903.8: the cast from the command zone is recorded on the card"
        );

        game.play([
            p1.pass_priority(),
            p2.cast(bolt).targeting(commander).pass_priority(),
        ])?;
        game.play([p1.pass_priority()])?;
        let [buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.choose([buried])])?;
        let [commander] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(
            game.get::<cards::CommanderCastsFromCommandZone>(*commander),
            Some(cards::CommanderCastsFromCommandZone(1)),
            "903.3/903.8: the count is an attribute of the card and survives the zone changes"
        );

        game.play([p1.cast(commander).pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "903.8: the second cast costs an additional {{2}}: {{2}} tax plus {{1}}{{G}}"
        );
        Ok(())
    }
}
