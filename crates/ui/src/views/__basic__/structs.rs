use crate::layout;
use crate::online;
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

pub struct OnlineSnapshot {
    pub screen: online::Screen,
    pub lost: bool,
    pub toast: Option<String>,
    pub closed_text: Option<String>,
    pub link: Option<String>,
    pub waiting_line: Option<String>,
    pub copy_label: String,
    pub formats: Vec<OnlineFormat>,
    pub decks: Vec<OnlineDeck>,
    pub waiting_games: Vec<OnlineWaitingGame>,
}

pub struct OnlineFormat {
    pub label: String,
    pub sub: String,
    pub selected: bool,
}

pub struct OnlineDeck {
    pub name: String,
    pub symbols: Vec<String>,
    pub selected: bool,
}

pub struct OnlineWaitingGame {
    pub code: String,
    pub format: String,
}

pub struct OnlineStartLayout {
    pub portrait: bool,
    pub pad_x: f32,
    pub pad_y: f32,
    pub tile_h: f32,
    pub tile_w: f32,
    pub inner_w: f32,
    pub new_x: f32,
    pub new_y: f32,
    pub new_w: f32,
    pub new_h: f32,
    pub games_x: f32,
    pub games_y: f32,
    pub games_w: f32,
    pub games_h: f32,
    pub heading_height: f32,
    pub top: f32,
    pub join_h: f32,
}

pub struct OnlineWaitingLayout {
    pub pad_x: f32,
    pub pad_y: f32,
    pub panel_x: f32,
    pub panel_y: f32,
    pub panel_w: f32,
    pub panel_h: f32,
    pub inner_w: f32,
    pub heading_h: f32,
    pub note_h: f32,
    pub back_h: f32,
    pub back_w: f32,
}
