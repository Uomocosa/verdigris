use crate::events;
use bevy::prelude::{Commands, Has, MessageReader, MessageWriter, Query, ResMut};

use crate::Did;
use crate::GRAVEYARD;
use crate::Resolve;
use crate::StateBasedActionsPerformed;
use crate::cards;
use crate::zones;

/// 404.1. A player’s graveyard is their discard pile. Any object that’s countered, discarded,
/// destroyed, or sacrificed is put on top of its owner’s graveyard, as is any instant or sorcery
/// spell that’s finished resolving. Each player’s graveyard starts out empty.
pub fn r404_1_put_into_graveyard(
    mut proceeds: MessageReader<Resolve<events::PutIntoGraveyard>>,
    mut did_graveyards: MessageWriter<Did<events::PutIntoGraveyard>>,
    mut commands: Commands,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    cards: Query<(&cards::CardDefinition, &cards::Owner, Has<cards::Token>)>,
    zones: zones::ZoneLookup,
) {
    for event in proceeds.read() {
        let Ok((definition, owner, has_token)) = cards.get(event.object) else {
            continue;
        };
        let Some(graveyard) = zones.find(GRAVEYARD, Some(**owner)) else {
            continue;
        };
        zones::move_object(
            &mut commands,
            event.object,
            definition.clone(),
            *owner,
            has_token.then_some(cards::Token),
            graveyard,
        );
        did_graveyards.write(Did(**event));
        **state_based_actions_performed = true;
    }
}

#[cfg(test)]
mod tests {
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn an_effect_about_creatures_does_not_keep_an_aura() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([HOLY_STRENGTH]).mana_pool(mana![W]).battlefield([TEST_NO_BURIALS]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]).battlefield([GRIZZLY_BEARS]),
        ]);
        let [strength] = game.player(p1).cards_in(HAND).exactly::<1>(HOLY_STRENGTH)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(strength).targeting(bears).pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;

        assert!(game.moved(strength).to(GRAVEYARD).of(p1));
        Ok(())
    }
}
