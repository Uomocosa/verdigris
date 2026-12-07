use std::rc::Rc;

use gpui::{Context, Window};

use crate::views;
use crate::{BoardView, settings};

pub fn first_run_handlers(cx: &Context<BoardView>) -> views::FirstRunHandlers {
    let select = Rc::new(cx.listener(
        |view: &mut BoardView,
         mode: &settings::DownloadMode,
         _: &mut Window,
         cx: &mut Context<BoardView>| {
            view.first_run_download = *mode;
            cx.notify();
        },
    ));
    let confirm = Rc::new(cx.listener(
        |view: &mut BoardView,
         mode: &settings::DownloadMode,
         _: &mut Window,
         cx: &mut Context<BoardView>| {
            view.finish_first_run(*mode, cx);
            view.is_first_run_open = false;
            cx.notify();
        },
    ));
    views::FirstRunHandlers { select, confirm }
}

// no test_usage necessary
