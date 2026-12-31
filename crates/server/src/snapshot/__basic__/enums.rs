#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CardVisibility {
    Front,
    Back,
    Hidden,
}
