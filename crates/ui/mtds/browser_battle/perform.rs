#[cfg(test)]
use crate::testing;
#[cfg(test)]
use verdigris_rule_engine::actions;

#[cfg(test)]
pub fn perform(
    browser_battle: &mut testing::browser_battle::BrowserBattle,
    seat: usize,
    step: &verdigris_rule_engine::testing::RecordedAction,
) -> Result<bool, verdigris_rule_engine::testing::PlayError> {
    match &step.action {
        actions::Action::PassPriority => {
            browser_battle.click_named_button(seat, "Pass")?;
            Ok(true)
        }
        actions::Action::Play(card) => {
            browser_battle.click_card(seat, *card, &["hand"])?;
            Ok(true)
        }
        actions::Action::Cast { spell, .. } => {
            browser_battle.click_card(seat, *spell, &["hand", "command"])?;
            Ok(true)
        }
        actions::Action::ActivateManaAbility { source, .. } => {
            browser_battle.click_card(seat, *source, &["battlefield"])?;
            Ok(true)
        }
        actions::Action::ActivateAbility { source, .. } => {
            browser_battle.click_card(seat, *source, &["battlefield", "hand"])?;
            Ok(true)
        }
        actions::Action::Choose(targets) => {
            for target in targets {
                if let Some(target_seat) = browser_battle.seat_of(*target) {
                    let label =
                        testing::browser_battle::BrowserBattle::portrait_name(seat, target_seat);
                    browser_battle.click_query(
                        &testing::browser_battle::ElementQuery::new(seat)
                            .place("portrait")
                            .named(label),
                    )?;
                } else {
                    browser_battle.click_card(
                        seat,
                        *target,
                        &["stack", "battlefield", "hand", "list"],
                    )?;
                }
            }
            Ok(true)
        }
        actions::Action::ChooseModes(modes) => {
            for mode in modes {
                browser_battle.click_query(
                    &testing::browser_battle::ElementQuery::new(seat)
                        .place("list")
                        .occurrence(*mode),
                )?;
            }
            Ok(true)
        }
        actions::Action::DeclareAttackers(_)
        | actions::Action::DeclareBlockers(_)
        | actions::Action::AssignCombatDamage(_) => browser_battle.perform_combat(seat, step),
        actions::Action::Concede => {
            browser_battle.click_named_button(seat, "Concede")?;
            let _ = browser_battle.click_named_button(seat, "Really concede?");
            Ok(true)
        }
        actions::Action::ChooseNumber(_)
        | actions::Action::ChooseReplacement(_)
        | actions::Action::Foretell(_)
        | actions::Action::Plot(_)
        | actions::Action::Suspend(_)
        | actions::Action::Companion(_)
        | actions::Action::TurnFaceUp(_)
        | actions::Action::TurnConspiracyFaceUp(_)
        | actions::Action::DeclareAttackersInBands { .. } => {
            Err(testing::browser_battle::BrowserBattle::failed(format!(
                "the page cannot show this choice yet: {:?}",
                step.action
            )))
        }
    }
}

// no test_usage necessary
