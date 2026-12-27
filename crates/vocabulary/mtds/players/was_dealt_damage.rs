use crate::DEAL_DAMAGE;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

pub fn was_dealt_damage(players: logic::Players) -> terms::Happened {
    card_text::happened(
        DEAL_DAMAGE & logic::Filter::from(players).of(events::DealDamage::RECIPIENT),
    )
}

#[cfg(test)]
mod tests {
    use crate::DEAL_DAMAGE;
    use crate::OPPONENT;
    use crate::card_text;
    use crate::events;
    use crate::logic;

    use super::was_dealt_damage;

    #[test]
    fn test_usage() {
        assert_eq!(
            was_dealt_damage(OPPONENT),
            card_text::happened(
                DEAL_DAMAGE & logic::Filter::from(OPPONENT).of(events::DealDamage::RECIPIENT),
            )
        );
    }
}
