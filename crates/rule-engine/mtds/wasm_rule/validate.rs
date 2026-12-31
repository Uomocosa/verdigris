use magic_vocabulary::logic::{Action, ComponentIdentity as _, Outcome};
use magic_vocabulary::terms;

use crate::plugins;

pub fn validate(wasm: &plugins::WasmRule, outcome: &Outcome) -> Result<(), String> {
    for action in &outcome.actions {
        match action {
            Action::ChangeNumber { number, .. } if *number != terms::Life::ID => {
                return Err(format!(
                    "{} wasm rule: the guest named unknown number {number:?}: refused",
                    wasm.id
                ));
            }
            Action::Becomes { state, .. }
                if *state != terms::Tapped::ID && *state != terms::DefendingPlayer::ID =>
            {
                return Err(format!(
                    "{} wasm rule: the guest named unknown state {state:?}: refused",
                    wasm.id
                ));
            }
            Action::Put { .. }
            | Action::Event { .. }
            | Action::ChangeNumber { .. }
            | Action::Becomes { .. } => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use magic_vocabulary::logic::{Action, ComponentIdentity as _, Outcome};
    use magic_vocabulary::terms;

    use crate::plugins::WasmRule;

    use super::validate;

    #[test]
    fn test_usage() {
        let wasm = WasmRule::from_wasm_for_rule("119.3", &[], 10, 0);
        let known = Outcome {
            actions: vec![Action::ChangeNumber {
                subject: Entity::PLACEHOLDER,
                number: terms::Life::ID,
                delta: 1,
            }],
        };
        assert!(validate(&wasm, &known).is_ok());
        let unknown = Outcome {
            actions: vec![Action::ChangeNumber {
                subject: Entity::PLACEHOLDER,
                number: terms::ComponentId("999/bogus"),
                delta: 1,
            }],
        };
        assert!(validate(&wasm, &unknown).is_err());
    }
}
