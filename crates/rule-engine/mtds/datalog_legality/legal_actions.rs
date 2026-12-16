use crate::actions;
use crate::legality;
use crate::players;
use crate::rules;

pub fn legal_actions(
    answers: &rules::Rules,
    viewer: players::PlayerId,
) -> Result<actions::LegalActions, legality::TranslationError> {
    let Some(state) = answers.state.single().ok().filter(|state| state.priority.holder.is_some())
    else {
        return Ok(actions::LegalActions::default());
    };
    let over = answers.entities.iter().any(|entity| {
        entity.get::<players::Won>().is_some() || entity.get::<players::GameIsADraw>().is_some()
    });
    if over {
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
