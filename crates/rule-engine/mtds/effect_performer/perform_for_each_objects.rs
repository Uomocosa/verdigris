use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;

pub fn perform_for_each_objects<E: Event>(
    performer: &rules::EffectPerformer,
    filter: &logic::Filter,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
) -> Vec<rules::EffectOutput> {
    let rounds = performer.group_objects(filter, context);
    bevy::log::trace!(
        target: "verdigris::608.2c",
        ?rounds,
        effect = ?effect.kind,
        "for_each: applying the effect once per named object"
    );
    let mut outputs = Vec::new();
    for object in rounds {
        let bound = performer.bind_each_object(effect, object);
        outputs.extend(performer.perform(&bound, context));
    }
    outputs
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::card_text;
    use magic_vocabulary::terms;

    use super::perform_for_each_objects;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let _bears = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let event = events::Draw {
            drawn: Vec::new(),
            player: p1.id,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let effect = card_text::for_each(effects::creature(), card_text::destroy);
                let terms::EffectKind::ForEachObjects {
                    filter,
                    effect: nested,
                } = &effect.kind
                else {
                    panic!("a for_each effect over objects");
                };
                let outputs =
                    perform_for_each_objects(&rules::EffectPerformer, filter, nested, &context);
                assert_eq!(outputs.len(), 3, "one round per creature");
                let grouped = card_text::destroy(card_text::each(effects::creature()));
                let grouped_outputs = rules::EffectPerformer.perform(&grouped, &context);
                assert_eq!(
                    outputs.len(),
                    grouped_outputs.len(),
                    "for_each over objects does what the group verb does (608.2f)"
                );
            })
            .unwrap();
        Ok(())
    }
}
