use crate::logic;
use crate::terms;

pub fn until_end_of_combat(effect: logic::Effect) -> logic::Effect {
    logic::Effect {
        duration: terms::Duration::UntilEndOfCombat,
        ..effect
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use crate::cards;

    use super::until_end_of_combat;

    #[test]
    fn test_usage() {
        let combat = until_end_of_combat(card_text::get(cards::PowerToughness {
            power: 1,
            toughness: 0,
        }));
        assert_eq!(combat.duration, terms::Duration::UntilEndOfCombat);
        assert_eq!(
            card_text::get(cards::PowerToughness {
                power: 1,
                toughness: 0,
            })
            .duration,
            terms::Duration::UntilEndOfTurn
        );
    }
}
