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

pub fn assert_attack_trigger_parity(game: &mut testing::MockGame, event: events::Attack) {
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
                let holder = match pending.event_args.arg(events::Attack::ATTACKER) {
                    Some(logic::ArgValue::Entity(found)) => Some(found),
                    _ => None,
                };
                assert!(
                    ordinal.is_some() && holder.is_some(),
                    "attack trigger parity maps pending trigger {pending:?} to an ordinal and holder"
                );
                cursors.insert(pending.source, ordinal.unwrap_or(start).saturating_add(1));
                rust_matches.push(legality::TriggerMatch {
                    source: pending.source,
                    ability_ordinal: ordinal.unwrap_or(start),
                    holder: holder.unwrap_or(event.attacker),
                });
            }
            rust_matches.sort();
            let datalog = legality::DatalogLegality::match_attack_triggers(&answers, &event);
            (rust_matches, datalog)
        },
    );
    assert!(outcome.is_ok(), "attack trigger parity check runs");
    let (rust_matches, datalog) = outcome.unwrap_or_else(|_| (Vec::new(), Ok(Vec::new())));
    assert!(
        datalog.is_ok(),
        "datalog attack trigger matching failed: {datalog:?}"
    );
    let mut datalog = datalog.unwrap_or_else(|_| Vec::new());
    datalog.sort();
    assert_eq!(
        datalog, rust_matches,
        "datalog attack trigger matches must equal the rust matches"
    );
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::events;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::ROGUE_KAVU;
    use crate::testing::TestResult;
    use crate::turns;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([ROGUE_KAVU]), P2]);
        let [kavu] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ROGUE_KAVU)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([kavu]),
        ])?;
        game.assert_attack_trigger_parity(events::Attack {
            attacker: *kavu,
            player: p2.id,
        });
        assert_eq!(game.trigger_sources().len(), 1);
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([ROGUE_KAVU, GRIZZLY_BEARS]), P2]);
        let [kavu] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ROGUE_KAVU)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([kavu, bears]),
        ])?;
        game.assert_attack_trigger_parity(events::Attack {
            attacker: *kavu,
            player: p2.id,
        });
        game.assert_attack_trigger_parity(events::Attack {
            attacker: *bears,
            player: p2.id,
        });
        assert_eq!(game.trigger_sources().len(), 0);
        Ok(())
    }
}
