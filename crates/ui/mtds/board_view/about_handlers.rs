use std::rc::Rc;

use gpui::{ClickEvent, Context, KeyDownEvent, Window};

use crate::views;
use crate::{BoardView, cards, settings};

pub fn about_handlers(cx: &Context<BoardView>) -> views::AboutHandlers {
    let on_toggle = Rc::new(cx.listener(
        |view: &mut BoardView, _: &ClickEvent, window: &mut Window, cx: &mut Context<BoardView>| {
            view.is_about_open = !view.is_about_open;
            if view.is_about_open {
                let focus = cx.focus_handle();
                focus.focus(window, cx);
                view.about_focus = Some(focus);
            } else {
                view.about_focus = None;
            }
            cx.notify();
        },
    ));
    let on_close = Rc::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
        view.is_about_open = false;
        view.about_focus = None;
        cx.notify();
    }));
    let on_download = Rc::new(cx.listener(
        |_: &mut BoardView,
         mode: &settings::DownloadMode,
         _: &mut Window,
         cx: &mut Context<BoardView>| {
            let mut updated = cx.global::<settings::Settings>().clone();
            updated.images.download = *mode;
            if let Some(path) = settings::Settings::settings_path()
                && let Err(error) = updated.save(&path)
            {
                eprintln!("warning: could not save settings: {error}");
            }
            cx.set_global(updated);
            if cx.has_global::<cards::CardImageCache>() {
                cx.global_mut::<cards::CardImageCache>().download = *mode;
            }
            cx.notify();
        },
    ));
    let on_clear_cache = Rc::new(cx.listener(|_: &mut BoardView, _: &ClickEvent, _, cx| {
        if cx.has_global::<cards::CardImageCache>() {
            cx.global_mut::<cards::CardImageCache>().clear();
        }
        cx.notify();
    }));
    let escape = Rc::new(cx.listener(
        |view: &mut BoardView,
         event: &KeyDownEvent,
         _: &mut Window,
         cx: &mut Context<BoardView>| {
            if view.is_about_open && event.keystroke.key == "escape" {
                view.is_about_open = false;
                view.about_focus = None;
                cx.notify();
            }
        },
    ));
    views::AboutHandlers {
        toggle: on_toggle,
        close: on_close,
        download: on_download,
        clear_cache: on_clear_cache,
        escape,
    }
}

// no test_usage necessary
