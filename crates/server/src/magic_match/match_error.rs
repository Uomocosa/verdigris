use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchError {
    UnknownDeck,
    UnknownCard,
    WrongNumberOfDecks,
    WrongSeat,
    StaleRevision,
    NoMovesSelected,
    ContradictoryMoves,
    UnexpectedAmounts,
    WrongAmounts,
    UnknownMove,
    NotYourMove,
    Refused(String),
}

impl fmt::Display for MatchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownDeck => formatter.write_str("That deck is not ready to play"),
            Self::UnknownCard => formatter.write_str("A card of that deck is not available"),
            Self::WrongNumberOfDecks => formatter.write_str("A game needs one deck per seat"),
            Self::WrongSeat => formatter.write_str("There is no such seat"),
            Self::StaleRevision => {
                formatter.write_str("This view is out of date; look at the game again")
            }
            Self::NoMovesSelected => formatter.write_str("Choose a move first"),
            Self::ContradictoryMoves => formatter.write_str("Those moves cannot be taken together"),
            Self::UnexpectedAmounts => formatter.write_str("That move takes no amount"),
            Self::WrongAmounts => formatter.write_str("Give one amount for every move"),
            Self::UnknownMove => formatter.write_str("There is no such move"),
            Self::NotYourMove => formatter.write_str("It is not your move"),
            Self::Refused(reason) => formatter.write_str(reason),
        }
    }
}

impl std::error::Error for MatchError {}
