use crate::rules;
use vocabulary::logic;
use vocabulary::logic::ArgValue;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn perform<E: Event>(
    performer: &rules::EffectPerformer,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
) -> Vec<rules::EffectOutput> {
    let (affected, permanent_target, object) = performer.resolve_effect_inputs(effect, context);
    let amount = |amount: terms::Amount| -> u32 {
        match amount {
            terms::Amount::Fixed(fixed) => fixed,
            terms::Amount::FromArg(id) => match context.event.arg(id) {
                Some(ArgValue::Amount(found)) => found,
                _ => 0,
            },
        }
    };
    let mut outputs = Vec::new();
    let mut kinds: Vec<terms::EffectKind> = std::iter::once(effect.kind.clone())
        .chain(effect.follow_ups.iter().flatten().cloned())
        .collect();
    let mut index = 0;
    while let Some(kind) = kinds.get(index).cloned() {
        index = index.saturating_add(1);
        if let terms::EffectKind::Conditional {
            when,
            then,
            otherwise,
        } = kind
        {
            let chosen = if context.answers.eval(&when, context.event, context.battlefield_target) {
                then
            } else {
                otherwise
            };
            kinds.insert(index, *chosen);
            continue;
        }
        let cause = context.cause;
        outputs.extend(performer.perform_life_effects(&kind, context, &affected, cause, amount));
        outputs.extend(performer.perform_card_effects(
            &kind,
            context,
            &affected,
            permanent_target,
            cause,
            amount,
        ));
        outputs.extend(performer.perform_game_effects(&kind, context, &affected, cause));
        outputs.extend(performer.perform_destruction_effects(
            &kind,
            context,
            permanent_target,
            cause,
        ));
        outputs.extend(performer.perform_damage_effect(&kind, context, object, cause, amount));
        outputs.extend(performer.perform_special_effects(&kind, context, permanent_target, cause));
        outputs.extend(performer.perform_continuous_effects(
            &kind,
            effect,
            permanent_target,
            cause,
        ));
    }
    outputs
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;
    use vocabulary::terms::arg_ref::HOOKED_PLAYER;

    use super::perform;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let event = events::Draw {
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                let outputs = perform(&rules::EffectPerformer, &effects::draw(1), &context);
                assert_eq!(
                    context.answers.resolve(HOOKED_PLAYER, &event),
                    Some(rules::ArgValue::Player(player))
                );
                assert_eq!(outputs.len(), 1);
            })
            .unwrap();
    }
}
