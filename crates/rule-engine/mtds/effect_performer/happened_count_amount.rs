use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

use crate::events;
use crate::rules;

pub fn happened_count_amount<E: Event>(
    _performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    pattern: &rules::EventPattern,
    window: rules::Window,
    before: Option<terms::ArgRef>,
) -> u32 {
    let bound = before.map(|reference| {
        let spell = context
            .answers
            .resolve(reference, context.event)
            .and_then(|value| match value {
                logic::ArgValue::Entity(entity) => Some(entity),
                _ => None,
            })
            .or_else(|| {
                (reference == terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY))
                    .then_some(context.source)
            });
        let (Some(spell), Ok(history)) = (spell, context.answers.history.single()) else {
            return 0;
        };
        context.answers.spell_cast_seq(history, spell).unwrap_or(0)
    });
    context
        .answers
        .happened_count(pattern, window, context.event, None, bound)
        .and_then(|count| u32::try_from(count).ok())
        .unwrap_or_default()
}

// no test_usage necessary
