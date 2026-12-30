use crate::card_text;
use crate::logic;
use crate::terms;

pub fn when_you_do(
    effect: logic::Effect,
    follow_up: impl FnOnce(logic::Created) -> logic::Effect,
) -> logic::Effect {
    let triggered = terms::TriggeredAbility {
        pair: None,
        keyword: None,
        event: terms::TriggerEvent::Immediately,
        intervening_if: None,
        effect: follow_up(logic::Created),
        functions_in: None,
    };
    let delayed = card_text::delayed(triggered);
    let mut parts: Vec<logic::Effect> = Vec::new();
    let mut current = effect;
    loop {
        if let Some(next) = current.then.take() {
            parts.push(current);
            current = *next;
        } else {
            parts.push(current & delayed);
            break;
        }
    }
    let mut rebuilt =
        parts.pop().unwrap_or_else(|| logic::Effect::from_kind(terms::EffectKind::Nothing));
    while let Some(mut part) = parts.pop() {
        part.then = Some(Box::new(rebuilt));
        rebuilt = part;
    }
    rebuilt
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use super::when_you_do;

    #[test]
    fn test_usage() {
        let effect = when_you_do(card_text::draw(1), |_| card_text::draw(2));
        let Some(terms::EffectKind::CreateDelayedTrigger(triggered)) = &effect.follow_ups[0] else {
            panic!("when_you_do creates a delayed trigger after this effect");
        };
        assert_eq!(triggered.event, terms::TriggerEvent::Immediately);
        assert_eq!(
            triggered.effect.kind,
            terms::EffectKind::Draw(terms::Amount::Fixed(2))
        );
    }
}
