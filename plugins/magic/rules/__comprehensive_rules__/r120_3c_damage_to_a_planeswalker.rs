use magic_engine::prelude::*;
use verdigris_plugin::Events;

/// 120.3c Damage dealt to a planeswalker causes that many loyalty counters to be removed from
/// that planeswalker.
///
/// # See also
///
/// 306.8. Damage dealt to a planeswalker results in that many loyalty counters being removed
/// from it.
///
/// # Notes
///
/// A planeswalker that is also a creature gets this result and 120.3d/120.3e as well: 120.3
/// says damage may have "one or more" of its results. No card in the pool makes a
/// planeswalker a creature by player actions today, so that case has no test.
#[must_use]
pub fn r120_3c_damage_to_a_planeswalker(game: &Game, events: &Events) -> Outcome {
    let planeswalkers = game.all(planeswalker());
    events.once_per(|damage: &DealDamage| {
        let recipient = damage.recipient;
        let amount = damage.amount;
        let is_planeswalker = planeswalkers.iter().any(|card| card.entity == recipient);
        recipient.counters(LOYALTY).decrease(amount).when(is_planeswalker)
    })
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::LOYALTY;
    use verdigris_rule_engine::counters::Counters;
    use verdigris_rule_engine::mana;
    use verdigris_rule_engine::plugins;
    use verdigris_rule_engine::testing::*;
    use verdigris_rule_engine::turns;
    use verdigris_rule_engine::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn lightning_bolt_at_a_planeswalker_with_three_loyalty_puts_it_in_the_graveyard() -> TestResult
    {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(1, turns::Step::PrecombatMain).players([
                P1.battlefield([SPACE_BELEREN]),
                P2.active().hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            ]);
        let [beleren] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPACE_BELEREN)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p2.cast(bolt).targeting(beleren).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(beleren).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn a_planeswalker_dealt_less_damage_than_its_loyalty_stays_with_the_rest() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TAMIYO_COMPLEATED_SAGE]),
            P2.active().hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [tamiyo] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAMIYO_COMPLEATED_SAGE)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        assert_eq!(
            game.get::<Counters>(tamiyo).map(|held| held.get(LOYALTY)),
            Some(5),
            "306.5b: the setup puts Tamiyo on the battlefield with its printed loyalty"
        );
        game.play([
            p2.cast(bolt).targeting(tamiyo).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.card(tamiyo).is_in(BATTLEFIELD).of(p1));
        assert_eq!(
            game.get::<Counters>(tamiyo).map(|held| held.get(LOYALTY)),
            Some(2),
            "120.3c: three damage removes three loyalty counters from five"
        );
        Ok(())
    }

    #[test]
    fn damage_to_a_player_is_announced_once_with_a_planeswalker_in_the_game() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([SCROLL_THIEF, TAMIYO_COMPLEATED_SAGE]), P2]);
        let [thief] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SCROLL_THIEF)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([thief]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 19);
        game.pass_priority()?;
        game.pass_priority()?;
        assert!(
            game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS).is_ok(),
            "120.3 writes Did<DealDamage> once; a second announcement would draw twice"
        );
        Ok(())
    }

    #[test]
    fn damage_to_a_planeswalker_removes_its_loyalty_from_wasm() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "120.3c",
                &wasm_guest_bytes("magic_rules_wasm").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.battlefield([SPACE_BELEREN]),
            P2.active().hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [beleren] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPACE_BELEREN)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p2.cast(bolt).targeting(beleren).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert_eq!(
            game.plugin_error(),
            None,
            "120.3c must load as a WASM replacement"
        );
        assert!(game.moved(beleren).to(GRAVEYARD).of(p1));
        Ok(())
    }
}
