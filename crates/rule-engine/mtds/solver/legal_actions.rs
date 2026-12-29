use crate::actions;
use crate::datalog;
use crate::players;
use crate::rules;

pub fn legal_actions(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
) -> Result<actions::LegalActions, datalog::TranslationError> {
    let state = match answers.rules.state.single().ok() {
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
    let over = answers.rules.entities.iter().any(|entity| {
        entity.get::<players::Won>().is_some() || entity.get::<players::GameIsADraw>().is_some()
    });
    if over {
        bevy::log::debug!(
            target: "verdigris::datalog::legal_actions",
            "early return: game over"
        );
        return Ok(actions::LegalActions::default());
    }
    let modifications = rules::ModificationsCache::new(&answers.rules);
    let facts = datalog::Solver::project_facts_with(answers, viewer, &modifications);
    let derived = datalog::Solver::build_all_program(answers, &modifications)?.evaluate(&facts)?;
    let active = state.turn.active == viewer
        && answers.rules.players_in_game(rules::Players::All, Some(viewer)).contains(&viewer);
    let mut legal = actions::LegalActions {
        player: Some(viewer),
        actions: vec![
            (actions::Action::PassPriority, rules::Legality::Legal),
            (actions::Action::Concede, rules::Legality::Legal),
        ],
        attackers: Vec::new(),
        blocks: Vec::new(),
    };
    datalog::Solver::push_three_term_actions(
        answers,
        viewer,
        &derived,
        &facts,
        active,
        state.turn.step,
        &mut legal,
        &modifications,
    );
    datalog::Solver::push_activate_actions(answers, viewer, &mut legal, &facts)?;
    datalog::Solver::push_turn_face_up_actions(answers, viewer, &mut legal);
    datalog::Solver::push_plot_actions(answers, viewer, &mut legal);
    datalog::Solver::push_companion_actions(answers, viewer, &mut legal);
    datalog::Solver::push_turn_conspiracy_face_up_actions(answers, viewer, &mut legal);
    datalog::Solver::push_foretell_actions(answers, viewer, &mut legal);
    datalog::Solver::push_suspend_actions(answers, viewer, &mut legal);
    Ok(legal)
}

// no test_usage necessary
