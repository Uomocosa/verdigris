use crate::events;
use crate::logic;
use crate::terms;

pub fn must_attack(who: terms::ArgRef) -> logic::Lasting {
    who.apply(terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::event::<events::Attack>(),
        change: terms::Change::Must,
    }))
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::terms;

    use super::must_attack;

    #[test]
    fn test_usage() {
        let who = terms::ArgRef::Created;
        let lasting = must_attack(who);
        assert_eq!(
            lasting.kind,
            terms::EffectKind::ApplyModification(terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Attack>(),
                change: terms::Change::Must,
            }))
        );
        assert_eq!(lasting.object, Some(who));
    }
}
