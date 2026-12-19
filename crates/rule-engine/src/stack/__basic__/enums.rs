use vocabulary::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaymentChoice {
    Delve,
    ConvokeColor(terms::Color),
    ConvokeGeneric,
    Improvise,
}
