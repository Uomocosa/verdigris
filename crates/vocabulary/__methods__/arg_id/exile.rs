use crate::logic;
use crate::terms;

pub fn exile(id: terms::ArgId) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Exile,
        follow_ups: [None, None, None, None],
        duration: terms::Duration::UntilEndOfTurn,
        target: None,
        affected: None,
        may: None,
        object: Some(terms::ArgRef::from(id)),
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::exile;

    #[test]
    fn test_usage() {
        let id = terms::ArgId("object");
        assert_eq!(
            exile(id),
            logic::Effect {
                kind: terms::EffectKind::Exile,
                follow_ups: [None, None, None, None],
                duration: terms::Duration::UntilEndOfTurn,
                target: None,
                affected: None,
                may: None,
                object: Some(terms::ArgRef::from(id)),
            }
        );
    }
}
