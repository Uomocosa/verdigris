use crate::CREATURE_TYPES;
use crate::logic;
use crate::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SharingA {
    quality: terms::SharedQuality,
}

impl SharingA {
    #[must_use]
    pub fn with(self, who: impl Into<terms::ArgRef>) -> logic::Filter {
        let who = who.into();
        logic::Filter::from_condition(match self.quality {
            terms::SharedQuality::Color => logic::Condition::Any(
                [
                    terms::Color::White,
                    terms::Color::Blue,
                    terms::Color::Black,
                    terms::Color::Red,
                    terms::Color::Green,
                ]
                .into_iter()
                .map(|color| {
                    logic::Condition::Color(color) & logic::Condition::Color(color).of(who)
                })
                .collect(),
            ),
            terms::SharedQuality::CreatureType => logic::Condition::Any(
                CREATURE_TYPES
                    .iter()
                    .copied()
                    .map(|subtype| {
                        logic::Condition::Subtype(subtype)
                            & logic::Condition::Subtype(subtype).of(who)
                    })
                    .collect(),
            ),
        })
    }
}

#[must_use]
pub fn sharing_a(quality: impl Into<terms::SharedQuality>) -> SharingA {
    SharingA {
        quality: quality.into(),
    }
}
