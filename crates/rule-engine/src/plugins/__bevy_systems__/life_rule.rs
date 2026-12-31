use magic_vocabulary::logic::Outcome;

use crate::plugins::{LifeGains, LifeLosses, WasmRule};

pub fn life_rule<F>(
    mut rule: F,
) -> impl FnMut(LifeLosses<'_, '_>, LifeGains<'_, '_>) -> Outcome + Send + 'static
where
    F: FnMut(&verdigris_plugin::Events) -> Outcome + Send + 'static,
{
    move |mut losses: LifeLosses<'_, '_>, mut gains: LifeGains<'_, '_>| {
        let mut events: Vec<magic_vocabulary::logic::EventById> =
            losses.read().map(|resolve| WasmRule::by_id(&**resolve)).collect();
        events.extend(gains.read().map(|resolve| WasmRule::by_id(&**resolve)));
        rule(&verdigris_plugin::Events { events })
    }
}
