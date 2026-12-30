use crate::logic;
use crate::terms;

pub fn remove(cards: &mut logic::Cards, name: &str) {
    cards.requests.push(logic::CardRequest::Remove(terms::CardName(String::from(
        name,
    ))));
}

#[cfg(test)]
mod tests {
    use crate::logic::{CardRequest, Cards};
    use crate::terms::CardName;

    use super::remove;

    #[test]
    fn test_usage() {
        let mut cards = Cards::default();
        remove(&mut cards, "Grizzly Bears");
        assert_eq!(
            cards.requests,
            [CardRequest::Remove(CardName(String::from("Grizzly Bears")))]
        );
    }
}
