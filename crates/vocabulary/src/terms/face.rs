/// 712.8d While a double-faced permanent has its front face up, it has only the
/// characteristics of its front face.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum Face {
    /// The front printed face: the only face outside the battlefield and stack
    /// (712.8a). Front and back are the printed sides (712.1), not 110.5's face
    /// up / face down status (708).
    #[default]
    Front,
    /// The back printed face.
    Back,
}
