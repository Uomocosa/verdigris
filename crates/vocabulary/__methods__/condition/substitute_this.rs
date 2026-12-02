use crate::THIS;
use crate::logic;
use crate::terms;

pub fn substitute_this(condition: &logic::Condition, subject: terms::ArgId) -> logic::Condition {
    let this = terms::ArgRef::from(THIS);
    let recurse = |inner: &logic::Condition| Box::new(inner.substitute_this(subject));
    match condition {
        logic::Condition::Of(role, inner) if *role == this => {
            logic::Condition::Of(subject.into(), recurse(inner))
        }
        logic::Condition::Of(role, inner) => logic::Condition::Of(*role, recurse(inner)),
        logic::Condition::Not(inner) => logic::Condition::Not(recurse(inner)),
        logic::Condition::All(children) => logic::Condition::All(
            children.iter().map(|child| child.substitute_this(subject)).collect(),
        ),
        logic::Condition::Any(children) => logic::Condition::Any(
            children.iter().map(|child| child.substitute_this(subject)).collect(),
        ),
        logic::Condition::CountOf(inner, comparison) => {
            logic::Condition::CountOf(recurse(inner), *comparison)
        }
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text;
    use crate::events;

    #[test]
    fn test_usage() {
        let attacker = events::DeclareBlocker::ATTACKER;
        assert_eq!(
            (*card_text::sharing_a_color_with(THIS)).substitute_this(attacker),
            *card_text::sharing_a_color_with(attacker)
        );
    }
}
