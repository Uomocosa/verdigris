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
/// The search asks with `Count::up_to(1)`, so the target player may decline by finding no card. The
/// searching player is the target player: `r701_23a` rebuilds a zone written `LIBRARY.of(YOU)` for
/// the searching player before building candidates, so the offered candidates, the hand the found
/// card is put into and the library that is shuffled are the target player's, whoever it is.
#[must_use]
pub fn partner_with(name: &str) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::CardName(name.to_owned()), abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.124/partner-with");

fn abilities(name: &terms::CardName) -> Vec<terms::Modification> {
    let named = card_text::conditions::name_is(name.as_str());
    modifications![when(THIS.provided(ENTER), |_| {
        let player = target(1, player());
        player.clone().do_(search(1, LIBRARY.of(YOU), named).into(HAND.of(YOU)))
            & player.do_(shuffle(LIBRARY.of(YOU)))
    })]
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::partner_with;

    #[test]
    fn partner_with_ability_matches_its_definition() {
        let keyword = partner_with("Lore Weaver");
        assert_eq!(keyword.id, terms::KeywordId("702.124/partner-with"));
        assert_eq!(
            keyword.params::<terms::CardName>(),
            Some(&terms::CardName("Lore Weaver".to_owned()))
        );
        assert_eq!(keyword.abilities().len(), 1);
    }
}
