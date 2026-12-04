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
    use crate::ATTACKS_ALONE;
    use crate::THIS;
    use crate::YOU;
    use crate::card_text;
    use crate::card_text::abilities::typed_trigger::TypedTrigger;
    use crate::card_text::abilities::whenever_roles;
    use crate::events;
    use crate::logic;
    use crate::pt;
    use crate::terms;

    use super::provided;

    #[test]
    fn test_usage() {
        let typed: TypedTrigger<events::Attack> = provided(card_text::creature(), ATTACKS_ALONE);
        assert_eq!(
            terms::TriggerEvent::from(typed),
            terms::TriggerEvent::Provided {
                subject: card_text::creature(),
                definition: ATTACKS_ALONE.into(),
            }
        );
        let typed_composite = provided(
            card_text::creature(),
            ATTACKS_ALONE & !logic::Condition::True,
        );
        assert_eq!(
            terms::TriggerEvent::from(typed_composite),
            terms::TriggerEvent::Provided {
                subject: card_text::creature(),
                definition: logic::Definition::from(
                    (*(ATTACKS_ALONE & !logic::Condition::True)).clone()
                ),
            }
        );
        let exalted = whenever_roles(
            (card_text::creature() & card_text::controlled_by(YOU)).provided(ATTACKS_ALONE),
            |attack| attack.attacker().get(pt!(+1, +1)),
        );
        assert_eq!(
            exalted.event,
            terms::TriggerEvent::from(provided(
                card_text::creature() & card_text::controlled_by(YOU),
                ATTACKS_ALONE,
            ))
        );
        let prowess = whenever_roles(
            YOU.cast(card_text::spell() & !card_text::creature()),
            |_| THIS.get(pt!(+1, +1)),
        );
        assert_eq!(
            prowess.event,
            terms::TriggerEvent::from(YOU.cast(card_text::spell() & !card_text::creature()))
        );
    }
}
