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
    use crate::LIBRARY;
    use crate::actions;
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

    #[test]
    fn a_partner_pair_begins_in_the_command_zone_and_each_can_be_cast() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([ROGRAKH_SON_OF_ROHGAHH, ISHAI_OJUTAI_DRAGONSLAYER])
                .mana_pool(mana![2, W, U]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [rograkh] =
            game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(ROGRAKH_SON_OF_ROHGAHH)?;
        let [ishai] =
            game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(ISHAI_OJUTAI_DRAGONSLAYER)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(rograkh).pass_priority()])?;
        game.pass_priority_all()?;
        game.play([p1.cast(ishai).pass_priority()])?;
        game.pass_priority_all()?;
        assert!(
            game.moved(rograkh).to(BATTLEFIELD).of(p1),
            "702.124h: a card with partner may be designated a commander"
        );
        assert!(
            game.moved(ishai).to(BATTLEFIELD).of(p1),
            "702.124b: both commanders begin in the command zone"
        );

        game.play([
            p1.pass_priority(),
            p2.cast(bolt).targeting(p1).pass_priority(),
        ])?;
        game.pass_priority_all()?;
        let [ishai] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ISHAI_OJUTAI_DRAGONSLAYER)?;
        assert_eq!(
            game.pt(ishai),
            Some(crate::pt!(2, 2)),
            "Ishai: whenever an opponent casts a spell, put a +1/+1 counter on Ishai"
        );
        Ok(())
    }

    #[test]
    fn partner_with_enters_target_player_may_search_for_the_named_card() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LEY_WEAVER, LEY_WEAVER]).library([GRIZZLY_BEARS]).mana_pool(mana![8, G, G]),
            P2.library([LORE_WEAVER, GRIZZLY_BEARS]),
        ]);
        let [ley_weaver_1, ley_weaver_2] =
            game.player(p1).cards_in(HAND).exactly::<2>(LEY_WEAVER)?;
        let [lore_weaver] = game.player(p2).cards_in(LIBRARY).exactly::<1>(LORE_WEAVER)?;

        game.play([p1.cast(ley_weaver_1).pass_priority(), p2.pass_priority()])?;
        game.act(p1, actions::Action::Choose(vec![*p2.id]))?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == crate::MAY && pick.player == p2.id),
            "702.124i: target player may search their library — the may is offered to the target player"
        );
        game.play([p2.decline()])?;
        game.tick();

        assert!(
            game.player(p2).cards_in(LIBRARY).has(LORE_WEAVER),
            "702.124i: declining means no search, so Lore Weaver stays in the target player's library"
        );
        assert!(
            !game.player(p2).cards_in(HAND).has(LORE_WEAVER),
            "702.124i: declining puts nothing into the target player's hand"
        );
        assert!(
            game.did_rows::<crate::events::Shuffle>().is_empty(),
            "702.124i: declining means no shuffle"
        );
        assert!(
            game.pending_choice().is_none(),
            "702.124i: declining leaves no search open"
        );

        game.play([p1.cast(ley_weaver_2).pass_priority(), p2.pass_priority()])?;
        game.act(p1, actions::Action::Choose(vec![*p2.id]))?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == crate::MAY && pick.player == p2.id),
            "702.124i: target player may search their library — the may is offered to the target player"
        );
        game.play([p2.accept()])?;
        game.play([p2.choose([lore_weaver])])?;
        game.tick();

        assert!(
            game.player(p2).cards_in(HAND).has(LORE_WEAVER),
            "702.124i: target player may search their library for a card named Lore Weaver and put it into their hand"
        );
        assert!(
            !game.player(p1).cards_in(HAND).has(LORE_WEAVER),
            "702.124i: the searched-for card goes to the target player's hand, not the controller's"
        );
        assert!(
            !game.did_rows::<crate::events::Shuffle>().is_empty(),
            "702.124i: accepting shuffles the searching player's library"
        );
        Ok(())
    }

    #[test]
    fn partner_commanders_are_taxed_independently() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([GRIZZLY_BEARS, GRIZZLY_BEARS]).mana_pool(mana![2, G, G]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [commander_1, commander_2] =
            game.player(p1).cards_in(COMMAND_ZONE).exactly::<2>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(commander_1).pass_priority(), p2.pass_priority()])?;
        let [commander_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_priority(),
            p2.cast(bolt).targeting(commander_1).pass_priority(),
        ])?;
        game.play([p1.pass_priority()])?;
        let [buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.choose([buried])])?;

        game.play([p1.cast(commander_2).pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "702.124d: when casting a commander with partner, ignore how many times the other commander has been cast"
        );
        let _ = commander_1;
        Ok(())
    }
}
