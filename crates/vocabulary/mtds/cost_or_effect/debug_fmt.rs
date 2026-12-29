use crate::logic;

pub fn debug_fmt(
    action: &logic::CostOrEffect,
    formatter: &mut std::fmt::Formatter<'_>,
) -> std::fmt::Result {
    let mut debug = formatter.debug_struct("CostOrEffect");
    debug
        .field("effect", &action.effect)
        .field("cost", &action.cost)
        .field("entering_reveal", &action.entering_reveal);
    debug.finish()
}

// no test_usage necessary
