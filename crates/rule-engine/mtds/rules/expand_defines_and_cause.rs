use frogmyr::Value;

use crate::history;
use crate::rules;

pub fn expand_defines_and_cause(
    answers: &rules::Rules,
    condition: &rules::Condition,
    history: &history::GameHistory,
    seq: u32,
) -> rules::Condition {
    match condition {
        rules::Condition::All(children) => rules::Condition::All(
            children
                .iter()
                .map(|child| answers.expand_defines_and_cause(child, history, seq))
                .collect(),
        ),
        rules::Condition::Any(children) => rules::Condition::Any(
            children
                .iter()
                .map(|child| answers.expand_defines_and_cause(child, history, seq))
                .collect(),
        ),
        rules::Condition::Not(inner) => rules::Condition::Not(Box::new(
            answers.expand_defines_and_cause(inner, history, seq),
        )),
        rules::Condition::Of(reference, inner) => rules::Condition::Of(
            *reference,
            Box::new(answers.expand_defines_and_cause(inner, history, seq)),
        ),
        rules::Condition::Defines(named) => answers.expand_defines_and_cause(
            &rules::Condition::from((named.default)()),
            history,
            seq,
        ),
        rules::Condition::CausedBy(cause) => {
            let caused = history
                .happened_rows
                .iter()
                .any(|row| row.seq == seq && row.arg == "cause" && row.value == Value::Sym(cause));
            if caused {
                rules::Condition::True
            } else {
                rules::Condition::Not(Box::new(rules::Condition::True))
            }
        }
        _ => condition.clone(),
    }
}

// no test_usage necessary
