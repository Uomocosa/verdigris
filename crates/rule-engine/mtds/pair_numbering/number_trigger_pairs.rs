use crate::abilities;
use magic_vocabulary::terms;

pub fn number_trigger_pairs(
    pairs: &mut abilities::PairNumbering,
    abilities: &mut [abilities::TriggeredAbility],
) {
    let mut opened_pairs: Vec<terms::LinkPair> = Vec::new();
    let mut referring: Vec<bool> = Vec::new();
    for ability in abilities.iter_mut() {
        let mut effects: Vec<&magic_vocabulary::logic::Effect> = Vec::new();
        let mut pending = vec![&ability.effect];
        while let Some(node) = pending.pop() {
            effects.push(node);
            match &node.kind {
                terms::EffectKind::ExileFromTop {
                    then: Some(then), ..
                }
                | terms::EffectKind::RevealTop {
                    then: Some(then), ..
                }
                | terms::EffectKind::LookAtTop {
                    then: Some(then), ..
                }
                | terms::EffectKind::Search {
                    then: Some(then), ..
                } => pending.push(then),
                terms::EffectKind::MayOrElse { then, otherwise } => {
                    pending.push(then);
                    pending.push(otherwise);
                }
                _ => {}
            }
            if let Some(then) = &node.then {
                pending.push(then);
            }
        }
        let refers = ability.event.joins_this_way()
            || effects.iter().any(|node| {
                node.object == Some(terms::ArgRef::ExiledByPair)
                    || node.affected == Some(terms::Subject::One(terms::ArgRef::ExiledByPair))
            });
        let exiles = effects.iter().any(|node| {
            matches!(
                node.kind,
                terms::EffectKind::Exile | terms::EffectKind::ExileObjects(_)
            ) || matches!(
                &node.kind,
                terms::EffectKind::Each(_, inner)
                    if matches!(
                        **inner,
                        terms::EffectKind::Exile | terms::EffectKind::ExileObjects(_)
                    )
            )
        });
        referring.push(refers);
        bevy::log::trace!(
            target: "verdigris::607.1",
            refers,
            exiles,
            open = ?pairs.open,
            "607.1: numbering a triggered ability's linked pair"
        );
        if refers && let Some(pair) = pairs.open {
            ability.pair = Some(pair);
        } else if exiles {
            let pair = pairs.open_pair();
            opened_pairs.push(pair);
            ability.pair = Some(pair);
        }
    }
    if let Some(first) = opened_pairs.first().copied() {
        for (ability, refers) in abilities.iter_mut().zip(&referring) {
            if *refers && ability.pair.is_none() {
                bevy::log::trace!(
                    target: "verdigris::607.1",
                    pair = ?first,
                    "607.1: a referring ability joins the first opened pair"
                );
                ability.pair = Some(first);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::abilities::PairNumbering;

    use super::number_trigger_pairs;

    #[test]
    fn test_usage() {
        let mut pairs = PairNumbering::default();
        number_trigger_pairs(&mut pairs, &mut Vec::new());
        assert_eq!(pairs.opened, 0, "no abilities, so no pair is opened");
    }
}
