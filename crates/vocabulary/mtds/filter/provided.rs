use crate::card_text;
use crate::logic;
use crate::terms;

pub fn provided<E: logic::RoleSet>(
    subject: logic::Filter,
    definition: logic::Definition<E>,
) -> card_text::abilities::typed_trigger::TypedTrigger<E> {
    card_text::abilities::typed_trigger::TypedTrigger::new(
        terms::TriggerEvent::Provided {
            subject,
            definition: definition.erase(),
        }
        .into(),
    )
}

#[cfg(test)]
mod tests {
    use crate::ATTACK_ALONE;
    use crate::THIS;
    use crate::YOU;
    use crate::card_text;
    use crate::card_text::abilities::typed_trigger::TypedTrigger;
    use crate::events;
    use crate::logic;
    use crate::pt;
    use crate::terms;

    use super::provided;

    #[test]
    fn test_usage() {
        let typed: TypedTrigger<events::Attack> = provided(card_text::creature(), ATTACK_ALONE);
        assert_eq!(
            terms::TriggerEvent::from(typed),
            terms::TriggerEvent::Provided {
                subject: card_text::creature(),
                definition: ATTACK_ALONE.into(),
            }
        );
        let typed_composite = provided(
            card_text::creature(),
            ATTACK_ALONE & !logic::Condition::True,
        );
        assert_eq!(
            terms::TriggerEvent::from(typed_composite),
            terms::TriggerEvent::Provided {
                subject: card_text::creature(),
                definition: logic::Definition::from(
                    (*(ATTACK_ALONE & !logic::Condition::True)).clone()
                ),
            }
        );
        let exalted = card_text::whenever(
            (card_text::creature() & card_text::controlled_by(YOU)).provided(ATTACK_ALONE),
            |attack| attack.attacker().get(pt!(+1, +1)).until_end_of_turn(),
        );
        assert_eq!(
            exalted.event,
            terms::TriggerEvent::from(provided(
                card_text::creature() & card_text::controlled_by(YOU),
                ATTACK_ALONE,
            ))
        );
        let prowess = card_text::whenever(
            YOU.cast(card_text::spell() & !card_text::creature()),
            |_| THIS.get(pt!(+1, +1)).until_end_of_turn(),
        );
        assert_eq!(
            prowess.event,
            terms::TriggerEvent::from(YOU.cast(card_text::spell() & !card_text::creature()))
        );
    }
}
