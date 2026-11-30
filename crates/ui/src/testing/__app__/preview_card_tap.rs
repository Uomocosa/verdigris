use std::cell::Cell;

use gpui::{App, Window};

thread_local! {
    static CARD_IS_TAPPED: Cell<bool> = const { Cell::new(false) };
}

pub struct PreviewCardTap;

#[rustfmt::skip]
impl PreviewCardTap {
    pub fn set(is_tapped: bool) { CARD_IS_TAPPED.with(|stored| stored.set(is_tapped)); }
    #[must_use]
    pub fn is_tapped() -> bool { CARD_IS_TAPPED.with(Cell::get) }
}

impl PreviewCardTap {
    pub fn apply(window: &mut Window, _cx: &mut App) {
        Self::set(true);
        window.refresh();
    }
}

#[cfg(test)]
mod tests {
    use super::PreviewCardTap;

    #[test]
    fn test_usage() {
        PreviewCardTap::set(false);
        assert!(!PreviewCardTap::is_tapped());
        PreviewCardTap::set(true);
        assert!(PreviewCardTap::is_tapped());
    }
}
