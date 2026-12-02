use std::cell::{Cell, RefCell};

use gpui::{
    App, AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, Window,
    div, rgb,
};

use crate::constants;
use crate::testing;
use crate::views;

thread_local! {
    static SCENE: RefCell<Option<testing::PreviewScene>> = const { RefCell::new(None) };
    static CURRENT: Cell<Option<usize>> = const { Cell::new(None) };
    static NEXT: Cell<usize> = const { Cell::new(0) };
}

pub struct PreviewHost;

impl Render for PreviewHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rendered = SCENE.with(|scene| {
            CURRENT.with(|current| {
                let borrowed = scene.borrow();
                let scene = borrowed.as_ref()?;
                let element = scene.elements.get(current.get()?)?;
                Some(((element.build)(cx), scene.is_centered))
            })
        });
        let Some((element, is_centered)) = rendered else {
            return div()
                .size_full()
                .bg(rgb(constants::BACKGROUND))
                .font_family("Inter")
                .into_any_element();
        };
        if is_centered {
            let centered = lele_gpui_preview::scene::GpuiScene::centered(element, window);
            div()
                .size_full()
                .bg(rgb(BACKDROP))
                .text_color(rgb(constants::TEXT))
                .font_family("Inter")
                .child(centered)
                .into_any_element()
        } else {
            element
        }
    }
}

impl PreviewHost {
    pub fn build(_window: &mut Window, cx: &mut App) -> gpui::AnyView {
        views::Fonts::register(cx);
        cx.new(|_| Self).into()
    }
}

impl PreviewHost {
    pub fn prepare(scene: testing::PreviewScene) {
        SCENE.with(|stored| *stored.borrow_mut() = Some(scene));
        CURRENT.with(|stored| stored.set(Some(0)));
        NEXT.with(|stored| stored.set(0));
    }

    pub fn apply(window: &mut Window, cx: &mut App) {
        cx.set_reduce_motion(true);
        CURRENT.with(|stored| {
            stored.set(Some(NEXT.with(|next| {
                let index = next.get();
                next.set(index.saturating_add(1));
                index
            })));
        });
        window.refresh();
    }
}

#[rustfmt::skip]
impl PreviewHost {
    pub(crate) fn element_count() -> usize { SCENE.with(|stored| stored.borrow().as_ref().map_or(0, |scene| scene.elements.len())) }
}

const BACKDROP: u32 = 0x001e_1e1e;

#[cfg(test)]
mod tests {
    use lele_preview_core::scene::Kind;

    use crate::testing;
    use crate::testing::PreviewHost;

    #[test]
    fn test_usage() {
        PreviewHost::prepare(testing::PreviewScene {
            elements: Vec::new(),
            is_centered: true,
        });
        assert_eq!(PreviewHost::element_count(), 0);
        let scene = testing::preview_scene("probe", Kind::Component, Vec::new());
        assert_eq!(scene.name, "probe");
    }
}
