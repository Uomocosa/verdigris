use crate::rules;

pub fn delegated_pattern(
    provided: &magic_vocabulary::terms::ProvidedEvent,
) -> Option<rules::EventPattern> {
    let named = magic_vocabulary::logic::Definition::<magic_vocabulary::logic::NoRoles>::from(
        provided.definition.clone(),
    )
    .id();
    if named.is_some_and(|id| Some(id) == magic_vocabulary::DIE.id()) {
        let stripped = (*provided.subject).clone().without_battlefield();
        return Some(rules::EventPattern::Died {
            subject: Box::new(magic_vocabulary::logic::Filter::from(stripped)),
        });
    }
    if named.is_some_and(|id| Some(id) == magic_vocabulary::CAST.id()) {
        let conjuncts: Vec<&rules::Condition> = match &*provided.subject {
            rules::Condition::All(children) => children.iter().collect(),
            single => vec![single],
        };
        if conjuncts.len() != 2 {
            return None;
        }
        let mut caster = None;
        let mut seen_spell = false;
        for conjunct in conjuncts {
            match conjunct {
                rules::Condition::Spell => seen_spell = true,
                rules::Condition::IsOneOfThesePlayers(set)
                | rules::Condition::ControlledBy(set)
                    if caster.is_none() =>
                {
                    caster = Some(*set);
                }
                _ => return None,
            }
        }
        if seen_spell {
            return caster.map(|caster| rules::EventPattern::Cast { caster });
        }
    }
    None
}

// no test_usage necessary
