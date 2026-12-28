use crate::terms;

#[must_use]
pub fn choose_sector_designation(
    sectors: impl IntoIterator<Item = terms::Designation>,
) -> terms::Modification {
    terms::Modification::SectorChoice(Box::new(terms::SectorChoice::new(
        sectors.into_iter().collect(),
    )))
}
