use crate::logic;
use crate::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SharingA {
    quality: terms::SharedQuality,
}

impl SharingA {
    #[must_use]
    pub fn with(self, who: impl Into<terms::ArgRef>) -> logic::Filter {
        match self.quality {
            terms::SharedQuality::Color => logic::Filter::sharing_a_color_with(who),
            terms::SharedQuality::CreatureType => logic::Filter::sharing_a_creature_type_with(who),
        }
    }
}

#[must_use]
pub fn sharing_a(quality: impl Into<terms::SharedQuality>) -> SharingA {
    SharingA {
        quality: quality.into(),
    }
}
