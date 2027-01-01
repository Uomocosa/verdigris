use verdigris_server::GameFormat;

use crate::Session;
use crate::online;
use crate::views;

pub fn online_snapshot() -> views::OnlineSnapshot {
    Session::with_global(|session| {
        let formats = session
            .formats_json()
            .iter()
            .map(|value| views::OnlineFormat {
                label: value["label"].as_str().unwrap_or_default().to_owned(),
                sub: value["sub"].as_str().unwrap_or_default().to_owned(),
                selected: value["selected"].as_bool().unwrap_or(false),
            })
            .collect();
        let decks = session
            .decks
            .iter()
            .map(|name| views::OnlineDeck {
                selected: session.deck.as_deref() == Some(name.as_str()),
                symbols: Session::deck_symbols(name),
                name: name.clone(),
            })
            .collect();
        let waiting_games = session
            .waiting_games
            .iter()
            .map(|game| views::OnlineWaitingGame {
                code: game.code.clone(),
                format: match game.format {
                    GameFormat::OneVsOne => "1v1",
                    GameFormat::CommanderOneVsOne => "Commander 1v1",
                }
                .to_owned(),
            })
            .collect();
        let copy_label = if session.copy_failed {
            "Select and copy the link"
        } else if session.copy_until_ms.is_some_and(|until| session.now_ms < until) {
            "Copied"
        } else {
            "Copy link"
        }
        .to_owned();
        let lost = !session.is_connected
            && session.code.is_some()
            && matches!(
                session.screen,
                online::Screen::Board | online::Screen::Waiting
            );
        let format_label = match session.format {
            GameFormat::OneVsOne => "1v1",
            GameFormat::CommanderOneVsOne => "Commander 1v1",
        };
        views::OnlineSnapshot {
            screen: session.screen,
            lost,
            toast: session.toast.clone(),
            closed_text: session.closed_text.clone(),
            link: session.code.as_ref().map(|code| format!("{}/game/{code}", session.base)),
            waiting_line: session.code.as_ref().map(|code| {
                format!(
                    "{format_label} \u{00b7} {} \u{00b7} game {code}",
                    session.deck.clone().unwrap_or_default()
                )
            }),
            copy_label,
            formats,
            decks,
            waiting_games,
        }
    })
}

// no test_usage necessary
