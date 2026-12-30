use crate::LORE;
use crate::logic;
use crate::terms;

pub fn chapter_number(ability: &terms::TriggeredAbility) -> Option<u32> {
    let terms::TriggerEvent::Provided { definition, .. } = &ability.event else {
        return None;
    };
    let mut pending: Vec<logic::Condition> = vec![definition.condition()];
    while let Some(condition) = pending.pop() {
        match &condition {
            logic::Condition::All(conditions) | logic::Condition::Any(conditions) => {
                pending.extend(conditions.iter().cloned());
            }
            logic::Condition::Not(inner) | logic::Condition::Of(_, inner) => {
                pending.push((**inner).clone());
            }
            logic::Condition::PlayerValue(
                terms::PlayerQuantity::Counters(kind),
                logic::Comparison::Exactly(n),
            ) if *kind == LORE => return u32::try_from(*n).ok().filter(|n| *n > 0),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use crate::ATTACK;
    use crate::THIS;
    use crate::card_text;
    use crate::card_text::chapter;

    use super::chapter_number;

    #[test]
    fn test_usage() {
        let ability = chapter(2, |_| card_text::draw(1));
        assert_eq!(chapter_number(&ability), Some(2));
        let plain = card_text::whenever(THIS.provided(ATTACK), |_| card_text::draw(1));
        assert_eq!(chapter_number(&plain), None);
    }
}
