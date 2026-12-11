use crate::logic;
use crate::terms;

/// A change to an object's characteristics applied in a layer.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Layered {
    ModifyPT {
        power: i32,
        toughness: i32,
    },
    GainKeyword(logic::Keyword),
    LoseKeyword(logic::Keyword),
    BecomeColor(Vec<terms::Color>),
    /// 613.1b Layer 2: Control-changing effects are applied. `player` is the controller the
    /// effect gives the object, resolved when the effect is created (608.2h).
    ///
    /// # Notes
    ///
    /// The layer pass does not write `cards::Controller` from this yet; that lands with the
    /// layer-2 controller characteristic.
    GainControl(terms::PlayerId),
    /// 613.1d, 205.3m: the object is every creature type (702.73a).
    BecomeEveryCreatureType,
}
