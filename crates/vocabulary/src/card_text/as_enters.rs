use crate::BATTLEFIELD;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

#[must_use]
pub fn any_number_of(filter: impl Into<logic::Filter>) -> terms::AnyNumberOf {
    terms::AnyNumberOf {
        filter: filter.into(),
    }
}

#[must_use]
pub const fn reveal(cards: terms::AnyNumberOf) -> terms::EnteringChoice {
    terms::EnteringChoice::Reveal(cards)
}

#[must_use]
pub fn as_enters(choice: impl Into<terms::EnteringChoice>) -> terms::AsEntering {
    terms::AsEntering {
        choice: choice.into(),
    }
}

impl terms::AsEntering {
    #[must_use]
    pub fn then(
        self,
        follow: impl FnOnce(logic::ChosenAsEnters) -> terms::Replacement,
    ) -> terms::Replacement {
        let Self { choice } = self;
        let follow = follow(logic::ChosenAsEnters);
        let terms::Replacement::Rule(rule) = &follow;
        let terms::Change::Modify {
            modification: then, ..
        } = &rule.change
        else {
            return follow;
        };
        let then = then.clone();
        terms::Replacement::Rule(Box::new(terms::RuleChange {
            target: terms::Target::event::<events::MoveToZone>(),
            change: terms::Change::Modify {
                holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
                when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
                modification: terms::EnteringModification::AsEnters {
                    choice: Box::new(choice),
                    then: Box::new(then),
                },
            },
        }))
    }
}
