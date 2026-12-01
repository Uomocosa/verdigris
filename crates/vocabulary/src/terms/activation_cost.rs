/// 118.1.
///
/// A cost is an action or payment necessary to take another action or to stop another action from
/// taking place. To pay a cost, a player carries out the instructions specified by the spell,
/// ability, or effect that contains that cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActivationCost {
    Tap,
}
