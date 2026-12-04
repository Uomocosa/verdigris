use atomic_delegate_macros::atomic_delegates;
use gpui::AnyElement;

pub struct TypeBar {
    pub width: f32,
    pub text: String,
    pub tint: u32,
}

#[atomic_delegates]
impl TypeBar {
    #[must_use]
    pub fn element(self) -> AnyElement {}
}

#[cfg(test)]
mod tests {
    use crate::cards;

    use super::TypeBar;

    #[test]
    fn test_usage() {
        let bar = TypeBar {
            width: cards::CARD_REFERENCE_WIDTH,
            text: "Creature — Bear".to_owned(),
            tint: cards::GREEN_TINT,
        };
        assert_eq!(bar.text, "Creature — Bear");
        assert_eq!(bar.tint, cards::GREEN_TINT);
    }
}
