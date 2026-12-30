use bevy::prelude::{MessageReader, MessageWriter, Query, ResMut};

use crate::Did;
use crate::Resolve;
use crate::events;
use crate::rules;
use crate::zones;

/// 701.24a To shuffle a library or a face-down pile of cards, randomize the cards within it so
/// that no player knows their order.
///
/// 701.24b Some effects cause a player to search a library for a card or cards, shuffle that
/// library, then put some or all of the found cards into a different zone or in a certain
/// position in that library. In such cases, the found cards aren’t included in the shuffle,
/// even though they remain in the library at that time. Rather, all the cards in that library
/// except those are shuffled. Abilities that trigger when a library is shuffled will still
/// trigger. See also rule 401, “Library.”
///
/// 701.24e If an effect causes a player to shuffle a library containing zero or one cards,
/// abilities that trigger when a library is shuffled will still trigger.
///
/// 701.24g If an effect would cause a player to shuffle a library at the same time that an
/// object would be put into a certain position in that library, the result is a shuffled
/// library that’s randomized except that the object is in the specified position.
///
/// # Notes
///
/// Typecycling (702.29e) puts the found card into the hand before its “then shuffle” runs: the
/// shuffle waits for the answer (608.2c), so the found card is already gone when it shuffles.
///
/// The positioned-object case (701.24g) is not implemented: no effect yet shuffles a library
/// while putting an object into a
/// certain position in it, so “randomized except that the object is in the specified position”
/// has no case to apply to.
///
/// 701.24d differs: “If an effect would cause a player to shuffle a set of objects into a
/// library, that library is shuffled even if there are no objects in that set.” A
/// shuffle-into-library with no objects performs no shuffle here, because the performer
/// only shuffles for an object's owner and no card in the pool shuffles an empty set into a
/// library (grep `shuffle(` fixtures: every shuffle-into names its object).
pub fn r701_24a_r701_24b_r701_24e_r701_24g_shuffle(
    mut shuffles: MessageReader<Resolve<events::Shuffle>>,
    mut contents: Query<&mut zones::ZoneContents>,
    mut rng: ResMut<rules::GameRng>,
    lookup: zones::ZoneLookup,
    mut did_shuffle: MessageWriter<Did<events::Shuffle>>,
) {
    for shuffle in shuffles.read() {
        if let Some(zone) = lookup.find(zones::ZoneName::from(shuffle.zone), Some(shuffle.player))
            && let Ok(mut cards) = contents.get_mut(zone)
        {
            rng.shuffle(&mut cards);
        }
        did_shuffle.write(Did((**shuffle).clone()));
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::HAND;
    use crate::LIBRARY;
    use crate::actions;
    use crate::events;
    use crate::mana;
    use crate::rules::GameRng;
    use crate::testing::*;
    use crate::zones;

    #[test]
    fn typecycling_shuffles_the_remaining_library_from_the_seed() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([BEDHEAD_BEASTIE])
                .library([MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS])
                .mana_pool(mana![2]),
            P2,
        ]);
        let [beastie] = game.player(p1).cards_in(HAND).exactly::<1>(BEDHEAD_BEASTIE)?;
        let [chosen, other_mountain] = game.player(p1).cards_in(LIBRARY).exactly::<2>(MOUNTAIN)?;
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(beastie.activated_ability())])?;
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert!(
            game.pending_choice().is_some(),
            "701.23a: the search is waiting for the player's pick"
        );
        assert!(
            game.did_rows::<events::Shuffle>().is_empty(),
            "608.2c: the shuffle follows the search, so no shuffle happens while the pick is open"
        );
        game.act(p1, actions::Action::Choose(vec![chosen.into()]))?;
        game.tick();
        game.tick();

        assert!(
            game.moved(chosen).to(HAND).of(p1),
            "chosen mountain is in hand"
        );
        assert!(
            !game.did_rows::<events::Shuffle>().is_empty(),
            "701.24: a shuffle happened"
        );
        let library = game.zone_entity(p1, LIBRARY).expect("p1 library");
        let remaining = game.with_query::<&zones::ZoneContents, Vec<Entity>>(|contents| {
            contents.get(library).map_or_default(|cards| cards.iter().copied().collect())
        });
        let mut expected = vec![Entity::from(other_mountain), Entity::from(bears)];
        let swap_with = GameRng::seeded(7).next_below(2);
        expected.swap(1, swap_with);
        assert_eq!(remaining, expected);
        Ok(())
    }
}
