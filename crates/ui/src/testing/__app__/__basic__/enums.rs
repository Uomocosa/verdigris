#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewBoardState {
    Opening,
    CanAttack,
    PendingDiscard,
    GameOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionBarPreviewState {
    Enabled,
    Disabled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardPreviewState {
    UntappedForest,
    UntappedGrizzlyBears,
    TappedGrizzlyBears,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerAreaPreviewState {
    OpeningSeat,
    DamagedSeatWithTappedCreature,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneRowPreviewState {
    EmptyBattlefield,
    PopulatedHand,
}
