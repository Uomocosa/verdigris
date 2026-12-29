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

pub trait AsEnteringArg {
    type Output;

    fn into_as_entering(self) -> Self::Output;
}

impl AsEnteringArg for terms::EnteringChoice {
    type Output = terms::AsEntering;

    fn into_as_entering(self) -> Self::Output {
        terms::AsEntering { choice: self }
    }
}

impl AsEnteringArg for logic::CostOrEffect {
    type Output = terms::AsEntering;

    fn into_as_entering(self) -> Self::Output {
        terms::AsEntering {
            choice: self.into(),
        }
    }
}

impl AsEnteringArg for card_text::ChooseAnOpponent {
    type Output = terms::AsEntering;

    fn into_as_entering(self) -> Self::Output {
        terms::AsEntering {
            choice: self.into(),
        }
    }
}

impl AsEnteringArg for terms::EnteringSacrifice {
    type Output = terms::AsEntering;

    fn into_as_entering(self) -> Self::Output {
        terms::AsEntering {
            choice: terms::EnteringChoice::from(self),
        }
    }
}

impl AsEnteringArg for logic::Delayed {
    type Output = terms::Replacement;

    fn into_as_entering(self) -> Self::Output {
        let Self(effect) = self;
        terms::Replacement::Rule(Box::new(terms::RuleChange {
            target: terms::Target::event::<events::MoveToZone>(),
            change: terms::Change::Modify {
                holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
                when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
                modification: terms::EnteringModification::FollowUp(Box::new(effect)),
            },
        }))
    }
}

#[must_use]
pub fn as_enters<Arg: AsEnteringArg>(arg: Arg) -> Arg::Output {
    arg.into_as_entering()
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
                    record_id: None,
                    record_instance: 0,
                },
            },
        }))
    }
}
