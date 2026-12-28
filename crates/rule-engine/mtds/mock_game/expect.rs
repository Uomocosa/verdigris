use crate::cards;
use crate::testing;
use crate::zones;

pub fn expect(
    game: &testing::MockGame,
    expected: impl IntoIterator<Item = testing::PlayerSetup>,
) -> testing::TestResult {
    let describe_mana_pool = |pool: cards::ManaPool| {
        let parts: Vec<String> = [
            (pool.white, "W"),
            (pool.blue, "U"),
            (pool.black, "B"),
            (pool.red, "R"),
            (pool.green, "G"),
            (pool.colorless, "C"),
        ]
        .into_iter()
        .filter(|&(amount, _symbol)| amount > 0)
        .map(|(amount, symbol)| format!("{amount}{symbol}"))
        .collect();
        if parts.is_empty() {
            "empty".to_string()
        } else {
            parts.join(", ")
        }
    };

    let mut differences: Vec<String> = Vec::new();
    for setup in expected {
        let owner = format!("P{}", setup.seat);

        let setup_only = [
            ("companion", setup.companion.is_some()),
            ("active", setup.active),
            ("battlefield_tapped", !setup.tapped_battlefield.is_empty()),
            (
                "battlefield_owned_by",
                !setup.battlefield_owned_by.is_empty(),
            ),
            ("command_zone", !setup.command_zone.is_empty()),
            ("commanders", !setup.commanders.is_empty()),
            ("hidden_agenda", !setup.hidden_agenda.is_empty()),
            ("attraction_deck", !setup.attraction_deck.is_empty()),
        ];
        for (word, is_written) in setup_only {
            if is_written {
                differences.push(format!(
                    "- {owner} {word}: setup only, cannot be checked in expect"
                ));
            }
        }

        let Some(player) = game.players.get(setup.seat.saturating_sub(1)).copied() else {
            differences.push(format!("- {owner}: game has no such player"));
            continue;
        };

        let zones_to_check = [
            ("hand", setup.hand.as_deref(), zones::ZoneName::Hand),
            (
                "graveyard",
                setup.graveyard.as_deref(),
                zones::ZoneName::Graveyard,
            ),
            ("exile", setup.exile.as_deref(), zones::ZoneName::Exile),
            (
                "battlefield",
                setup.battlefield.as_deref(),
                zones::ZoneName::Battlefield,
            ),
            (
                "library",
                setup.library.as_deref(),
                zones::ZoneName::Library,
            ),
        ];
        for (label, expected_cards, zone) in zones_to_check {
            let Some(expected_cards) = expected_cards else {
                continue;
            };
            if let Some(difference) = game.zone_difference(player, zone, expected_cards) {
                differences.push(format!("- {owner} {label}: {difference}"));
            }
        }

        if let Some(expected_life) = setup.life {
            let found_life = game.life(*player);
            if found_life != expected_life {
                differences.push(format!(
                    "- {owner} life: expected {expected_life}, found {found_life}"
                ));
            }
        }

        if let Some(expected_pool) = setup.mana_pool {
            let found_pool = game.mana_pool(*player);
            if found_pool != expected_pool {
                differences.push(format!(
                    "- {owner} mana_pool: expected {}, found {}",
                    describe_mana_pool(expected_pool),
                    describe_mana_pool(found_pool)
                ));
            }
        }
    }

    if differences.is_empty() {
        Ok(())
    } else {
        Err(testing::TestError::Expect(
            testing::ExpectError::Differences(differences.join("\n")),
        ))
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;

    use super::expect;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, RAISE_THE_ALARM, ACT_OF_TREASON])
                .battlefield([SOLDIER_TOKEN])
                .mana_pool(mana![3, W, R, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [alarm] = game.player(p1).cards_in(HAND).exactly::<1>(RAISE_THE_ALARM)?;
        let [act] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
            p1.cast(alarm).pass_priority(),
            p2.pass_priority(),
            p1.cast(act).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(
            expect(
                &game,
                [
                    P1.graveyard([LIGHTNING_BOLT, RAISE_THE_ALARM, ACT_OF_TREASON])
                        .empty_hand()
                        .battlefield([GRIZZLY_BEARS, SOLDIER_TOKEN, SOLDIER_TOKEN, SOLDIER_TOKEN,])
                        .mana_pool(cards::ManaPool::EMPTY),
                    P2.life(17).empty_battlefield(),
                ],
            ),
            Ok(())
        );

        let error = expect(
            &game,
            [
                P1.hand([LIGHTNING_BOLT]).empty_graveyard().mana_pool(mana![R]),
                P2.life(20),
            ],
        )
        .unwrap_err();
        assert_eq!(
            error,
            TestError::Expect(ExpectError::Differences(
                "- P1 hand: expected [Lightning Bolt], found []\n\
                 - P1 graveyard: expected [], found [Act of Treason, Lightning Bolt, Raise the Alarm]\n\
                 - P1 mana_pool: expected 1R, found empty\n\
                 - P2 life: expected 20, found 17"
                    .to_string()
            ))
        );

        let error = expect(&game, [P2.companion(GRIZZLY_BEARS)]).unwrap_err();
        assert_eq!(
            error.to_string(),
            "expectation failed:\n- P2 companion: setup only, cannot be checked in expect"
        );
        Ok(())
    }
}
