use crate::StoredSeat;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Start,
    Waiting,
    Board,
    Closed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Connect {
    #[default]
    No,
    Yes,
    Reconnect,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum JoinState {
    #[default]
    None,
    Creating,
    Joining,
    Rejoining,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum StoredSeatAction {
    #[default]
    None,
    Store(StoredSeat),
    Forget,
}
