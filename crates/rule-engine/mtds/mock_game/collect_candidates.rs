use bevy::prelude::Entity;

use crate::actions;
use crate::rules;

pub fn collect_candidates(
    legal: &actions::LegalActions,
) -> Vec<(actions::Action, Vec<Entity>, bool)> {
    let mut candidates: Vec<(actions::Action, Vec<Entity>, bool)> = Vec::new();
    for (action, legality) in &legal.actions {
        match action {
            actions::Action::Play(card)
            | actions::Action::Cast { spell: card, .. }
            | actions::Action::Plot(card)
            | actions::Action::Foretell(card)
            | actions::Action::Suspend(card)
            | actions::Action::Companion(card)
            | actions::Action::TurnConspiracyFaceUp(card)
            | actions::Action::TurnFaceUp(card) => candidates.push((
                action.clone(),
                vec![*card],
                *legality == rules::Legality::Legal,
            )),
            actions::Action::ActivateAbility { .. }
            | actions::Action::ActivateManaAbility { .. }
            | actions::Action::PassPriority
            | actions::Action::Concede
            | actions::Action::Choose(_)
            | actions::Action::ChooseModes(_)
            | actions::Action::ChooseNumber(_)
            | actions::Action::ChooseReplacement(_)
            | actions::Action::AssignCombatDamage(_)
            | actions::Action::DeclareAttackers(_)
            | actions::Action::DeclareAttackersInBands { .. }
            | actions::Action::DeclareBlockers(_) => {}
        }
    }
    for (creature, legality) in &legal.attackers {
        candidates.push((
            actions::Action::DeclareAttackers(vec![*creature]),
            vec![*creature],
            *legality == rules::Legality::Legal,
        ));
    }
    for (assignment, legality) in &legal.blocks {
        candidates.push((
            actions::Action::DeclareBlockers(vec![*assignment]),
            vec![assignment.blocker, assignment.attacker],
            *legality == rules::Legality::Legal,
        ));
    }
    candidates
}

#[cfg(test)]
mod tests {
    use crate::actions;

    use super::collect_candidates;

    #[test]
    fn test_usage() {
        let legal = actions::LegalActions::default();
        assert_eq!(collect_candidates(&legal), Vec::new());
    }
}
