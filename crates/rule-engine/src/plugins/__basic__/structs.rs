use bevy::ecs::change_detection::Tick;

use crate::plugins;

pub struct HostData<'w, 's, 'guest> {
    pub(crate) limits: wasmi::StoreLimits,
    pub(crate) rule: String,
    pub(crate) reads: Option<plugins::WasmReads<'w, 's, 'guest>>,
}

pub struct Seen {
    pub run: Tick,
    pub from: usize,
    pub to: usize,
}
