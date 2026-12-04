use std::rc::Rc;

use bevy::prelude::Entity;
use gpui::{App, ClickEvent, Window};
use verdigris_rule_engine::zones;

use crate::CardSnapshot;

pub type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

pub type HoverResolver = Rc<dyn Fn(&Option<Entity>, &mut Window, &mut App) + 'static>;

#[derive(Clone)]
pub struct CardClickTarget {
    pub card: CardSnapshot,
    pub player: Entity,
    pub zone: zones::ZoneName,
}

pub type CardClickResolver = Rc<dyn Fn(&CardClickTarget, &mut Window, &mut App) + 'static>;
