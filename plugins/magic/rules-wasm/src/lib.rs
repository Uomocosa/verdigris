use magic_engine::Game;
use magic_vocabulary::events::{GainLife, LoseLife, Mill, Untap};
use magic_vocabulary::logic::event::Event as _;
use magic_vocabulary::terms::EventId;
use verdigris_plugin::{Call, Guest};

#[no_mangle]
pub extern "C" fn verdigris_alloc(len: u32) -> u32 {
    let layout = std::alloc::Layout::from_size_align((len as usize).max(1), 8)
        .unwrap_or(std::alloc::Layout::new::<u8>());
    let ptr = unsafe { std::alloc::alloc(layout) };
    ptr as u32
}

#[no_mangle]
pub extern "C" fn verdigris_run(ptr: u32, len: u32) -> u64 {
    let input = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    let (_switch, call): (u32, Call<Game>) =
        postcard::from_bytes(input).unwrap_or((0, Call::default()));
    let call_bytes = postcard::to_allocvec(&call).unwrap_or_default();
    let reply_bytes = if call.events.iter().any(|event| event.id == EventId("704.5j/legend-rule")) {
        Guest::game::<Game, _>(
            &call_bytes,
            magic_rules::comprehensive_rules::r704_5j_legend_rule::r704_5j_legend_rule,
        )
    } else if call.events.iter().any(|event| event.id == EventId("704.5k/world-rule")) {
        Guest::game::<Game, _>(&call_bytes, |game: &Game| {
            Ok(magic_rules::comprehensive_rules::r704_5k_world_rule::r704_5k_world_rule(game))
        })
    } else if call.events.iter().any(|event| event.id == EventId("507.1")) {
        Guest::game::<Game, _>(
            &call_bytes,
            magic_rules::comprehensive_rules::r507_1_choose_defending_player::
                r507_1_choose_defending_player,
        )
    } else if call.events.iter().any(|event| event.id == Untap::ID) {
        Guest::per_event::<Untap, Game, _>(
            &call_bytes,
            magic_rules::comprehensive_rules::r701_26b_untap::r701_26b_untap,
        )
    } else if call
        .events
        .iter()
        .any(|event| event.id == LoseLife::ID || event.id == GainLife::ID)
    {
        Guest::game_and_events::<Game, _>(&call_bytes, |_game: &Game, events: &verdigris_plugin::Events| {
            Ok(magic_rules::comprehensive_rules::r119_3_life_loss::r119_3_life_loss(events))
        })
    } else if call.events.iter().any(|event| event.id == Mill::ID) {
        Guest::per_event::<Mill, Game, _>(
            &call_bytes,
            magic_rules::comprehensive_rules::r701_17a_mill::r701_17a_mill,
        )
    } else {
        Guest::per_event::<Mill, Game, _>(
            &call_bytes,
            |mill| {
                let _ = mill;
                magic_vocabulary::logic::Outcome::nothing()
            },
        )
    };
    let out_len = reply_bytes.len() as u64;
    let boxed = reply_bytes.into_boxed_slice();
    let out_ptr = Box::leak(boxed).as_ptr() as u64;
    out_ptr | (out_len << 32)
}
