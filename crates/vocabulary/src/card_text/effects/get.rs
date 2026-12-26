use crate::logic;

#[must_use]
pub fn get<G: logic::Gets>(got: G) -> G::Output {
    G::build(logic::Effect::from_kind(got.kind()))
}
