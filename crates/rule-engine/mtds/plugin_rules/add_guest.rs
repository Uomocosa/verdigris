use bevy::prelude::App;

use crate::plugins;

pub fn add_guest(app: &mut App, guest: plugins::WasmRule) {
    if app.world().get_resource::<plugins::WasmGuests>().is_none() {
        app.insert_resource(plugins::WasmGuests::default());
    }
    if let Some(mut guests) = app.world_mut().get_resource_mut::<plugins::WasmGuests>() {
        guests.insert(guest);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::App;

    use crate::plugins;

    use super::add_guest;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        add_guest(
            &mut app,
            plugins::WasmRule::from_wasm_for_rule("119.3", &[], 10, 0),
        );
        assert_eq!(
            app.world()
                .get_resource::<plugins::WasmGuests>()
                .map(|guests| guests.errors_for("119.3").len()),
            Some(1)
        );
    }
}
