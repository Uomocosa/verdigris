use crate::battlefield::BattlefieldCard;
use crate::full::FullCard;
use crate::{CardFace, Pictures, Shape};

pub fn svg(face: &CardFace, shape: Shape, pictures: &Pictures) -> String {
    match shape {
        Shape::Battlefield => BattlefieldCard::svg(face, pictures),
        Shape::Full => FullCard::svg(face, pictures),
    }
}
