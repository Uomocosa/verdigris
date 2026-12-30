use bevy::ecs::change_detection::Tick;

pub struct Seen {
    pub run: Tick,
    pub from: usize,
    pub to: usize,
}
