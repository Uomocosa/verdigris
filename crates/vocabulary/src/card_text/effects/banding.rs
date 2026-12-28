use crate::logic;
use crate::terms;

#[must_use]
pub fn attack_in_a_band() -> terms::Modification {
    terms::Modification::Banding(Box::new(terms::Banding::plain()))
}

#[must_use]
pub fn attack_in_a_band_with(quality: logic::Filter) -> terms::Modification {
    terms::Modification::Banding(Box::new(terms::Banding::bands_with_other(quality)))
}
