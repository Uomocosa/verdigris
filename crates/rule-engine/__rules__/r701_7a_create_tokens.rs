use bevy::prelude::{Commands, MessageReader, MessageWriter, Query, With};

use crate::Attempt;
use crate::BATTLEFIELD;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::zones;
use vocabulary::logic::event::Event;

/// 701.7a To create one or more tokens with certain characteristics, put the specified number of
/// tokens with the specified characteristics onto the battlefield.
///
/// # Notes
///
/// 701.7b orders replacement effects before and after continuous effects that modify a token's
/// characteristics. No replacement effect exists yet, so a token is put onto the battlefield with
/// the characteristics its creation effect defines.
///
/// 111.1/400.7: a token is created on the battlefield, so its move has no prior zone.
pub fn r701_7a_create_tokens(
    mut commands: Commands,
    mut requested: MessageReader<Resolve<events::Create>>,
    mut entering: MessageWriter<Attempt<events::MoveToZone>>,
    mut did_creations: MessageWriter<Did<events::Create>>,
    owners: Query<&cards::Owner>,
    enters_tapped: Query<(), With<cards::EnteringTapped>>,
    in_zones: Query<&zones::InZone>,
    zones: zones::ZoneLookup,
) {
    for request in requested.read() {
        let Ok(owner) = owners.get(request.token) else {
            continue;
        };
        if in_zones.get(request.token).is_ok() {
            did_creations.write(Did(**request));
            continue;
        }
        let Some(battlefield) = zones.find(BATTLEFIELD, Some(**owner)) else {
            continue;
        };
        let is_entering_tapped = enters_tapped.contains(request.token);
        bevy::log::trace!(target: "verdigris::701.7a", token = ?request.token, is_entering_tapped, "a created token is put onto the battlefield");
        entering.write(Attempt(events::MoveToZone {
            exiled_by: None,
            object: request.token,
            to: battlefield,
            from: None,
            cause: events::Create::ID,
            counters: Vec::new(),
            is_entering_tapped,
            enters_face: None,
            then: None,
        }));
        commands.entity(request.token).remove::<cards::EnteringTapped>();
        did_creations.write(Did(**request));
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn raise_the_alarm_creates_two_soldier_tokens() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([RAISE_THE_ALARM]).mana_pool(mana![1, W]), P2]);
        let [raise_the_alarm] = game.player(p1).cards_in(HAND).exactly::<1>(RAISE_THE_ALARM)?;
        game.play([p1.cast(raise_the_alarm).pass_priority(), p2.pass_priority()])?;

        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 2);
        assert_eq!(
            game.player(p1).cards_in(BATTLEFIELD).matching(SOLDIER_TOKEN).len(),
            2
        );
        assert!(game.player(p1).cards_in(GRAVEYARD).has(RAISE_THE_ALARM));
        let [soldier, other_soldier] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SOLDIER_TOKEN)?;
        assert!(game.has::<cards::Token>(soldier));
        assert!(
            game.did_rows::<events::Create>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Entity((*soldier).to_bits()))
        );
        for token in [soldier, other_soldier] {
            assert_eq!(
                game.get::<cards::EffectiveColors>(token).unwrap().to_vec(),
                vec![cards::Color::White]
            );
            let definition = game.get::<cards::CardDefinition>(token).unwrap();
            assert_eq!(definition.cost, cards::Cost::default());
        }
        Ok(())
    }

    #[test]
    fn no_tokens_stops_raise_the_alarm_from_leaving_any_soldier_on_the_battlefield() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([RAISE_THE_ALARM]).battlefield([TEST_NO_TOKENS]).mana_pool(mana![1, W]),
            P2,
        ]);
        let [raise_the_alarm] = game.player(p1).cards_in(HAND).exactly::<1>(RAISE_THE_ALARM)?;

        game.play([p1.cast(raise_the_alarm).pass_priority(), p2.pass_priority()])?;

        assert!(game.player(p1).cards_in(BATTLEFIELD).has_no(SOLDIER_TOKEN));
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 1);
        assert!(game.app.world().iter_entities().all(|entity| !entity.contains::<cards::Token>()));
        Ok(())
    }
}
