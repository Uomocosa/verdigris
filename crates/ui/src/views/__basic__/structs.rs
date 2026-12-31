use crate::layout;
use crate::views;

#[derive(Clone, Debug, PartialEq)]
pub struct Clickable {
    pub name: String,
    pub place: views::ClickPlace,
    pub card: Option<u64>,
    pub rect: layout::Rect,
    pub move_number: Option<u32>,
}

pub struct AboutHandlers {
    pub toggle: views::ClickHandler,
    pub close: views::ClickHandler,
    pub download: views::DownloadModeHandler,
    pub clear_cache: views::ClickHandler,
    pub escape: views::KeyDownHandler,
}

pub struct FirstRunHandlers {
    pub select: views::DownloadModeHandler,
    pub confirm: views::DownloadModeHandler,
}
