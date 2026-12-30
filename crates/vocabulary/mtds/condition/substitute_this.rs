use crate::THIS;
use crate::logic;
use crate::terms;

pub fn substitute_this(condition: &logic::Condition, subject: terms::ArgId) -> logic::Condition {
    let reference = |role: &terms::ArgRef| {
        if *role == terms::ArgRef::from(THIS) {
            terms::ArgRef::Arg(subject)
        } else if *role == terms::arg_ref::DEFENDING_PLAYER {
            terms::ArgRef::DefendingPlayerOf(subject)
        } else {
            *role
        }
    };
    let recurse = |inner: &logic::Condition| Box::new(inner.substitute_this(subject));
    match condition {
        logic::Condition::Of(role, inner) => logic::Condition::Of(reference(role), recurse(inner)),
        logic::Condition::PointsTo(component, role) => {
            logic::Condition::PointsTo(*component, reference(role))
        }
        logic::Condition::LinkedTo(designation, role) => {
            logic::Condition::LinkedTo(*designation, reference(role))
        }
        logic::Condition::Is(role) => logic::Condition::Is(reference(role)),
        logic::Condition::ArgLitUpOn(id, role) => {
            logic::Condition::ArgLitUpOn(*id, reference(role))
        }
        logic::Condition::Characteristic(characteristic, comparison) => {
            logic::Condition::Characteristic(*characteristic, comparison.substitute_this(subject))
        }
        logic::Condition::Not(inner) => logic::Condition::Not(recurse(inner)),
        logic::Condition::All(children) => logic::Condition::All(
            children.iter().map(|child| child.substitute_this(subject)).collect(),
        ),
        logic::Condition::Any(children) => logic::Condition::Any(
            children.iter().map(|child| child.substitute_this(subject)).collect(),
        ),
        logic::Condition::CountOf(inner, comparison) => {
            logic::Condition::CountOf(recurse(inner), comparison.clone())
        }
        logic::Condition::EachAssigned(filter, definition) => logic::Condition::EachAssigned(
            Box::new(logic::Filter::from_condition(*recurse(filter))),
            definition.clone(),
        ),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use crate::ATTACK;
    use crate::THIS;
    use crate::card_text;
    use crate::constants::COLOR;
    use crate::events;
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        let attacker = events::DeclareBlocker::ATTACKER;
        assert_eq!(
            (*card_text::sharing_a(COLOR).with(THIS)).substitute_this(attacker),
            *card_text::sharing_a(COLOR).with(attacker)
        );
        let lands = logic::Filter::card_type(terms::CardType::Land);
        assert_eq!(
            terms::arg_ref::DEFENDING_PLAYER.control(lands.clone()).substitute_this(attacker),
            terms::ArgRef::DefendingPlayerOf(attacker).control(lands)
        );
        let blockers = logic::Filter::from_condition(card_text::points_to::<logic::Blocking>(THIS));
        let assigned = logic::Condition::EachAssigned(Box::new(blockers), ATTACK.named().unwrap());
        let substituted_blockers =
            logic::Filter::from_condition(card_text::points_to::<logic::Blocking>(attacker));
        assert_eq!(
            assigned.substitute_this(attacker),
            logic::Condition::EachAssigned(Box::new(substituted_blockers), ATTACK.named().unwrap())
        );
    }
}
