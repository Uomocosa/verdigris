use crate::events;
use crate::players;
use crate::rules;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn search_outputs<E: Event>(
    _performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    affected: &[players::PlayerId],
    kind: &terms::EffectKind,
    cause: rules::EventId,
    amount: impl Fn(terms::Amount) -> u32,
) -> Vec<rules::EffectOutput> {
    let terms::EffectKind::Search {
        count,
        zone,
        filter,
        then,
    } = kind
    else {
        return Vec::new();
    };
    let controller_only = [context.controller];
    let affected = if affected.is_empty() {
        &controller_only[..]
    } else {
        affected
    };
    let source = context.source;
    let spell = context
        .event
        .arg(events::AbilityContext::SPELL_OR_ABILITY)
        .and_then(|value| value.entity())
        .unwrap_or(source);
    affected
        .iter()
        .map(|player| {
            rules::EffectOutput::Event(rules::AnyEvent::Search(events::Search {
                player: *player,
                cause,
                source,
                spell,
                count: amount(count.clone()),
                filter: filter.clone(),
                zone: *zone,
                then: then.clone(),
                found: Vec::new(),
            }))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::terms;

    use super::search_outputs;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let event = events::Draw {
            drawn: Vec::new(),
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let kind = terms::EffectKind::Search {
                    count: terms::Amount::Fixed(1),
                    zone: terms::Zone::Exile,
                    filter: effects::creature(),
                    then: None,
                };
                let outputs = search_outputs(
                    &rules::EffectPerformer,
                    &context,
                    &[player],
                    &kind,
                    rules::EventId("701.23a/search"),
                    |amount| match amount {
                        terms::Amount::Fixed(fixed) => fixed,
                        _ => 0,
                    },
                );
                assert_eq!(outputs.len(), 1);
                let bare = search_outputs(
                    &rules::EffectPerformer,
                    &context,
                    &[],
                    &kind,
                    rules::EventId("701.23a/search"),
                    |amount| match amount {
                        terms::Amount::Fixed(fixed) => fixed,
                        _ => 0,
                    },
                );
                assert_eq!(bare.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::Search(searched)) = &bare[0] else {
                    panic!("expected one search output");
                };
                assert_eq!(searched.player, context.controller);
            })
            .unwrap();
    }
}
