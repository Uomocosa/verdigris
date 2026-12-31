use verdigris_rule_engine::actions;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfferedMove {
    pub number: u32,
    pub seat: u32,
    pub action: actions::Action,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManaOffer {
    pub action: actions::Action,
    pub text: String,
    pub card: u64,
}
