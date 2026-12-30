/// How often an activated ability may be activated.
///
/// 602.5b If an activated ability has a restriction on its use (for example, “Activate only once
/// each turn”), the restriction continues to apply to that object even if its controller changes.
///
/// # See also
///
/// 702.142a A boast ability is a special kind of activated ability. “Boast — [Cost]: [Effect]”
/// means “[Cost]: [Effect]. Activate only if this creature attacked this turn and only once each
/// turn.”
///
/// 702.177a An exhaust ability is a special kind of activated ability. “Exhaust — [Cost]:
/// [Effect]” means “[Cost]: [Effect]. Activate only once.”
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum ActivationLimit {
    /// No printed restriction on the number of activations.
    #[default]
    Unlimited,
    OnceEachTurn,
    Once,
}
