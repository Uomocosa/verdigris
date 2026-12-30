use magic_vocabulary::card_text;
use magic_vocabulary::terms;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::{alt, cut_err};
use winnow::token::literal;

use crate::grammar;

pub fn ability_line(input: &mut &str) -> ModalResult<Vec<terms::TriggeredAbility>> {
    let whenever = alt((
        literal("Whenever ").map(|_| true),
        literal("When ").map(|_| false),
    ))
    .parse_next(input)?;
    let events = cut_err(grammar::ability_line::AbilityLine::trigger_event).parse_next(input)?;
    cut_err(literal(", ")).parse_next(input)?;
    let this = magic_vocabulary::logic::Filter::from(magic_vocabulary::THIS);
    let this_subject = !events.iter().any(
        |event| matches!(event, terms::TriggerEvent::Provided { subject, .. } if *subject != this),
    );
    let effect = if this_subject {
        cut_err(grammar::ability_line::AbilityLine::this_effect).parse_next(input)?
    } else {
        cut_err(grammar::ability_line::AbilityLine::trigger_effect).parse_next(input)?
    };
    Ok(events
        .into_iter()
        .map(|event| {
            if whenever {
                card_text::whenever(event, |_| effect.clone())
            } else {
                card_text::when(event, |_| effect.clone())
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text;

    use magic_vocabulary::THIS;

    use super::ability_line;

    #[test]
    fn test_usage() {
        let mut input = "When ~ dies, draw a card.";
        let parsed = ability_line(&mut input).expect("spore crawler parses");
        assert_eq!(
            parsed,
            [card_text::when(
                THIS.provided(magic_vocabulary::DIE),
                |_| { card_text::draw(1) }
            )]
        );
    }

    #[test]
    fn whenever_with_a_non_this_trigger_uses_trigger_effect() {
        let mut input = "Whenever another creature enters, you gain 1 life.";
        let parsed = ability_line(&mut input).expect("soul warden parses");
        assert_eq!(
            parsed,
            [card_text::whenever(
                card_text::another(card_text::creature()).provided(magic_vocabulary::ENTER),
                |_| magic_vocabulary::YOU.gain_life(1)
            )]
        );
    }
}
