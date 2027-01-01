use magic_vocabulary::logic::Outcome;

use crate::plugins::{LifeGains, LifeLosses, WasmRule};

pub fn life_rule(
    rules: fn() -> verdigris_plugin::RuleList,
) -> impl FnMut(LifeLosses<'_, '_>, LifeGains<'_, '_>) -> Outcome + Send + 'static {
    let list = rules();
    move |mut losses: LifeLosses<'_, '_>, mut gains: LifeGains<'_, '_>| {
        let mut events: Vec<magic_vocabulary::logic::EventById> =
            losses.read().map(|resolve| WasmRule::by_id(&**resolve)).collect();
        events.extend(gains.read().map(|resolve| WasmRule::by_id(&**resolve)));
        let events = verdigris_plugin::Events { events };
        list.iter().map(|rule| rule.answer(&events)).collect()
    }
}
