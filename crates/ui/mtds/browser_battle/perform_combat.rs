#[cfg(test)]
use crate::testing;
#[cfg(test)]
use verdigris_rule_engine::actions;

#[cfg(test)]
pub fn perform_combat(
    browser_battle: &mut testing::browser_battle::BrowserBattle,
    seat: usize,
    step: &verdigris_rule_engine::testing::RecordedAction,
) -> Result<bool, verdigris_rule_engine::testing::PlayError> {
    match &step.action {
        actions::Action::DeclareAttackers(attackers) => {
            for attacker in attackers {
                browser_battle.click_card(seat, *attacker, &["battlefield"])?;
            }
            browser_battle.click_named_button(seat, "Attack")?;
            Ok(true)
        }
        actions::Action::DeclareBlockers(blocks) => {
            for block in blocks {
                browser_battle.click_card(seat, block.blocker, &["battlefield"])?;
                browser_battle.click_card(seat, block.attacker, &["battlefield"])?;
            }
            browser_battle.click_named_button(seat, "Block")?;
            Ok(true)
        }
        actions::Action::AssignCombatDamage(assignments) => {
            browser_battle.assign_damage(seat, assignments)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

// no test_usage necessary
