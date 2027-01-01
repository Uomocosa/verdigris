use gpui::{App, AppContext as _, IntoElement as _};
use verdigris_server::{GameFormat, WaitingGame};

use crate::online;
use crate::settings;
use crate::testing::{PreviewBoardState, PreviewElement, engine_for_preview};
use crate::{BoardView, CardImageCache, Session, View};

#[must_use]
pub fn online_screen_states() -> Vec<PreviewElement> {
    [
        (online::Screen::Start, "start", false, false),
        (
            online::Screen::Start,
            "start with a waiting game",
            true,
            false,
        ),
        (online::Screen::Waiting, "waiting", false, false),
        (online::Screen::Closed, "game closed", false, false),
        (online::Screen::Board, "connection lost", false, true),
    ]
    .into_iter()
    .map(|(screen, label, with_waiting, lost)| PreviewElement {
        label: label.to_owned(),
        build: Box::new(move |cx: &mut App| {
            cx.set_global(settings::Settings::default());
            cx.set_global(CardImageCache::offline());
            Session::reset_global();
            Session::with_global(|session| {
                session.start("http://127.0.0.1:8080/SECRET".to_owned(), None, None, 0);
                session.socket_opened(0);
                session.screen = screen;
                if with_waiting {
                    session.waiting_games = vec![
                        WaitingGame {
                            code: "K7QF".to_owned(),
                            format: GameFormat::OneVsOne,
                        },
                        WaitingGame {
                            code: "M2XD".to_owned(),
                            format: GameFormat::CommanderOneVsOne,
                        },
                    ];
                }
                if screen == online::Screen::Waiting {
                    session.code = Some("K7QF".to_owned());
                    session.seat = Some(0);
                    session.token = Some("token-0".to_owned());
                }
                if screen == online::Screen::Closed {
                    session.closed_text =
                        Some("The server is stopping. Start a new game later.".to_owned());
                }
                if lost {
                    let mut engine = engine_for_preview(PreviewBoardState::Opening);
                    let snapshot = engine.snapshot(0);
                    let board = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                    session.code = Some("K7QF".to_owned());
                    session.seat = Some(0);
                    session.token = Some("token-0".to_owned());
                    session.view = Some(board);
                    session.is_connected = false;
                }
            });
            let view: gpui::AnyView = cx.new(|_| BoardView::online_board()).into();
            view.into_any_element()
        }),
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::online_screen_states;

    #[test]
    fn test_usage() {
        let states = online_screen_states();
        assert_eq!(states.len(), 5);
        assert_eq!(states[0].label, "start");
        assert_eq!(states[4].label, "connection lost");
    }
}
