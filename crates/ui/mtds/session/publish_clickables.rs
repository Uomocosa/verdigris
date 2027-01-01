use crate::Session;
use verdigris_server::View;

use crate::online;
use crate::views::{self, ClickPlace};

pub fn publish_clickables(session: &mut Session, clickables: &[views::Clickable], view: &View) {
    let mut elements: Vec<online::PageElement> = Vec::new();
    for clickable in clickables {
        let found = clickable.card.and_then(|card_id| {
            view.players.iter().enumerate().find_map(|(index, player)| {
                player
                    .hand
                    .iter()
                    .chain(player.library.iter())
                    .chain(player.graveyard.iter())
                    .chain(player.exile.iter())
                    .chain(player.command_zone.iter())
                    .chain(player.battlefield.iter())
                    .find(|card| card.id == card_id)
                    .map(|card| (index, card))
            })
        });
        let (owner, is_tapped, is_attacking, name) = match found {
            Some((index, card)) => (
                Some(if index == 0 { "you" } else { "opponent" }.to_owned()),
                card.is_tapped(),
                card.attacking_seat.is_some(),
                if card.name.is_some() {
                    clickable.name.clone()
                } else {
                    String::new()
                },
            ),
            None => (None, false, false, clickable.name.clone()),
        };
        let place = match clickable.place {
            ClickPlace::Hand => "hand",
            ClickPlace::Battlefield => "battlefield",
            ClickPlace::Stack => "stack",
            ClickPlace::Button => "button",
            ClickPlace::List => "list",
            ClickPlace::Portrait => "portrait",
            ClickPlace::CommandZone => "command",
            ClickPlace::Pile => "pile",
        };
        elements.push(online::PageElement {
            name,
            place: place.to_owned(),
            card: clickable.card,
            owner,
            is_tapped,
            is_attacking,
            can_act: clickable.move_number.is_some(),
            rect: Some([
                clickable.rect.x,
                clickable.rect.y,
                clickable.rect.width,
                clickable.rect.height,
            ]),
            action: None,
            index: None,
            code: None,
            data_name: None,
        });
    }
    if elements != session.board_elements {
        session.board_elements = elements;
    }
}

// no test_usage necessary
