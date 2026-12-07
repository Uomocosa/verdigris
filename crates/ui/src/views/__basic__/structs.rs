use crate::views;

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
