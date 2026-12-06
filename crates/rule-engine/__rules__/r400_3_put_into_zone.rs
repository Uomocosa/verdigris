use crate::events;
use bevy::prelude::{Commands, Has, MessageReader, MessageWriter, Query};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::rules;
use crate::zones;
use vocabulary::terms;

/// 400.3. If an object would go to any library, graveyard, or hand other than its owner’s,
/// it goes to its owner’s corresponding zone.
///
/// # See also
///
/// 400.6. If an object would move from one zone to another, determine what event is moving the
/// object. If the object is moving to a public zone and its owner will be able to look at it in
/// that zone, its owner looks at it to see if it has any abilities that would affect the move. If
/// the object is moving to the battlefield, each other player who will be able to look at it in
/// that zone does so. Then any appropriate replacement effects, whether they come from that object
/// or from elsewhere, are applied to that event. If any effects or rules try to do two or more
/// contradictory or mutually exclusive things to a particular object, that object’s controller—or
/// its owner if it has no controller—chooses which effect to apply, and what that effect does.
/// (Note that multiple instances of the same thing may be mutually exclusive; for example, two
/// simultaneous “destroy” effects.) Then the event moves the object.
///
/// # Notes
///
/// The `of` recorded in the event is what the card text names; CR 400.3 decides the destination:
/// "If an object would go to any library, graveyard, or hand other than its owner’s, it goes to
/// its owner’s corresponding zone." Battlefield control follows `under` (110.2a, 610.3c); exile
/// and the stack are shared (400.1).
pub fn r400_3_put_into_zone(
    mut moves: MessageReader<Resolve<events::PutIntoZone>>,
    mut entering: MessageWriter<Attempt<events::EnterTheBattlefield>>,
    mut did_moves: MessageWriter<Did<events::PutIntoZone>>,
    mut commands: Commands,
    objects: Query<(&cards::CardDefinition, &cards::Owner, Has<cards::Token>)>,
    in_zones: Query<&zones::InZone>,
    zones: zones::ZoneLookup,
    answers: rules::Rules,
) {
    for event in moves.read() {
        let Ok((definition, owner, has_token)) = objects.get(event.object) else {
            continue;
        };
        if let Some(from) = event.from {
            let Ok(in_zone) = in_zones.get(event.object) else {
                continue;
            };
            if !zones.contains(from, **in_zone) {
                continue;
            }
        }
        let destination = match event.zone {
            terms::Zone::Battlefield { under, .. } => {
                let controller = answers
                    .resolve(under, &**event)
                    .and_then(|value| match value {
                        rules::ArgValue::Player(player) => Some(player),
                        _ => None,
                    })
                    .unwrap_or(**owner);
                commands.entity(event.object).insert(cards::Controller(controller));
                entering.write(Attempt(events::EnterTheBattlefield {
                    permanent: event.object,
                }));
                did_moves.write(Did((**event).clone()));
                None
            }
            terms::Zone::Owned { name, .. } => Some((terms::ZoneName::from(name), Some(**owner))),
            terms::Zone::Exile | terms::Zone::Stack => {
                Some((terms::ZoneName::from(event.zone), None))
            }
        };
        let Some((zone_name, zone_owner)) = destination else {
            continue;
        };
        let Some(zone) = zones.find(zone_name, zone_owner) else {
            continue;
        };
        zones::move_object(
            &mut commands,
            event.object,
            definition.clone(),
            *owner,
            has_token.then_some(cards::Token),
            zone,
        );
        did_moves.write(Did((**event).clone()));
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn unsummon_returns_a_creature_to_its_owners_hand() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([UNSUMMON]).mana_pool(mana![U]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [unsummon] = game.player(p1).cards_in(HAND).exactly::<1>(UNSUMMON)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(unsummon).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(bears).to(HAND).of(p2));
        assert!(game.player(p2).cards_in(GRAVEYARD).has_no(GRIZZLY_BEARS));
        assert!(
            game.did_rows::<events::PutIntoZone>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Entity((*bears).to_bits()))
        );
        Ok(())
    }
}
