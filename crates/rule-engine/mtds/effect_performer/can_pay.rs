use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

use crate::cards;
use crate::players;
use crate::rules;

pub fn can_pay<E: Event>(
    performer: &rules::EffectPerformer,
    scaled: &terms::ScaledCost,
    payer: players::PlayerId,
    context: &rules::EffectContext<'_, E>,
) -> bool {
    let count = performer.resolve_amount(&scaled.times, context);
    let total = scaled.cost.times(count);
    let Ok(held) = context.answers.entities.get(*payer) else {
        return false;
    };
    let Some(pool) = held.get::<cards::ManaPool>() else {
        return false;
    };
    let mut trial = *pool;
    let paid_from_pool = trial.pay(total);
    let has_mana_source = context.answers.has_mana_source(payer);
    bevy::log::debug!(
        target: "verdigris::118.12",
        ?scaled,
        ?payer,
        count,
        ?total,
        paid_from_pool,
        has_mana_source,
        "whether the cost can be paid"
    );
    paid_from_pool || has_mana_source
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::cost;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::can_pay;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.mana_pool(mana![1, B]), P2]);
        let event = events::Draw {
            drawn: Vec::new(),
            player: p1.id,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let performer = rules::EffectPerformer;
                let one_black = terms::ScaledCost {
                    cost: cost![1, B],
                    times: terms::Amount::Fixed(1),
                };
                assert!(can_pay(&performer, &one_black, p1.id, &context));
                let one_red = terms::ScaledCost {
                    cost: cost![1, R],
                    times: terms::Amount::Fixed(1),
                };
                assert!(!can_pay(&performer, &one_red, p1.id, &context));
            })
            .unwrap();
    }
}
