use crate::Session;
use serde_json::{Value, json};
use verdigris_server::GameFormat;

use crate::online::{Connect, Screen, StoredSeatAction};

pub fn ui_json(session: &mut Session) -> String {
    let connect = session.connect == Connect::Yes;
    let reconnect = session.connect == Connect::Reconnect;
    session.connect = Connect::No;
    let (store_seat, forget_seat) = match std::mem::take(&mut session.stored_action) {
        StoredSeatAction::Store(stored) => (Some(stored), false),
        StoredSeatAction::Forget => (None, true),
        StoredSeatAction::None => (None, false),
    };
    let address = session.pending_address.take();
    let copy_text = session.pending_copy.take();
    let screen_name = match session.screen {
        Screen::Start => "start",
        Screen::Waiting => "waiting",
        Screen::Board => "board",
        Screen::Closed => "closed",
    };
    let format_label = |format: GameFormat| match format {
        GameFormat::OneVsOne => "1v1",
        GameFormat::CommanderOneVsOne => "Commander 1v1",
    };
    let decks: Vec<Value> = session
        .decks
        .iter()
        .map(|name| {
            json!({
                "name": name,
                "symbols": Session::deck_symbols(name),
                "selected": session.deck.as_deref() == Some(name.as_str()),
            })
        })
        .collect();
    let waiting_games: Vec<Value> = session
        .waiting_games
        .iter()
        .map(|game| json!({ "code": game.code, "format": format_label(game.format) }))
        .collect();
    let copy_label = if session.copy_failed {
        "Select and copy the link"
    } else if session.copy_until_ms.is_some_and(|until| session.now_ms < until) {
        "Copied"
    } else {
        "Copy link"
    };
    let is_lost = !session.is_connected
        && session.code.is_some()
        && matches!(session.screen, Screen::Board | Screen::Waiting);
    let board = Some(json!({
        "elements": session.board_elements.iter().map(|element| json!({
            "name": element.name,
            "place": element.place,
            "card": element.card,
            "owner": element.owner,
            "tapped": element.is_tapped,
            "attacking": element.is_attacking,
            "can_act": element.can_act,
            "rect": element.rect,
            "action": element.action,
            "index": element.index,
            "code": element.code,
            "data_name": element.data_name,
        })).collect::<Vec<_>>(),
        "zones": session.zones_json(),
    }));
    let link = session.code.as_ref().map(|code| format!("{}/game/{code}", session.base));
    let value = json!({
        "screen": screen_name,
        "connect": connect,
        "reconnect": reconnect,
        "store_seat": store_seat,
        "forget_seat": forget_seat,
        "address": address,
        "copy_text": copy_text,
        "toast": session.toast,
        "connection_lost": is_lost,
        "formats": session.formats_json(),
        "decks": decks,
        "waiting_games": waiting_games,
        "link": link,
        "waiting_line": session.code.as_ref().map(|code| format!(
            "{} · {} · game {}",
            format_label(session.format),
            session.deck.clone().unwrap_or_default(),
            code
        )),
        "copy_label": copy_label,
        "closed_text": session.closed_text,
        "state": session.state_json(),
        "board": board,
    });
    let text = value.to_string();
    if text == session.last_poll {
        return String::new();
    }
    session.last_poll.clone_from(&text);
    text
}

// no test_usage necessary
