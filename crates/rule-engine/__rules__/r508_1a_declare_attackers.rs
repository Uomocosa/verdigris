use std::collections::BTreeSet;

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, With};

use crate::Attempt;
use crate::Game;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::declarations;
use crate::events;
use crate::keywords;
use crate::players;
use crate::rules;
use vocabulary::terms;

/// 508.1a The active player chooses which creatures that they control, if any, will attack. The
/// chosen creatures must be untapped, they can’t also be battles, and each one must either have
/// haste or have been controlled by the active player continuously since the turn began.
///
/// # See also
///
/// 508.1b If the defending player controls any planeswalkers, is the protector of any battles, or
/// the game allows the active player to attack multiple other players, the active player announces
/// which player, planeswalker, or battle each of the chosen creatures is attacking.
///
/// 802.2. As the combat phase starts, the attacking player doesn’t choose an opponent to become the
/// defending player. Instead, all the attacking player’s opponents are defending players during the
/// combat phase.
///
/// 802.3. As the attacking player declares each attacking creature, they choose a defending player,
/// a planeswalker controlled by a defending player, or a battle protected by a defending player for
/// it to attack. See rule 508, “Declare Attackers Step.”
///
/// 508.1d The active player checks each creature they control to see whether it’s affected by any
/// requirements (effects that say a creature attacks if able, or that it attacks if some condition
/// is met). If the number of requirements that are being obeyed is fewer than the maximum possible
/// number of requirements that could be obeyed without disobeying any restrictions, the declaration
/// of attackers is illegal. If a creature can’t attack unless a player pays a cost, that player is
/// not required to pay that cost, even if attacking with that creature would increase the number of
/// requirements being obeyed. If a requirement that says a creature attacks if able during a
/// certain turn refers to a turn with multiple combat phases, the creature attacks if able during
/// each declare attackers step in that turn.
///
/// 702.10b If a creature has haste, it can attack even if it hasn’t been controlled by its
/// controller continuously since their most recent turn began. (See rule 302.6.)
///
/// 508.1e If any of the chosen creatures have banding or a “bands with other” ability, the
/// active player announces which creatures, if any, are banded with which. (See rule 702.22,
/// “Banding.”)
///
/// 702.22c As a player declares attackers, they may declare that one or more attacking
/// creatures with banding and up to one attacking creature without banding (even if it has
/// “bands with other”) are all in a “band.” They may also declare that one or more attacking
/// [quality] creatures with “bands with other [quality]” and any number of other attacking
/// [quality] creatures are all in a band. A player may declare as many attacking bands as
/// they want, but each creature may be a member of only one of them. (Defending players can’t
/// declare bands but may use banding in a different way; see rule 702.22j.)
///
/// 702.22d All creatures in an attacking band must attack the same player, planeswalker, or
/// battle.
///
/// # Notes
///
/// The announcement (508.1e) is recorded as a `cards::Band` on each member by `announce_bands`
/// below; its composition is refused by `validate_attackers_in_bands` with `Why::NotMatching`
/// (a declaration rule, not an event restriction). “Bands with other [quality]” bands
/// (702.22c second sentence) are not covered — no test card has one (grep `bands with other`
/// in `crates/vocabulary/src/testing/cards/` finds none) — and 702.22d holds trivially while
/// every attacker attacks the one defending player.
///
/// 508.1c The active player checks each creature they control to see whether it’s affected by
/// any restrictions (effects that say a creature can’t attack, or that it can’t attack unless
/// some condition is met). If any restrictions are being disobeyed, the declaration of
/// attackers is illegal.
///
/// 302.6. A creature’s activated ability with the tap symbol or the untap symbol in its activation
/// cost can’t be activated unless the creature has been under its controller’s control continuously
/// since their most recent turn began. A creature can’t attack unless it has been under its
/// controller’s control continuously since their most recent turn began. This rule is informally
/// called the “summoning sickness” rule.
///
/// # Notes
///
/// 506.2. During the combat phase, the active player is the attacking player; creatures that player
/// controls may attack. During the combat phase of a two-player game, the nonactive player is the
/// defending player; that player, planeswalkers they control, and battles they protect may be
/// attacked.
///
/// The announced `Attack` names the defending player in `player` at every stage (508.1b, 508.3a).
/// The 506.2 active player is the attacker's controller, so the 508.1a control restriction derives
/// it from game state instead of carrying the declaring player on the event. Engine support stops
/// at one defending player per combat (506.2, 507.1): 802.2/802.3 multiple defending players and
/// planeswalker/battle attack targets are not modelled, so every chosen creature attacks the
/// `players::DefendingPlayer` marker. Rule 506.3 ("Only a creature can attack or block. Only a
/// player, a planeswalker, or a battle can be attacked.") is enforced only for player attacks.
///
/// 508.1g If there are any optional costs to attack with the chosen creatures (expressed as
/// costs a player may pay “as” a creature attacks), the active player chooses which, if any,
/// they will pay.
///
/// Enlist (702.154a) is such an optional cost: `ask_enlist_costs` asks it at declaration time
/// for each declared attacker with enlist, and `pay_enlist_costs` taps the chosen creature and
/// applies the linked triggered ability's +X/+0 (“When you do, this creature gets +X/+0 until
/// end of turn”, 607.2h). The asks are written in the declaration frame and answered the next
/// frame, while priority is suspended for the open choice, so the cost is paid before any
/// player receives priority or an attack trigger resolves — but after the `Attack` attempts
/// of this rule are written, not locked in before them (508.1h), and enlist attackers are
/// already attacking when the pump lands. Each instance of enlist on one creature asks on its own
/// (702.154d), and so does each enlist attacker; the asks are queued and shown one at a time,
/// unless `AskQueue::shared_question` joins them into one question (they offer nothing in common).
/// `pay_enlist_costs` taps an enlisted creature only while it is untapped (701.26a), so a creature
/// tapped for one ask gives no bonus to another (702.154c).
///
/// # Notes
///
/// The candidate sets are read at declaration time (508.1g), so a later ask still lists the
/// creature that an earlier ask tapped. It is refused at payment, not removed from the list.
pub fn r508_1a_declare_attackers() -> ScheduleConfigs<ScheduleSystem> {
    (
        declare_attackers,
        ask_enlist_costs,
        pay_enlist_costs,
        announce_bands,
    )
        .chain()
}

fn validate_declaration(
    answers: &datalog::Answers,
    game: &Game,
    player: players::PlayerId,
    attackers: &[Entity],
    bands: &[Vec<Entity>],
) -> Result<(), Vec<actions::DeclarationWhy>> {
    if bands.is_empty() {
        declarations::Declarations::validate_attackers(answers, game, player, attackers)
    } else {
        declarations::Declarations::validate_attackers_in_bands(
            answers, game, player, attackers, bands,
        )
    }
}

fn announce_bands(
    mut actions: MessageReader<actions::PlayerAction>,
    mut commands: Commands,
    game: Game,
    answers: datalog::Answers,
) {
    for action in actions.read() {
        let Some((attackers, bands)) = action.action.declared_attackers() else {
            continue;
        };
        if bands.is_empty()
            || validate_declaration(&answers, &game, action.player, attackers, bands).is_err()
        {
            continue;
        }
        for band in bands {
            let Some(band) = cards::Band::from_members(band.iter().copied().collect()) else {
                continue;
            };
            bevy::log::trace!(target: "verdigris::702.22c", members = ?band.members(), "band announced");
            for member in band.members() {
                commands.entity(member).insert(band.clone());
            }
        }
    }
}

const ENLIST_CHOICE: actions::ChoiceId = actions::ChoiceId("702.154a/enlist");
const ENLIST_CAUSE: terms::EventId = terms::EventId("702.154a/enlist");

fn declare_attackers(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut declared: MessageWriter<Attempt<events::Attack>>,
    game: Game,
    answers: datalog::Answers,
    defending: Query<Entity, With<players::DefendingPlayer>>,
) {
    for action in actions.read() {
        let Some((attackers, bands)) = action.action.declared_attackers() else {
            continue;
        };
        if let Err(why) = validate_declaration(&answers, &game, action.player, attackers, bands) {
            rejected.write(actions::Rejected::CannotAttack {
                attackers: attackers.to_vec(),
                why,
            });
            continue;
        }
        let Some(defending) = defending.iter().next() else {
            rejected.write(actions::Rejected::CannotAttack {
                attackers: attackers.to_vec(),
                why: vec![actions::DeclarationWhy {
                    creature: None,
                    why: rules::Why::WrongTiming,
                }],
            });
            continue;
        };
        for attacker in attackers {
            declared.write(Attempt(events::Attack {
                attacker: *attacker,
                player: players::PlayerId(defending),
            }));
        }
    }
}

type Bodies<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static cards::Controller,
        Option<&'static cards::Tapped>,
        Option<&'static cards::SummoningSick>,
    ),
    With<cards::CardDefinition>,
>;

fn ask_enlist_costs(
    mut actions: MessageReader<actions::PlayerAction>,
    mut asks: MessageWriter<actions::Ask>,
    game: Game,
    answers: datalog::Answers,
    creatures: Bodies<'_, '_>,
) {
    for action in actions.read() {
        let Some((attackers, bands)) = action.action.declared_attackers() else {
            continue;
        };
        if validate_declaration(&answers, &game, action.player, attackers, bands).is_err() {
            continue;
        }
        let enlist_instances: Vec<Entity> = attackers
            .iter()
            .copied()
            .flat_map(|attacker| {
                let instances = answers
                    .rules
                    .characteristics(attacker, false)
                    .keywords
                    .iter()
                    .filter(|keyword| **keyword == keywords::enlist())
                    .count();
                std::iter::repeat_n(attacker, instances)
            })
            .collect();
        for attacker in enlist_instances {
            let candidates: BTreeSet<Entity> = creatures
                .iter()
                .filter(|(creature, controller, tapped, sick)| {
                    **controller == cards::Controller(action.player)
                        && answers
                            .rules
                            .characteristics(*creature, false)
                            .types
                            .contains(&cards::CardType::Creature)
                        && tapped.is_none()
                        && !attackers.contains(creature)
                        && (sick.is_none()
                            || answers
                                .rules
                                .characteristics(*creature, false)
                                .keywords
                                .contains(&keywords::haste()))
                })
                .map(|(creature, ..)| creature)
                .collect();
            if candidates.is_empty() {
                continue;
            }
            asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
                id: ENLIST_CHOICE,
                player: action.player,
                source: Some(attacker),
                among: actions::Candidates::Fixed(candidates),
                count: actions::Count::up_to(1),
                ordered: false,
            })));
        }
    }
}

fn pay_enlist_costs(
    mut answered: MessageReader<actions::Answered>,
    mut taps: MessageWriter<Attempt<events::Tap>>,
    mut pumps: MessageWriter<Attempt<events::ModifyPowerToughness>>,
    answers: datalog::Answers,
    tapped: Query<(), With<cards::Tapped>>,
) {
    let mut paid_this_run: BTreeSet<Entity> = BTreeSet::new();
    for answer in answered.read() {
        let actions::Choice::Pick(choice) = &answer.choice else {
            continue;
        };
        if choice.id != ENLIST_CHOICE {
            continue;
        }
        let Some(attacker) = choice.source else {
            continue;
        };
        let actions::Action::Choose(chosen) = &answer.answer else {
            continue;
        };
        let [enlisted] = chosen.as_slice() else {
            continue;
        };
        if tapped.get(*enlisted).is_ok() || !paid_this_run.insert(*enlisted) {
            continue;
        }
        let Some(power) =
            answers.rules.characteristics(*enlisted, false).power_toughness.map(|pt| pt.power)
        else {
            continue;
        };
        taps.write(Attempt(events::Tap {
            permanent: *enlisted,
            cause: ENLIST_CAUSE,
        }));
        pumps.write(Attempt(events::ModifyPowerToughness {
            target: attacker,
            power,
            toughness: 0,
            duration: terms::Duration::UntilEndOfTurn,
            cause: ENLIST_CAUSE,
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::datalog;
    use crate::events;
    use crate::keywords;
    use crate::prelude::*;
    use crate::restrictions;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;

    const BENALISH_FAITHBONDER: Card = Card {
        name: TestCardName("Benalish Faithbonder"),
        definition: || {
            cards::creature("Benalish Faithbonder", cost![1, W], pt!(1, 3))
                .keyword(vigilance())
                .keyword(enlist())
        },
    };
    const ENLISTS_TWICE_FAITHBONDER: Card = Card {
        name: TestCardName("Benalish Faithbonder"),
        definition: || {
            cards::creature("Benalish Faithbonder", cost![1, W], pt!(1, 3))
                .keyword(vigilance())
                .keyword(enlist())
                .keyword(enlist())
        },
    };
    const HILL_GIANT: Card = Card {
        name: TestCardName("Hill Giant"),
        definition: || cards::creature("Hill Giant", cost![3, R], pt!(3, 3)),
    };

    #[test]
    fn a_creature_controlled_by_the_opponent_cannot_attack() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        game.act(p1, actions::Action::DeclareAttackers(vec![bears.into()]))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![bears.into()],
                why: vec![
                    actions::DeclarationWhy {
                        creature: Some(bears.into()),
                        why: rules::Why::NotYours,
                    },
                    actions::DeclarationWhy {
                        creature: Some(bears.into()),
                        why: rules::Why::Restriction(events::attack::NOT_CONTROLLED),
                    },
                ],
            })
        );
        assert!(!game.is_attacking(bears));

        game.read_rules(|answers, _legal| {
            let event = events::Attack {
                attacker: *bears,
                player: p2.id,
            };
            let restriction = restrictions::r508_1a_declare_attackers::r508_1a_declare_attackers()
                .into_iter()
                .find(|restriction| restriction.id == events::attack::NOT_CONTROLLED)
                .unwrap();
            assert!(
                !answers.rules.eval(&restriction.condition.bind(&event), &event, None),
                "508.1a: the active player cannot declare an attacker they do not control"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn a_noncreature_permanent_cannot_attack() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TUNDRA]), P2]);
        let [tundra] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        game.act(p1, actions::Action::DeclareAttackers(vec![tundra.into()]))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![tundra.into()],
                why: vec![
                    actions::DeclarationWhy {
                        creature: Some(tundra.into()),
                        why: rules::Why::NotYours,
                    },
                    actions::DeclarationWhy {
                        creature: Some(tundra.into()),
                        why: rules::Why::Restriction(events::attack::NOT_A_CREATURE),
                    },
                ],
            })
        );
        assert!(!game.is_attacking(tundra));
        Ok(())
    }

    #[test]
    fn a_tapped_creature_cannot_be_declared_as_an_attacker() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;
        game.assert_legal_actions_agree()?;

        game.act(p1, actions::Action::DeclareAttackers(vec![bears.into()]))?;

        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(legal.attackers.contains(&(
            bears.into(),
            rules::Legality::Illegal(vec![rules::Why::Restriction(events::attack::TAPPED)])
        )));
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![bears.into()],
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Restriction(events::attack::TAPPED),
                }],
            })
        );
        assert!(!game.is_attacking(bears));
        Ok(())
    }

    #[test]
    fn a_creature_that_entered_this_turn_cannot_attack() -> TestResult {
        use crate::HAND;
        use crate::mana;

        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([WALKING_CORPSE]).mana_pool(mana![1, B]), P2]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;
        let [corpse_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        game.act(
            p1,
            actions::Action::DeclareAttackers(vec![corpse_on_battlefield.into()]),
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![corpse_on_battlefield.into()],
                why: vec![actions::DeclarationWhy {
                    creature: Some(corpse_on_battlefield.into()),
                    why: rules::Why::Restriction(events::attack::SUMMONING_SICK),
                }],
            })
        );
        assert!(!game.is_attacking(corpse_on_battlefield));
        Ok(())
    }

    #[test]
    fn a_creature_with_defender_cannot_be_declared_as_an_attacker() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WALL_OF_STONE, MOGG_FLUNKIES, GRIZZLY_BEARS]),
            P2,
        ]);
        let [wall] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALL_OF_STONE)?;
        let [flunkies] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOGG_FLUNKIES)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        game.act(p1, actions::Action::DeclareAttackers(vec![wall.into()]))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![wall.into()],
                why: vec![actions::DeclarationWhy {
                    creature: Some(wall.into()),
                    why: rules::Why::Restriction(keywords::defender::CANT_ATTACK),
                }],
            })
        );
        assert!(!game.is_attacking(wall));

        game.act(p1, actions::Action::DeclareAttackers(vec![flunkies.into()]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![flunkies.into()],
                why: vec![actions::DeclarationWhy {
                    creature: None,
                    why: rules::Why::Restriction(
                        MOGG_FLUNKIES.restriction::<events::DeclareAttackers>().unwrap(),
                    ),
                }],
            })
        );
        assert!(!game.is_attacking(flunkies));

        game.play([p1.declare_attackers([flunkies, bears])])?;
        assert!(game.is_attacking(flunkies));
        assert!(game.is_attacking(bears));
        Ok(())
    }

    #[test]
    fn a_creature_with_haste_can_attack_the_turn_it_entered() -> TestResult {
        use crate::HAND;
        use crate::mana;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([RAGING_GOBLIN, WALKING_CORPSE]).mana_pool(mana![1, R, B]),
            P2,
        ]);
        let [goblin] = game.player(p1).cards_in(HAND).exactly::<1>(RAGING_GOBLIN)?;
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;
        game.play([p1.cast(goblin).pass_priority(), p2.pass_priority()])?;
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        let [goblin_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RAGING_GOBLIN)?;
        let [corpse_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
        game.act(
            p1,
            actions::Action::DeclareAttackers(vec![
                goblin_on_battlefield.into(),
                corpse_on_battlefield.into(),
            ]),
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![goblin_on_battlefield.into(), corpse_on_battlefield.into()],
                why: vec![actions::DeclarationWhy {
                    creature: Some(corpse_on_battlefield.into()),
                    why: rules::Why::Restriction(events::attack::SUMMONING_SICK),
                }],
            })
        );
        assert!(!game.is_attacking(goblin_on_battlefield));
        assert!(!game.is_attacking(corpse_on_battlefield));

        game.act(
            p1,
            actions::Action::DeclareAttackers(vec![goblin_on_battlefield.into()]),
        )?;

        assert!(game.moved(goblin).to(BATTLEFIELD).of(p1));
        assert!(game.is_attacking(goblin_on_battlefield));
        assert!(!game.is_attacking(corpse_on_battlefield));
        assert_eq!(game.rejection_count(), 1);
        Ok(())
    }

    #[test]
    fn a_creature_that_must_attack_cannot_be_left_out_of_the_declaration() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([MASTER_OF_THE_FEAST, GRIZZLY_BEARS]), P2]);
        let [feast] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MASTER_OF_THE_FEAST)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        game.read_rules(|_answers, legal| {
            assert!(legal.attackers.contains(&(bears.into(), rules::Legality::Legal)));
        })
        .unwrap();

        game.act(p1, actions::Action::DeclareAttackers(vec![]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![],
                why: vec![actions::DeclarationWhy {
                    creature: Some(feast.into()),
                    why: rules::Why::Required,
                }],
            })
        );
        assert!(!game.is_attacking(feast));

        game.act(p1, actions::Action::DeclareAttackers(vec![bears.into()]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![bears.into()],
                why: vec![actions::DeclarationWhy {
                    creature: Some(feast.into()),
                    why: rules::Why::Required,
                }],
            })
        );
        assert!(!game.is_attacking(bears));

        game.play([p1.declare_attackers([feast, bears])])?;
        assert!(game.is_attacking(feast));
        assert!(game.is_attacking(bears));
        Ok(())
    }

    #[test]
    fn a_static_haste_grant_allows_attacking_the_turn_it_entered() -> TestResult {
        use crate::HAND;
        use crate::mana;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_HASTY_BANNER]).hand([WALKING_CORPSE]).mana_pool(mana![1, B]),
            P2,
        ]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        let [corpse_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
        game.act(
            p1,
            actions::Action::DeclareAttackers(vec![corpse_on_battlefield.into()]),
        )?;

        assert!(game.moved(corpse).to(BATTLEFIELD).of(p1));
        assert!(game.is_attacking(corpse_on_battlefield));
        assert_eq!(game.last_rejection(), None);
        Ok(())
    }

    #[test]
    fn a_static_defender_loss_allows_attacking() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WALL_OF_STONE]),
            P2.battlefield([TEST_WALL_OF_DREAD]),
        ]);
        let [wall] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALL_OF_STONE)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([wall]),
        ])?;

        assert!(game.is_attacking(wall));
        Ok(())
    }

    #[test]
    fn a_static_attack_as_though_it_had_haste_allows_a_new_creature_to_attack() -> TestResult {
        use bevy::ecs::system::RunSystemOnce;

        use crate::HAND;
        use crate::keywords;
        use crate::mana;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_BATTLE_FERVOR]).hand([WALKING_CORPSE]).mana_pool(mana![1, B]),
            P2,
        ]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        let [corpse_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
        game.act(
            p1,
            actions::Action::DeclareAttackers(vec![corpse_on_battlefield.into()]),
        )?;

        assert!(game.moved(corpse).to(BATTLEFIELD).of(p1));
        assert!(game.is_attacking(corpse_on_battlefield));
        assert_eq!(game.last_rejection(), None);
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                assert!(
                    !answers
                        .rules
                        .characteristics(corpse_on_battlefield.into(), false)
                        .keywords
                        .contains(&keywords::haste())
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_static_must_attack_grant_forces_an_attack() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([TEST_WAR_DRUMS, GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        game.act(p1, actions::Action::DeclareAttackers(vec![]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![],
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Required,
                }],
            })
        );
        assert!(!game.is_attacking(bears));

        game.play([p1.declare_attackers([bears])])?;
        assert!(game.is_attacking(bears));
        Ok(())
    }

    #[test]
    fn a_static_must_attack_rule_answer_forces_an_attack() -> TestResult {
        use bevy::ecs::system::RunSystemOnce;

        use crate::rules;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([TEST_CALL_TO_ARMS]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        game.act(p1, actions::Action::DeclareAttackers(vec![]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![],
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears.into()),
                    why: rules::Why::Required,
                }],
            })
        );
        assert!(!game.is_attacking(bears));

        game.play([p1.declare_attackers([bears])])?;
        assert!(game.is_attacking(bears));
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                assert!(answers.rules.required::<events::Attack>(bears.into()));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_creature_that_waives_untapped_can_attack_while_tapped() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield_tapped([TEST_RESTLESS_WATCHER]), P2]);
        let [watcher] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_RESTLESS_WATCHER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([watcher]),
        ])?;

        assert!(game.is_attacking(watcher));
        Ok(())
    }

    #[test]
    fn a_creature_that_waives_defender_can_attack() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TEST_EAGER_WALL]), P2]);
        let [wall] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_EAGER_WALL)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([wall]),
        ])?;

        assert!(game.is_attacking(wall));
        Ok(())
    }

    #[test]
    fn enlist_taps_a_non_attacking_creature_and_adds_its_power_until_end_of_turn() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ENLISTS_TWICE_FAITHBONDER, GRIZZLY_BEARS, HILL_GIANT]),
            P2,
        ]);
        let [faithbonder] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ENLISTS_TWICE_FAITHBONDER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [giant] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HILL_GIANT)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([faithbonder]),
        ])?;
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.act(p1, actions::Action::Choose(vec![giant.into()]))?;
        assert!(
            game.is_attacking(faithbonder),
            "702.154a: the enlisting creature attacks"
        );
        assert!(
            game.is_tapped(bears),
            "702.154a: the first enlisted creature is tapped as the cost"
        );
        assert!(
            game.is_tapped(giant),
            "702.154d: the second instance of enlist asks and taps its own creature"
        );
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.life(p2),
            14,
            "702.154d: +2/+0 from the Grizzly Bears and +3/+0 from the Hill Giant until end of turn \
             (1 base + 2 + 3)"
        );
        Ok(())
    }

    #[test]
    fn enlist_each_attacker_asks_for_its_own_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([
                BENALISH_FAITHBONDER,
                BENALISH_FAITHBONDER,
                GRIZZLY_BEARS,
                HILL_GIANT,
            ]),
            P2,
        ]);
        let [first, second] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(BENALISH_FAITHBONDER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [giant] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HILL_GIANT)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([first, second]),
        ])?;
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.act(p1, actions::Action::Choose(vec![giant.into()]))?;
        assert_eq!(
            game.last_rejection(),
            None,
            "702.154a: the second attacker's ask is answered"
        );
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.life(p2),
            13,
            "702.154a: each attacker gets its own creature's power: 1+2 and 1+3 (life 20 - 7)"
        );
        Ok(())
    }

    #[test]
    fn enlist_a_creature_tapped_for_one_attacker_gives_no_bonus_to_the_next() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BENALISH_FAITHBONDER, BENALISH_FAITHBONDER, GRIZZLY_BEARS]),
            P2,
        ]);
        let [first, second] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(BENALISH_FAITHBONDER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([first, second]),
        ])?;
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        assert_eq!(
            game.last_rejection(),
            None,
            "702.154c: the same creature is accepted"
        );
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.life(p2),
            16,
            "701.26a: a creature tapped for one enlist gives no bonus to the next (life 20 - 3 - 1)"
        );
        Ok(())
    }

    #[test]
    fn silent_arbiter_limits_the_whole_declaration_to_one_attacker() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
            P2.battlefield([TEST_SILENT_ARBITER]),
        ]);
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        game.act(
            p1,
            actions::Action::DeclareAttackers(vec![bears_1.into(), bears_2.into()]),
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![bears_1.into(), bears_2.into()],
                why: vec![actions::DeclarationWhy {
                    creature: None,
                    why: rules::Why::Restriction(
                        TEST_SILENT_ARBITER.restriction::<events::DeclareAttackers>().unwrap(),
                    ),
                }],
            })
        );
        assert!(!game.is_attacking(bears_1));
        assert!(!game.is_attacking(bears_2));

        game.play([p1.declare_attackers([bears_1])])?;
        assert!(game.is_attacking(bears_1));
        assert!(!game.is_attacking(bears_2));
        Ok(())
    }

    #[test]
    fn a_band_without_a_legal_composition_is_refused() -> TestResult {
        const BENALISH_HERO: Card = Card::from_reference(vocabulary::testing::BENALISH_HERO);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BENALISH_HERO, GRIZZLY_BEARS, GRIZZLY_BEARS]),
            P2,
        ]);
        let [hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BENALISH_HERO)?;
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        game.act(
            p1,
            actions::Action::DeclareAttackersInBands {
                attackers: vec![hero.into(), bears_1.into(), bears_2.into()],
                bands: vec![vec![hero.into(), bears_1.into(), bears_2.into()]],
            },
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![hero.into(), bears_1.into(), bears_2.into()],
                why: vec![actions::DeclarationWhy {
                    creature: Some(bears_2.into()),
                    why: rules::Why::NotMatching,
                }],
            }),
            "702.22c: a band holds at most one creature without banding"
        );
        assert!(!game.is_attacking(hero));
        assert!(!game.is_attacking(bears_1));
        assert!(!game.is_attacking(bears_2));

        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]), P2]);
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        game.act(
            p1,
            actions::Action::DeclareAttackersInBands {
                attackers: vec![bears_1.into(), bears_2.into()],
                bands: vec![vec![bears_1.into(), bears_2.into()]],
            },
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![bears_1.into(), bears_2.into()],
                why: vec![
                    actions::DeclarationWhy {
                        creature: Some(bears_1.into()),
                        why: rules::Why::NotMatching,
                    },
                    actions::DeclarationWhy {
                        creature: Some(bears_2.into()),
                        why: rules::Why::NotMatching,
                    },
                ],
            }),
            "702.22c: a band needs at least one creature with banding"
        );
        assert!(!game.is_attacking(bears_1));
        assert!(!game.is_attacking(bears_2));
        Ok(())
    }
}
