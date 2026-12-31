#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StackTarget {
    Card(bevy::prelude::Entity),
    Player(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CardVisibility {
    Front,
    Back,
    Hidden,
}
