use vocabulary::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaymentChoice {
    Delve,
    ConvokeColor(terms::Color),
    ConvokeGeneric,
    Improvise,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastCostOrigin {
    Alternative,
    Additional,
    Base,
}
