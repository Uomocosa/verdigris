use vocabulary::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaymentChoice {
    MayPay {
        colors: Vec<terms::Color>,
        with: terms::CostPart,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingTopKind {
    Exile,
    Reveal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastCostOrigin {
    Alternative,
    Additional,
    Base,
}
