use bevy::prelude::{MessageReader, MessageWriter, Query};

use crate::Attempt;
use crate::BATTLEFIELD;
use crate::Did;
use crate::cards;
use crate::events;
use crate::rules;
use crate::zones;
use vocabulary::terms;

/// 122.6a If an object enters the battlefield with counters on it, the effect causing the object to
/// be given counters may specify which player puts those counters on it. If the effect doesn’t
/// specify a player, the object’s controller puts those counters on it.
///
/// # Notes
///
/// 122.6a also says "the effect causing the object to be given counters may specify which player
/// puts those counters on it. If the effect doesn’t specify a player, the object’s controller puts
/// those counters on it." `PutCounters` has no argument for that player, so this system cannot
/// express who puts the counters on the entering permanent.
///
/// 122.6 and 614.1c: "[This permanent] enters with . . ." is a replacement effect on the move, so
/// the counters belong to the move itself. Until Z6 this stays a post-entry `PutCounters`
/// announcement.
pub fn r122_6a_enters_with_counters(
    mut entered: MessageReader<Did<events::EnterTheBattlefield>>,
    mut moved: MessageReader<Did<events::PutIntoZone>>,
    mut given: MessageWriter<Attempt<events::PutCounters>>,
    definitions: Query<&cards::CardDefinition>,
    left_zones: Query<&zones::LeftZone>,
    answers: rules::Rules,
) {
    for event in entered.read() {
        let Ok(definition) = definitions.get(event.permanent) else {
            continue;
        };
        given.write_batch(definition.enters_with_counters().map(|amount| {
            Attempt(events::PutCounters {
                recipient: event.permanent,
                kind: amount.kind,
                amount: match &amount.count {
                    terms::Amount::Fixed(count) => *count,
                    terms::Amount::FromArg(_)
                    | terms::Amount::Characteristic(_)
                    | terms::Amount::Count(_)
                    | terms::Amount::Minus(..)
                    | terms::Amount::Times(..) => 0,
                },
            })
        }));
    }
    for event in moved.read() {
        if !answers.zones.contains(BATTLEFIELD, event.to) {
            continue;
        }
        let Ok(entered_from) = left_zones.get(event.object) else {
            continue;
        };
        let permanent = **entered_from;
        given.write_batch(event.counters.iter().map(|amount| {
            Attempt(events::PutCounters {
                recipient: permanent,
                kind: amount.kind,
                amount: match &amount.count {
                    terms::Amount::Fixed(count) => *count,
                    terms::Amount::FromArg(_)
                    | terms::Amount::Characteristic(_)
                    | terms::Amount::Count(_)
                    | terms::Amount::Minus(..)
                    | terms::Amount::Times(..) => 0,
                },
            })
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::counters;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, HAND};

    #[test]
    fn a_creature_without_an_enters_with_ability_gets_no_counters() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(game.get::<counters::Counters>(entered).is_none());
        Ok(())
    }
}
