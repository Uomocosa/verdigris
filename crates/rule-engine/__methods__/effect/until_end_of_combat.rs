use crate::effects;

pub fn until_end_of_combat(effect: effects::Effect) -> effects::Effect {
    effects::Effect {
        duration: effects::Duration::UntilEndOfCombat,
        ..effect
    }
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::pt;

    use super::until_end_of_combat;

    #[test]
    fn test_usage() {
        let combat = until_end_of_combat(effects::get(pt!(1, 0)));
        assert_eq!(combat.duration, effects::Duration::UntilEndOfCombat);
        assert_eq!(
            effects::get(pt!(1, 0)).duration,
            effects::Duration::UntilEndOfTurn
        );
    }
}
