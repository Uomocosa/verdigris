use crate::logic;

pub fn distribute_of(condition: &logic::Condition) -> logic::Condition {
    let logic::Condition::Of(role, inner) = condition else {
        return match condition {
            logic::Condition::Not(inner) => !inner.distribute_of(),
            logic::Condition::All(children) => logic::Condition::All(
                children.iter().map(logic::Condition::distribute_of).collect(),
            ),
            logic::Condition::Any(children) => logic::Condition::Any(
                children.iter().map(logic::Condition::distribute_of).collect(),
            ),
            other => other.clone(),
        };
    };
    let of = |child: &logic::Condition| logic::Condition::Of(*role, Box::new(child.clone()));
    match inner.as_ref() {
        logic::Condition::All(children) => {
            logic::Condition::All(children.iter().map(of).collect()).distribute_of()
        }
        logic::Condition::Any(children) => {
            logic::Condition::Any(children.iter().map(of).collect()).distribute_of()
        }
        logic::Condition::Not(nested) => !of(nested).distribute_of(),
        _ => condition.clone(),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::events;
    use crate::keywords;

    #[test]
    fn test_usage() {
        let blocker = events::DeclareBlocker::BLOCKER;
        let flying = card_text::with(keywords::flying());
        let reach = card_text::with(keywords::reach());
        let filtered = (!(flying.clone() | reach.clone())).of(blocker);
        assert_eq!(
            filtered.distribute_of(),
            !((*flying).clone().of(blocker) | (*reach).clone().of(blocker))
        );
    }
}
