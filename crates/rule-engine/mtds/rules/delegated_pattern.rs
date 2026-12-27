use crate::rules;

pub fn delegated_pattern(
    _answers: &rules::Rules,
    provided: &vocabulary::terms::ProvidedEvent,
) -> Option<rules::EventPattern> {
    let named = vocabulary::logic::Definition::<vocabulary::logic::NoRoles>::from(
        provided.definition.clone(),
    )
    .named();
    if named.is_some_and(|named| Some(named.id) == vocabulary::DIE.named().map(|die| die.id)) {
        let battlefield = rules::Condition::Has(vocabulary::logic::ComponentRef::of::<
            vocabulary::terms::OnBattlefield,
        >());
        let stripped = match (*provided.subject).clone() {
            rules::Condition::All(children) => {
                let kept: Vec<rules::Condition> =
                    children.into_iter().filter(|child| *child != battlefield).collect();
                if kept.is_empty() {
                    rules::Condition::True
                } else {
                    rules::Condition::All(kept)
                }
            }
            other => other,
        };
        return Some(rules::EventPattern::Died {
            subject: Box::new(vocabulary::logic::Filter::from(stripped)),
        });
    }
    if named.is_some_and(|named| Some(named.id) == vocabulary::CAST.named().map(|cast| cast.id)) {
        let caster = match &*provided.subject {
            rules::Condition::IsOneOfThesePlayers(set) | rules::Condition::ControlledBy(set) => {
                Some(*set)
            }
            rules::Condition::All(children) => children.iter().find_map(|child| match child {
                rules::Condition::IsOneOfThesePlayers(set)
                | rules::Condition::ControlledBy(set) => Some(*set),
                _ => None,
            }),
            _ => None,
        };
        return caster.map(|caster| rules::EventPattern::Cast { caster });
    }
    None
}

// no test_usage necessary
