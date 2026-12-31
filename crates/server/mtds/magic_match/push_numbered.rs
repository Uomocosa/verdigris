use crate::NumberedMove;
use crate::magic_match;

pub fn push_numbered(
    seat: u32,
    offer: magic_match::ChoiceOffer,
    numbered: &mut Vec<NumberedMove>,
    offered: &mut Vec<magic_match::OfferedMove>,
) {
    let number = u32::try_from(offered.len()).unwrap_or(u32::MAX);
    offered.push(magic_match::OfferedMove {
        number,
        seat,
        prepared: offer.prepared,
        kind: offer.kind,
    });
    numbered.push(NumberedMove {
        number,
        text: offer.text,
        card: offer.card,
        kind: offer.kind,
        target_player: offer.target_player,
        target_stack: offer.target_stack,
        damage_source: offer.damage_source,
        damage_receiver_card: offer.damage_receiver_card,
        damage_receiver_player: offer.damage_receiver_player,
        damage_total: offer.damage_total,
    });
}

// no test_usage necessary
