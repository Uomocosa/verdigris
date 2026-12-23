use crate::cards;
use vocabulary::terms;

#[derive(Clone, Debug)]
pub struct PlayerSetup {
    pub(crate) seat: usize,
    pub(crate) hand: Vec<cards::CardDefinition>,
    pub(crate) graveyard: Vec<cards::CardDefinition>,
    pub(crate) exile: Vec<cards::CardDefinition>,
    pub(crate) battlefield: Vec<cards::CardDefinition>,
    pub(crate) battlefield_owned_by: Vec<(usize, cards::CardDefinition)>,
    pub(crate) tapped_battlefield: Vec<cards::CardDefinition>,
    pub(crate) library: Option<Vec<cards::CardDefinition>>,
    pub(crate) command_zone: Vec<cards::CardDefinition>,
    pub(crate) commanders: Vec<cards::CardDefinition>,
    pub(crate) hidden_agenda: Vec<(cards::CardDefinition, Vec<terms::CardName>)>,
    pub(crate) companion: Option<cards::CardDefinition>,
    pub(crate) attraction_deck: Vec<cards::CardDefinition>,
    pub(crate) mana_pool: cards::ManaPool,
    pub(crate) life: i32,
    pub(crate) active: bool,
}

impl PlayerSetup {
    #[must_use]
    pub const fn seat(seat: usize) -> Self {
        Self {
            seat,
            hand: Vec::new(),
            graveyard: Vec::new(),
            exile: Vec::new(),
            battlefield: Vec::new(),
            battlefield_owned_by: Vec::new(),
            tapped_battlefield: Vec::new(),
            library: None,
            command_zone: Vec::new(),
            commanders: Vec::new(),
            hidden_agenda: Vec::new(),
            companion: None,
            attraction_deck: Vec::new(),
            mana_pool: cards::ManaPool::EMPTY,
            life: 20,
            active: false,
        }
    }
}

impl PlayerSetup {
    #[must_use]
    pub fn hand(
        mut self,
        definitions: impl IntoIterator<Item = impl Into<cards::CardDefinition>>,
    ) -> Self {
        self.hand.extend(definitions.into_iter().map(Into::into));
        self
    }

    #[must_use]
    pub fn graveyard(
        mut self,
        definitions: impl IntoIterator<Item = impl Into<cards::CardDefinition>>,
    ) -> Self {
        self.graveyard.extend(definitions.into_iter().map(Into::into));
        self
    }

    #[must_use]
    pub fn exile(
        mut self,
        definitions: impl IntoIterator<Item = impl Into<cards::CardDefinition>>,
    ) -> Self {
        self.exile.extend(definitions.into_iter().map(Into::into));
        self
    }

    #[must_use]
    pub fn battlefield(
        mut self,
        definitions: impl IntoIterator<Item = impl Into<cards::CardDefinition>>,
    ) -> Self {
        self.battlefield.extend(definitions.into_iter().map(Into::into));
        self
    }

    #[must_use]
    pub fn battlefield_tapped(
        mut self,
        definitions: impl IntoIterator<Item = impl Into<cards::CardDefinition>>,
    ) -> Self {
        self.tapped_battlefield.extend(definitions.into_iter().map(Into::into));
        self
    }

    #[must_use]
    pub fn battlefield_owned_by(
        mut self,
        owner: &Self,
        definitions: impl IntoIterator<Item = impl Into<cards::CardDefinition>>,
    ) -> Self {
        self.battlefield_owned_by
            .extend(definitions.into_iter().map(|definition| (owner.seat, definition.into())));
        self
    }

    #[must_use]
    pub fn library(
        mut self,
        definitions: impl IntoIterator<Item = impl Into<cards::CardDefinition>>,
    ) -> Self {
        self.library = Some(definitions.into_iter().map(Into::into).collect());
        self
    }

    #[must_use]
    pub fn commanders(
        mut self,
        definitions: impl IntoIterator<Item = impl Into<cards::CardDefinition>>,
    ) -> Self {
        self.commanders.extend(definitions.into_iter().map(Into::into));
        self
    }

    #[must_use]
    pub fn command_zone(
        mut self,
        definitions: impl IntoIterator<Item = impl Into<cards::CardDefinition>>,
    ) -> Self {
        self.command_zone.extend(definitions.into_iter().map(Into::into));
        self
    }

    #[must_use]
    pub fn hidden_agenda(
        mut self,
        definition: impl Into<cards::CardDefinition>,
        chosen_name: &str,
    ) -> Self {
        self.hidden_agenda.push((
            definition.into(),
            vec![terms::CardName(chosen_name.to_owned())],
        ));
        self
    }

    #[must_use]
    pub fn double_agenda(
        mut self,
        definition: impl Into<cards::CardDefinition>,
        chosen_names: [&str; 2],
    ) -> Self {
        self.hidden_agenda.push((
            definition.into(),
            chosen_names.into_iter().map(|name| terms::CardName(name.to_owned())).collect(),
        ));
        self
    }

    #[must_use]
    pub fn companion(mut self, definition: impl Into<cards::CardDefinition>) -> Self {
        self.companion = Some(definition.into());
        self
    }

    #[must_use]
    pub fn attraction_deck(
        mut self,
        definitions: impl IntoIterator<Item = impl Into<cards::CardDefinition>>,
    ) -> Self {
        self.attraction_deck = definitions.into_iter().map(Into::into).collect();
        self
    }

    #[must_use]
    pub fn empty_library(mut self) -> Self {
        self.library = Some(Vec::new());
        self
    }

    #[must_use]
    pub const fn mana_pool(mut self, pool: cards::ManaPool) -> Self {
        self.mana_pool = pool;
        self
    }

    #[must_use]
    pub const fn life(mut self, amount: i32) -> Self {
        self.life = amount;
        self
    }

    #[must_use]
    pub const fn active(mut self) -> Self {
        self.active = true;
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn test_usage() {
        let setup = P3
            .life(7)
            .mana_pool(mana![2, U])
            .hand([DIVINATION])
            .graveyard([MURDER])
            .exile([MURDER])
            .battlefield([GRIZZLY_BEARS])
            .battlefield_owned_by(&P1, [MURDER])
            .commanders([GRIZZLY_BEARS, MURDER])
            .attraction_deck([MURDER])
            .library([MURDER]);

        assert_eq!(setup.seat, 3);
        assert_eq!(setup.life, 7);
        assert_eq!(setup.mana_pool, mana![2, U]);
        assert_eq!(setup.hand, vec![cards::CardDefinition::from(DIVINATION)]);
        assert_eq!(setup.graveyard, vec![cards::CardDefinition::from(MURDER)]);
        assert_eq!(setup.exile, vec![cards::CardDefinition::from(MURDER)]);
        assert_eq!(
            setup.battlefield,
            vec![cards::CardDefinition::from(GRIZZLY_BEARS)]
        );
        assert_eq!(
            setup.library,
            Some(vec![cards::CardDefinition::from(MURDER)])
        );
        assert_eq!(
            setup.commanders,
            vec![
                cards::CardDefinition::from(GRIZZLY_BEARS),
                cards::CardDefinition::from(MURDER)
            ]
        );
        assert_eq!(
            setup.battlefield_owned_by,
            vec![(1, cards::CardDefinition::from(MURDER))]
        );
        assert!(!setup.active);
        assert_eq!(P1.empty_library().library, Some(vec![]));
        assert_eq!(
            setup.attraction_deck,
            vec![cards::CardDefinition::from(MURDER)]
        );
    }

    #[test]
    fn card_constant_name_matches_its_definition() {
        let fixtures = [
            CANCEL,
            DARKSTEEL_MYR,
            DISPEL,
            DIVINATION,
            DOOM_BLADE,
            ESSENCE_SCATTER,
            FOREST,
            GIANT_GROWTH,
            GRIZZLY_BEARS,
            LIGHTNING_BOLT,
            MIND_ROT,
            MOUNTAIN,
            MURDER,
            NEGATE,
            SIGN_IN_BLOOD,
            TYPHOID_RATS,
            UNLEASH_FURY,
            WALKING_CORPSE,
        ];

        for card in fixtures {
            assert_eq!(*((card.definition)()).name, *card.name);
        }
    }

    #[test]
    fn hand_places_a_card_constant_in_the_hand_zone() {
        let (game, [p1, _]) = MockGame::new([P1.hand([LIGHTNING_BOLT]), P2]);

        assert!(game.player(p1).cards_in(HAND).has(LIGHTNING_BOLT));
    }
}
