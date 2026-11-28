use frogmyr::Rel;

#[derive(Debug, Clone, Copy)]
pub struct AttackDatalog;

impl AttackDatalog {
    pub(crate) const ATTACK_CANDIDATE: Rel = Rel("attack_candidate");
    pub(crate) const HAS: Rel = Rel("has");
    pub(crate) const CREATURE: &'static str = "creature";
    pub(crate) const ON_BATTLEFIELD: &'static str = "on_battlefield";
    pub(crate) const TAPPED: &'static str = "tapped";
    pub(crate) const SUMMONING_SICK: &'static str = "summoning_sick";
}
