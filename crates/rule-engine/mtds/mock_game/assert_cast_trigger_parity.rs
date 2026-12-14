use std::collections::BTreeMap;

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::Entity;
use bevy::prelude::Query;
use bevy::prelude::With;
use vocabulary::logic;

use crate::cards;
use crate::events;
use crate::legality;
use crate::rules;
use crate::stack;
use crate::testing;

pub fn assert_cast_trigger_parity(game: &mut testing::MockGame, event: events::Cast) {
    let outcome = game.app.world_mut().run_system_once(
        move |answers: rules::Rules,
              sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>| {
            let mut queue = stack::TriggerQueue::default();
            queue.push_provided(&event, sources.iter(), &answers);
            let mut rust_matches = Vec::new();
            let mut cursors: BTreeMap<Entity, usize> = BTreeMap::new();
            for pending in queue.iter() {
                let start = cursors.get(&pending.source).copied().unwrap_or(0);
                let abilities = answers.characteristics(pending.source, true).triggered_abilities;
                let ordinal = (start..abilities.len())
                    .find(|index| abilities.get(*index) == Some(&pending.ability));
                let holder = match pending.event_args.arg(events::Cast::SPELL) {
                    Some(logic::ArgValue::Entity(found)) => Some(found),
                    _ => None,
                };
                assert!(
                    ordinal.is_some() && holder.is_some(),
                    "cast trigger parity maps pending trigger {pending:?} to an ordinal and holder"
                );
                cursors.insert(pending.source, ordinal.unwrap_or(start).saturating_add(1));
                rust_matches.push(legality::TriggerMatch {
                    source: pending.source,
                    ability_ordinal: ordinal.unwrap_or(start),
                    holder: holder.unwrap_or(event.spell),
                });
            }
            rust_matches.sort();
            let datalog = legality::DatalogLegality::match_cast_triggers(&answers, &event);
            (rust_matches, datalog)
        },
    );
    assert!(outcome.is_ok(), "cast trigger parity check runs");
    let (rust_matches, datalog) = outcome.unwrap_or_else(|_| (Vec::new(), Ok(Vec::new())));
    assert!(
        datalog.is_ok(),
        "datalog cast trigger matching failed: {datalog:?}"
    );
    let mut datalog = datalog.unwrap_or_else(|_| Vec::new());
    datalog.sort();
    assert_eq!(
        datalog, rust_matches,
        "datalog cast trigger matches must equal the rust matches"
    );
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::events;
    use crate::mana;
    use crate::players;
    use crate::testing::Card;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;

    #[test]
    fn test_usage() -> TestResult {
        const MONASTERY_SWIFTSPEAR: Card =
            Card::from_reference(vocabulary::testing::MONASTERY_SWIFTSPEAR);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([MONASTERY_SWIFTSPEAR]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [their_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bolt).targeting(their_bears)])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.assert_cast_trigger_parity(events::Cast {
            spell: *bolt_on_stack,
            caster: players::PlayerId(*p1),
        });
        assert_eq!(game.trigger_sources().len(), 1);
        Ok(())
    }
}
