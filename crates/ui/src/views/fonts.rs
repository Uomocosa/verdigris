use atomic_delegate_macros::atomic_delegates;
use gpui::App;

pub struct Fonts;

#[atomic_delegates]
impl Fonts {
    pub fn register(cx: &App) {}
}

// no test_usage necessary
