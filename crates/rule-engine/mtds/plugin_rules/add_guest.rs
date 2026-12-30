use bevy::prelude::App;

use crate::sdk;

pub fn add_guest(app: &mut App, guest: sdk::WasmRule) {
    if app.world().get_resource::<sdk::WasmGuests>().is_none() {
        app.insert_resource(sdk::WasmGuests::default());
    }
    if let Some(mut guests) = app.world_mut().get_resource_mut::<sdk::WasmGuests>() {
        guests.insert(guest);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::App;

    use crate::sdk;

    use super::add_guest;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        add_guest(
            &mut app,
            sdk::WasmRule::from_wasm_for_rule("119.3", &[], 10, 0),
        );
        assert_eq!(
            app.world()
                .get_resource::<sdk::WasmGuests>()
                .map(|guests| guests.errors_for("119.3").len()),
            Some(1)
        );
    }
}
