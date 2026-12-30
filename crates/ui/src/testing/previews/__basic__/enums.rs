#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewBoardState {
    BusyBoard,
    BusyBoardMany,
    Opening,
    CanAttack,
    PendingDiscard,
    GameOver,
    GroupedLands,
    OpponentPermanents,
    PlayableBoard,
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
