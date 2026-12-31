use std::rc::Rc;

use gpui::{App, ClickEvent, KeyDownEvent, Window};
use verdigris_rule_engine::zones;

use crate::CardView;
use crate::settings;

pub type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

pub type DownloadModeHandler = Rc<dyn Fn(&settings::DownloadMode, &mut Window, &mut App) + 'static>;

pub type KeyDownHandler = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App) + 'static>;

pub type HoverResolver = Rc<dyn Fn(&Option<u64>, &mut Window, &mut App) + 'static>;

#[derive(Clone)]
pub struct CardClickTarget {
    pub card: CardView,
    pub player: u32,
    pub zone: zones::ZoneName,
}

pub type CardClickResolver = Rc<dyn Fn(&CardClickTarget, &mut Window, &mut App) + 'static>;
