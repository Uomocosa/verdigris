use crate::testing::prelude::*;

pub const TEST_BACKUP_GRANT: Card = Card {
    name: TestCardName("Test Backup Grant"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Test Backup Grant", cost![1, W]);
            all(creature() & controlled_by(YOU)).gain(backup(1)),
        }
    },
};
