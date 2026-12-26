use crate::prelude::*;

/// 702.124i
///
/// “Partner with [name]” represents two abilities. It means “You may designate two
/// legendary creature cards as your commander rather than one if each has a ‘partner with [name]’
/// ability with the other’s name” and “When this permanent enters, target player may search their
/// library for a card named [name], reveal it, put it into their hand, then shuffle.”
///
/// # Notes
///
/// Current printed text (e.g. Ley Weaver): “Partner with Lore Weaver (When this creature enters,
/// target player may put Lore Weaver into their hand from their library, then shuffle.)” — the same
/// search, put into hand and shuffle, without “reveal it”.
///
/// The target player may decline (`Target::may`, 608.2d): declining means no search and no
/// shuffle. The searching player is the target player: the zones are the target player's
/// (`LIBRARY.of(player)`, `HAND.of(player)`), whoever it is, never the controller's.
#[keyword("702.124/partner-with")]
pub fn partner_with(name: &'static str) -> logic::Keyword {
    let named = card_text::conditions::name_is(name);
    when(THIS.provided(ENTER), |_| {
        target(1, player()).may(|player| {
            search(LIBRARY.of(player))
                .for_(one(named))
                .then(|found| put(found).into(HAND.of(player)))
                & shuffle(LIBRARY.of(player))
        })
    })
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::partner_with;

    #[test]
    fn partner_with_ability_matches_its_definition() {
        let keyword = partner_with("Lore Weaver");
        assert_eq!(keyword.id, terms::KeywordId("702.124/partner-with"));
        assert_eq!(keyword.params::<(&'static str,)>(), Some(&("Lore Weaver",)));
        assert_eq!(keyword.abilities().len(), 1);
    }
}
