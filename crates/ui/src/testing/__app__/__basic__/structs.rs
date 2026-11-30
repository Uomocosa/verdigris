use gpui::{AnyElement, App};

pub struct PreviewElement {
    pub label: String,
    pub build: Box<dyn Fn(&mut App) -> AnyElement>,
}

pub struct PreviewScene {
    pub elements: Vec<PreviewElement>,
    pub is_centered: bool,
}
