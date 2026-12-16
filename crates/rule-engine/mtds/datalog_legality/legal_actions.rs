use crate::actions;
use crate::legality;
use crate::players;
use crate::rules;

pub fn legal_actions(
    answers: &rules::Rules,
    viewer: players::PlayerId,
) -> Result<actions::LegalActions, legality::TranslationError> {
    let state = match answers.state.single().ok() {
        None => {
            bevy::log::debug!(
                target: "verdigris::datalog::legal_actions",
                "early return: state missing"
            );
            return Ok(actions::LegalActions::default());
        }
        Some(state) if state.priority.holder.is_none() => {
            bevy::log::debug!(
                target: "verdigris::datalog::legal_actions",
                "early return: no priority holder"
            );
            return Ok(actions::LegalActions::default());
        }
        Some(state) => state,
    };
    let over = answers.entities.iter().any(|entity| {
        entity.get::<players::Won>().is_some() || entity.get::<players::GameIsADraw>().is_some()
    });
    if over {
        bevy::log::debug!(
            target: "verdigris::datalog::legal_actions",
            "early return: game over"
        );
        return Ok(actions::LegalActions::default());
    }
    let facts = legality::DatalogLegality::project_facts(answers, viewer);
    let derived = legality::DatalogLegality::build_all_program(answers)?.evaluate(&facts)?;
    let active = state.turn.active == viewer
        && answers.players_in_game(rules::Players::All, Some(viewer)).contains(&viewer);
    let mut legal = actions::LegalActions {
        player: Some(viewer),
        actions: vec![
            (actions::Action::PassPriority, rules::Legality::Legal),
            (actions::Action::Concede, rules::Legality::Legal),
        ],
        attackers: Vec::new(),
        blocks: Vec::new(),
    };
    legality::DatalogLegality::push_three_term_actions(
        answers,
        viewer,
        &derived,
        active,
        state.turn.step,
        &mut legal,
    );
    legality::DatalogLegality::push_activate_actions(answers, viewer, &mut legal, &facts)?;
    Ok(legal)
}

// no test_usage necessary
