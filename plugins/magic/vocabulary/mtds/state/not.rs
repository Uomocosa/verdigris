use crate::logic;

pub const fn not(state: logic::State) -> logic::State {
    logic::State {
        held: !state.held,
        ..state
    }
}

#[cfg(test)]
mod tests {
    use crate::logic::State;
    use crate::terms;

    use super::not;

    #[test]
    fn test_usage() {
        let tapped = State::of::<terms::Tapped>();
        assert!(!not(tapped).held);
        assert!(not(not(tapped)).held);
    }
}
