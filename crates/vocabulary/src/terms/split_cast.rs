use bevy::prelude::Component;
use derive_more::Deref;

use crate::terms;

/// 709.3a/702.102a
///
/// This spell was cast as one half of a split card, or as both halves (fused). The
/// form is carried on the spell so its characteristics are only the chosen half’s
/// (709.3b), or the two halves combined for a fused spell (709.4d). It is set when
/// the card is put on the stack and removed on every move that is not stack to
/// battlefield, so outside the stack the card is read combined again (709.4).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct SplitCast(pub terms::CastForm);

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::SplitCast;

    #[test]
    fn test_usage() {
        let cast = SplitCast(terms::CastForm::SplitHalf(terms::Face::Back));
        assert_eq!(*cast, terms::CastForm::SplitHalf(terms::Face::Back));
        assert_eq!(
            cast,
            SplitCast(terms::CastForm::SplitHalf(terms::Face::Back))
        );
    }
}
