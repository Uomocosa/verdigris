use crate::logic;

/// “any number of” cards matching a filter, chosen by a player (608.2d). The count is the
/// number the player picks, which the entering choice of 702.38a reads back as `ChosenAsEnters`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AnyNumberOf {
    pub filter: logic::Filter,
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::AnyNumberOf;

    #[test]
    fn test_usage() {
        let any = AnyNumberOf {
            filter: logic::Filter::card(),
        };
        assert_eq!(
            any,
            terms::AnyNumberOf {
                filter: logic::Filter::card()
            }
        );
    }
}
