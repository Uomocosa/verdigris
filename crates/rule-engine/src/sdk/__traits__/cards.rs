use crate::sdk;

pub trait Cards {
    #[must_use]
    fn top(self, amount: u32) -> Self;

    #[must_use]
    fn except(self, keep: sdk::CardId) -> Self;

    #[must_use]
    fn put_into(self, zone: sdk::Destination) -> sdk::Outcome;
}

impl Cards for Vec<sdk::CardId> {
    fn top(self, amount: u32) -> Self {
        let requested = usize::try_from(amount).unwrap_or(usize::MAX);
        self.into_iter().take(requested).collect()
    }

    fn except(self, keep: sdk::CardId) -> Self {
        self.into_iter().filter(|card| *card != keep).collect()
    }

    fn put_into(self, zone: sdk::Destination) -> sdk::Outcome {
        sdk::Outcome {
            actions: self.into_iter().map(|card| sdk::Action::PutIntoZone { card, zone }).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::sdk;
    use crate::sdk::traits::cards::Cards;
    use crate::sdk::{Action, CardId, Destination};

    #[test]
    fn test_usage() {
        let cards = vec![CardId(1), CardId(2), CardId(3)];
        assert_eq!(cards.clone().top(2), vec![CardId(1), CardId(2)]);
        assert_eq!(cards.clone().except(CardId(2)), vec![CardId(1), CardId(3)]);
        assert_eq!(
            cards.top(9).put_into(Destination::Graveyard),
            sdk::Outcome {
                actions: vec![
                    Action::PutIntoZone {
                        card: CardId(1),
                        zone: Destination::Graveyard
                    },
                    Action::PutIntoZone {
                        card: CardId(2),
                        zone: Destination::Graveyard
                    },
                    Action::PutIntoZone {
                        card: CardId(3),
                        zone: Destination::Graveyard
                    },
                ]
            }
        );
        assert_eq!(
            vec![CardId(1)].put_into(Destination::Exile),
            sdk::Outcome {
                actions: vec![Action::PutIntoZone {
                    card: CardId(1),
                    zone: Destination::Exile
                }],
            }
        );
    }
}
