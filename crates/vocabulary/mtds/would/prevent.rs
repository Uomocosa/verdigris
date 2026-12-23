use crate::events;
use crate::logic;
use crate::terms;

pub fn prevent<E: logic::event::Event + logic::RoleSet>(
    would: logic::Would<E>,
    amount: impl Into<terms::Amount>,
) -> terms::Continuous {
    terms::Continuous {
        filter: would.filter,
        as_long_as: None,
        functions_in: None,
        pair: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<E>(),
            change: terms::Change::Prevent {
                holder: terms::ArgRef::Arg(events::DealDamage::RECIPIENT),
                when: would.when,
                amount: amount.into(),
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::DEAL_DAMAGE;
    use crate::card_text;
    use crate::creature;
    use crate::events;
    use crate::terms;

    use super::prevent;

    #[test]
    fn test_usage() {
        let ability = prevent(
            card_text::if_a(creature()).would(DEAL_DAMAGE),
            terms::KeywordAmount(1),
        );
        assert_eq!(ability.filter, creature());
        let terms::Modification::Rule(change) = &ability.modification else {
            panic!("prevent is a rule change");
        };
        assert_eq!(change.target, terms::Target::event::<events::DealDamage>());
        let terms::Change::Prevent { holder, amount, .. } = &change.change else {
            panic!("prevent change");
        };
        assert_eq!(*holder, terms::ArgRef::Arg(events::DealDamage::RECIPIENT));
        assert_eq!(*amount, terms::Amount::Fixed(1));
    }
}
