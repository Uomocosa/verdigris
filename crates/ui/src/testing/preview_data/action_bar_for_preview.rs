use std::rc::Rc;

use gpui::{App, ClickEvent, Window};

use crate::testing;
use crate::views::{self, ActionBar};

#[must_use]
pub fn action_bar_for_preview(state: testing::ActionBarPreviewState) -> ActionBar {
    let is_enabled = state == testing::ActionBarPreviewState::Enabled;
    let handler = || -> Option<views::ClickHandler> {
        if is_enabled {
            Some(Rc::new(|_: &ClickEvent, _: &mut Window, _: &mut App| {}))
        } else {
            None
        }
    };
    ActionBar {
        can_attack: is_enabled,
        has_priority: is_enabled,
        on_pass: handler(),
        on_next: handler(),
        on_attack: handler(),
        on_new_game: handler(),
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::ActionBarPreviewState;
    use crate::testing::action_bar_for_preview;

    #[test]
    fn test_usage() {
        let enabled = action_bar_for_preview(ActionBarPreviewState::Enabled);
        assert!(enabled.can_attack);
        assert!(enabled.on_attack.is_some());
        let disabled = action_bar_for_preview(ActionBarPreviewState::Disabled);
        assert!(!disabled.can_attack);
        assert!(disabled.on_pass.is_none());
    }
}
