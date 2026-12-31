use bevy::prelude::{Entity, Has};
use verdigris_rule_engine::cards;
use verdigris_rule_engine::counters;
use verdigris_rule_engine::testing;
use verdigris_rule_engine::zones;

use crate::{CardSnapshot, CardVisibility};

pub fn from_zone(
    game: &mut testing::MockGame,
    owner: testing::TestPlayer,
    zone: impl Into<zones::ZoneName>,
    viewer: testing::TestPlayer,
) -> Vec<CardSnapshot> {
    let zone = zone.into();
    let visibility = match zone {
        zones::ZoneName::Hand if owner == viewer => CardVisibility::Front,
        zones::ZoneName::Hand | zones::ZoneName::Library => CardVisibility::Back,
        _ => CardVisibility::Front,
    };
    let zone_entity = game.zone_entity(owner, zone);
    let mut predecessor: std::collections::HashMap<Entity, Entity> =
        std::collections::HashMap::new();
    let _mapped = game.with_query::<(Entity, &zones::LeftZone), usize>(|found| {
        for (old, zones::LeftZone(new)) in found.iter() {
            predecessor.insert(*new, old);
        }
        predecessor.len()
    });
    let origin_of = |entity: Entity| {
        let mut current = entity;
        let mut guard = predecessor.len().saturating_add(1);
        while let Some(old) = predecessor.get(&current).copied() {
            if old == current || guard == 0 {
                break;
            }
            guard = guard.saturating_sub(1);
            current = old;
        }
        current
    };
    let owner_entity: Entity = owner.into();
    let shared_zone = zone == zones::ZoneName::Exile;
    let mut snapshots: Vec<CardSnapshot> = game.with_query::<(
        Entity,
        &cards::CardDefinition,
        &zones::InZone,
        Has<cards::Tapped>,
        Option<&counters::Counters>,
        Option<&cards::Owner>,
    ), _>(|found| {
        found
            .iter()
            .filter(|(_, _, in_zone, _, _, card_owner)| {
                Some(***in_zone) == zone_entity
                    && (!shared_zone || card_owner.is_none_or(|owned| ***owned == owner_entity))
            })
            .map(|(entity, definition, _, tapped, held, _)| {
                let shown = visibility == CardVisibility::Front;
                CardSnapshot::from_engine(
                    entity,
                    shown.then(|| definition.clone()),
                    None,
                    None,
                    None,
                    shown.then_some(held).flatten(),
                    visibility,
                    shown && tapped,
                    false,
                )
            })
            .collect()
    });
    snapshots.sort_by_key(|snapshot| snapshot.entity.index());
    bevy::log::trace!(zone = ?zone, cards = snapshots.len(), "query order is archetype creation order, not zone entry order: snapshot pinned to entity order");
    let hand_costs = if zone == zones::ZoneName::Hand && visibility == CardVisibility::Front {
        game.hand_costs_now(owner)
    } else {
        std::collections::BTreeMap::new()
    };
    for snapshot in &mut snapshots {
        let origin = origin_of(snapshot.entity);
        if snapshot.visibility == CardVisibility::Front {
            snapshot.origin_entity = origin;
            snapshot.current_power_toughness = game.pt(snapshot.entity);
            snapshot.current_characteristics =
                game.characteristics_now(snapshot.entity).map(Box::new);
            if zone == zones::ZoneName::Hand {
                snapshot.cost_now = hand_costs
                    .get(&snapshot.entity)
                    .copied()
                    .flatten()
                    .map(|mana| mana.printed_symbols());
            }
        } else if owner == viewer {
            snapshot.origin_entity = origin;
        } else {
            snapshot.entity = CardSnapshot::hidden_id(snapshot.entity);
            snapshot.origin_entity = CardSnapshot::hidden_id(origin);
        }
    }
    snapshots
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::HAND;

    use crate::{CardVisibility, EngineHost};

    use super::from_zone;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        assert_eq!(from_zone(&mut host.game, player, HAND, player).len(), 7);
    }

    #[test]
    fn hands_face_the_viewer_and_libraries_show_backs() {
        use verdigris_rule_engine::LIBRARY;

        let mut host = EngineHost::new_two_player();
        let [player, opponent] = host.players;
        let mine = from_zone(&mut host.game, player, HAND, player);
        assert_eq!(mine.len(), 7);
        assert!(mine.iter().all(|card| card.visibility == CardVisibility::Front));
        let theirs = from_zone(&mut host.game, opponent, HAND, player);
        assert_eq!(theirs.len(), 7);
        assert!(theirs.iter().all(|card| card.visibility == CardVisibility::Back));
        assert!(
            theirs
                .iter()
                .all(|card| card.current_characteristics.is_none() && card.cost_now.is_none()),
            "an opponent's hidden hand card gives nothing away through the new reads"
        );
        assert!(
            theirs.iter().all(|card| card.definition.is_none()
                && card.counters.iter().next().is_none()
                && card.current_power_toughness.is_none()
                && card.name().is_empty()),
            "an opponent's hidden hand card carries no definition, counters or cost"
        );
        assert!(
            mine.iter().all(|card| card.current_characteristics.is_some()),
            "my own hand cards read their current characteristics"
        );
        let library = from_zone(&mut host.game, player, LIBRARY, player);
        assert_eq!(library.len(), 20);
        assert!(library.iter().all(|card| card.visibility == CardVisibility::Back));
        assert!(
            library
                .iter()
                .all(|card| card.current_characteristics.is_none() && card.cost_now.is_none())
        );
        assert!(
            library.iter().all(|card| card.definition.is_none()),
            "even the owner's library cards carry no definition"
        );
    }

    #[test]
    fn a_hidden_draw_keeps_its_scrambled_origin() {
        use verdigris_rule_engine::LIBRARY;

        let mut host = EngineHost::new_two_player();
        let [player, opponent] = host.players;
        let library_before: Vec<_> = from_zone(&mut host.game, opponent, LIBRARY, player)
            .into_iter()
            .map(|card| card.entity)
            .collect();
        let hand_before: Vec<_> = from_zone(&mut host.game, opponent, HAND, player)
            .into_iter()
            .map(|card| card.entity)
            .collect();
        for _ in 0..200 {
            if from_zone(&mut host.game, opponent, HAND, player).len() > hand_before.len() {
                break;
            }
            host.pass_all();
        }
        let hand_after = from_zone(&mut host.game, opponent, HAND, player);
        assert_eq!(hand_after.len(), hand_before.len() + 1, "the draw happened");
        let drawn = hand_after
            .iter()
            .find(|card| !hand_before.contains(&card.entity))
            .expect("the drawn card");
        let mut origin_in_library = false;
        for entity in &library_before {
            if *entity == drawn.origin_entity {
                origin_in_library = true;
            }
        }
        assert!(
            origin_in_library,
            "the drawn back flies from its library card's scrambled id"
        );
        assert!(drawn.definition.is_none(), "the drawn card is still a back");
    }

    #[test]
    fn a_creature_with_giant_growth_and_jump_reads_its_current_state() {
        use verdigris_rule_engine::BATTLEFIELD;
        use verdigris_rule_engine::cards;
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{GIANT_GROWTH, GRIZZLY_BEARS, JUMP, MockGame, P1, P2};

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([GIANT_GROWTH, JUMP]).mana_pool(mana![G, U]),
            P2,
        ]);
        let [bears] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).expect("bears");
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH).expect("growth");
        let [jump] = game.player(p1).cards_in(HAND).exactly::<1>(JUMP).expect("jump");
        game.play([
            p1.cast(growth).targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
            p1.cast(jump).targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])
        .expect("growth and jump resolve");
        let battlefield = from_zone(&mut game, p1, BATTLEFIELD, p1);
        let bears =
            battlefield.iter().find(|card| card.name() == "Grizzly Bears").expect("bears snapshot");
        assert_eq!(
            bears.power_toughness(),
            Some(cards::PowerToughness {
                power: 5,
                toughness: 5
            })
        );
        assert!(
            bears.gained_keywords().iter().any(|keyword| *keyword.id == "702.9/flying"),
            "Jump's flying is gained: {:?}",
            bears.gained_keywords()
        );
        assert_eq!(bears.lost_keywords(), Vec::new());
        assert_eq!(bears.current_type_line(), "Creature — Bear");
        assert_eq!(bears.colors(), vec![cards::Color::Green]);
        assert!(bears.is_creature());
    }

    #[test]
    fn a_creature_under_gravity_sphere_has_lost_flying() {
        use verdigris_rule_engine::BATTLEFIELD;
        use verdigris_rule_engine::testing::{GRAVITY_SPHERE, MockGame, P1, P2, WIND_DRAKE};

        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([WIND_DRAKE, GRAVITY_SPHERE]), P2]);
        let [_drake] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE).expect("drake");
        let [_sphere] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRAVITY_SPHERE).expect("sphere");
        game.play([p1.pass_priority()]).expect("static applies");
        let battlefield = from_zone(&mut game, p1, BATTLEFIELD, p1);
        let drake =
            battlefield.iter().find(|card| card.name() == "Wind Drake").expect("drake snapshot");
        assert!(
            drake.lost_keywords().iter().any(|keyword| *keyword.id == "702.9/flying"),
            "flying is lost under Gravity Sphere: {:?}",
            drake.lost_keywords()
        );
        assert!(drake.keywords_now().iter().all(|keyword| *keyword.id != "702.9/flying"));
        assert_eq!(drake.gained_keywords(), Vec::new());
    }

    #[test]
    fn a_hand_spell_reads_what_it_costs_now_with_thalia_and_affinity() {
        use verdigris_rule_engine::BATTLEFIELD;
        use verdigris_rule_engine::cards;
        use verdigris_rule_engine::testing::{
            FROGMITE, LIGHTNING_BOLT, MockGame, ORNITHOPTER, P1, P2, THALIA_GUARDIAN_OF_THRABEN,
        };

        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN]).hand([LIGHTNING_BOLT]),
            P2,
        ]);
        let [_thalia] = game
            .player(p1)
            .cards_in(BATTLEFIELD)
            .exactly::<1>(THALIA_GUARDIAN_OF_THRABEN)
            .expect("thalia");
        let [_bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT).expect("bolt");
        game.play([p1.pass_priority()]).expect("static applies");
        let hand = from_zone(&mut game, p1, HAND, p1);
        let bolt = hand.iter().find(|card| card.name() == "Lightning Bolt").expect("bolt snapshot");
        assert_eq!(
            bolt.cost_now,
            Some(vec![cards::ManaSymbol::Generic(1), cards::ManaSymbol::Red])
        );
        assert_eq!(bolt.mana_cost(), vec![cards::ManaSymbol::Red]);
        assert!(
            game.player(p1).cards_in(HAND).has(LIGHTNING_BOLT),
            "nothing was cast"
        );

        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([ORNITHOPTER, ORNITHOPTER]).hand([FROGMITE]),
            P2,
        ]);
        let [_a, _b] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ORNITHOPTER).expect("ornithopters");
        let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE).expect("frogmite");
        let _ = frogmite;
        game.play([p1.pass_priority()]).expect("static applies");
        let hand = from_zone(&mut game, p1, HAND, p1);
        let frogmite =
            hand.iter().find(|card| card.name() == "Frogmite").expect("frogmite snapshot");
        assert_eq!(frogmite.cost_now, Some(vec![cards::ManaSymbol::Generic(2)]));
        assert_eq!(frogmite.mana_cost(), vec![cards::ManaSymbol::Generic(4)]);
        assert!(
            game.player(p1).cards_in(HAND).has(FROGMITE),
            "nothing was cast"
        );
    }
}
