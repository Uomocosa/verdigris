use crate::events;
use bevy::prelude::{Commands, Has, MessageReader, MessageWriter, Query, ResMut};

use crate::Did;
use crate::EXILE;
use crate::Resolve;
use crate::StateBasedActionsPerformed;
use crate::cards;
use crate::zones;

/// 701.13a To exile an object, move it to the exile zone from wherever it is. See rule 406,
/// “Exile.”
pub fn r701_13a_exile(
    mut exiles: MessageReader<Resolve<events::Exile>>,
    mut did_exiles: MessageWriter<Did<events::Exile>>,
    mut commands: Commands,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    cards: Query<(&cards::CardDefinition, &cards::Owner, Has<cards::Token>)>,
    zones: zones::ZoneLookup,
) {
    for event in exiles.read() {
        let Ok((definition, owner, has_token)) = cards.get(event.object) else {
            continue;
        };
        let Some(exile) = zones.find(EXILE, Some(**owner)) else {
            continue;
        };
        zones::move_object(
            &mut commands,
            event.object,
            definition.clone(),
            *owner,
            has_token.then_some(cards::Token),
            exile,
        );
        **state_based_actions_performed = true;
        did_exiles.write(Did(**event));
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::ORDER_TRIGGERS;
    use crate::actions;
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;
    use crate::zones;
    use crate::{BATTLEFIELD, CLEANUP, GRAVEYARD, HAND};

    #[test]
    fn exiled_knight_tokens_move_to_their_owners_exile_zone() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([WAYLAY]).mana_pool(mana![2, W]), P2]);
        let [waylay] = game.player(p1).cards_in(HAND).exactly::<1>(WAYLAY)?;
        game.play([p1.cast(waylay).pass_priority(), p2.pass_priority()])?;
        let [knight_1, knight_2, knight_3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(KNIGHT_TOKEN)?;

        game.play([p1.pass_to(CLEANUP), p2.pass_to(CLEANUP)])?;
        assert_eq!(game.turn().step, turns::Step::Cleanup);
        game.play([p1.pass_priority()])?;
        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to be asked to order their triggers");
        };
        assert_eq!(choice.id, ORDER_TRIGGERS);
        let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(instances.len(), 3);
        game.play([p1.order_triggers([instances[0], instances[1], instances[2]])])?;
        for _ in 0..3 {
            game.play([p1.pass_priority(), p2.pass_priority()])?;
        }

        assert!(!game.card(knight_1).is_in(BATTLEFIELD).of(p1));
        assert!(!game.card(knight_2).is_in(BATTLEFIELD).of(p1));
        assert!(!game.card(knight_3).is_in(BATTLEFIELD).of(p1));
        assert!(!game.card(knight_1).is_in(GRAVEYARD).of(p1));
        assert!(
            game.did_rows::<events::Exile>().iter().any(|row| row.arg == *events::Exile::OBJECT
                && row.value == frogmyr::Value::Entity((*knight_1).to_bits()))
        );
        let exile_record = game
            .get::<zones::LeftZone>(Entity::from(knight_1))
            .expect("exiled token leaves a record");
        assert!(game.app.world().get_entity(*exile_record).is_err());
        Ok(())
    }
}
