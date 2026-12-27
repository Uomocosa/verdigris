use crate::rules;

pub fn died_subject_of(inner: &rules::EventPattern) -> Option<rules::Condition> {
    match inner {
        rules::EventPattern::Died { subject } => Some((***subject).clone()),
        rules::EventPattern::Provided(provided) => {
            let named = vocabulary::logic::Definition::<vocabulary::logic::NoRoles>::from(
                provided.definition.clone(),
            )
            .named();
            if !named
                .is_some_and(|named| Some(named.id) == vocabulary::DIE.named().map(|die| die.id))
            {
                return None;
            }
            let battlefield = rules::Condition::Has(vocabulary::logic::ComponentRef::of::<
                vocabulary::terms::OnBattlefield,
            >());
            Some(match (*provided.subject).clone() {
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
            })
        }
        _ => None,
    }
}

// no test_usage necessary
