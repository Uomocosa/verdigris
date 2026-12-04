use frogmyr::Facts;
use frogmyr::Value;

use crate::legality;
use crate::rules;

pub fn candidate_legality(
    derived: &Facts,
    symbol: &'static str,
    card: Value,
    holder: Value,
    restriction_ids: Vec<rules::RestrictionId>,
    performs: bool,
) -> rules::Legality {
    let mut reasons: Vec<rules::Why> = Vec::new();
    for id in restriction_ids {
        if derived.contains(
            &legality::DatalogLegality::VIOLATES,
            &[Value::Sym(symbol), card, holder, Value::Sym(id.card)],
        ) {
            reasons.push(rules::Why::Restriction(id));
        }
    }
    if !performs {
        reasons.push(rules::Why::NotPerformable);
    }
    if reasons.is_empty() {
        rules::Legality::Legal
    } else {
        rules::Legality::Illegal(reasons)
    }
}

// no test_usage necessary
