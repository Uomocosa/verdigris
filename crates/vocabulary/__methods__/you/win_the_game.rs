use crate::logic;
use crate::terms;

pub const fn win_the_game(_: logic::You) -> terms::EventTemplate {
    terms::EventTemplate::WinGame {
        who: terms::arg_ref::YOU,
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::win_the_game;

    #[test]
    fn test_usage() {
        assert_eq!(
            win_the_game(logic::You),
            terms::EventTemplate::WinGame {
                who: terms::arg_ref::YOU
            }
        );
    }
}
