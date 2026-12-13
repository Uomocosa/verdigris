use bevy::prelude::{Commands, Entity, Query, ResMut, Without};

use crate::cards;
use crate::effects;
use crate::legality;
use crate::rules;
use crate::stack;

type LockingInTheTotalCost<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static stack::UnpaidCost),
    (
        Without<stack::TotalCostLockedIn>,
        Without<stack::AbilityOnStack>,
    ),
>;

/// 601.2f The player determines the total cost of the spell. Usually this is just the mana cost.
/// Some spells have additional or alternative costs. Some effects may increase or reduce the cost
/// to pay, or may provide other alternative costs. Costs may include paying mana, tapping
/// permanents, sacrificing permanents, discarding cards, and so on. The total cost is the mana
/// cost or alternative cost (as determined in rule 601.2b), plus all additional costs and cost
/// increases, and minus all cost reductions. If multiple cost reductions apply, the player may
/// apply them in any order. If the mana component of the total cost is reduced to nothing by cost
/// reduction effects, it is considered to be {0}. It can’t be reduced to less than {0}. Once the
/// total cost is determined, any effects that directly affect the total cost are applied. Then the
/// resulting total cost becomes “locked in.” If effects would change the total cost after this
/// time, they have no effect.
///
/// # Notes
///
/// The base cost a spell carries into this step is the printed mana cost, or the alternative cost
/// where one was chosen (601.2c), so an alternative cost is the base the increases and reductions
/// below apply to (118.9d: “If an alternative cost is being paid to cast a spell, any additional
/// costs, cost increases, and cost reductions that affect that spell are applied to that
/// alternative cost.”). Increases are added before reductions are subtracted, as the sentence
/// orders them. Reductions are applied in the order Datalog answers them: under 118.7a-d every
/// order gives the same total, so the player’s choice of order (601.2f: “the player may apply them
/// in any order”) cannot change what must be paid.
///
/// Locking in is a marker component on the stack object, never a recomputation: once
/// `stack::TotalCostLockedIn` is present this rule never touches the spell again, which is
/// 601.2f’s “If effects would change the total cost after this time, they have no effect.” The
/// marker cannot outlive the cast it locked: a stack entity is spawned fresh for every zone
/// change (`zones::move_object`), payment rejects a spell by moving it to a new entity, and a
/// paid spell keeps no `UnpaidCost`, so no later cast of the same card ever sees the marker.
///
/// When Datalog cannot translate a cost change, the error is pushed to
/// `legality::LegalityFailure`, traced at `verdigris::datalog::fallback`, and the base cost is
/// locked in unchanged; the gap is a translation gap, not a silent drop.
///
/// Activated abilities are not locked in here although 602.2b makes the steps of 601.2b-i apply to
/// activating an ability: the Datalog cost-change compiler compiles only changes aimed at casting
/// a spell, so it does not yet answer “which changes apply to this ability object, and how many
/// times”, and no card changes an activation cost yet. A cost pattern may now name activating
/// (`activate()`, 602.2b) as data, but this rule still applies cost changes only to casting.
/// A pattern narrowed by origin zone (`cast().from(..)`, 601.2a) is `Untranslatable` to Datalog
/// (no cast-origin fact yet): the base cost locks in and the failure is recorded, while the
/// Rust path (`Rules::changes`) already evaluates the origin zone.
pub fn r601_2f_total_cost(
    mut commands: Commands,
    mut failure: ResMut<legality::LegalityFailure>,
    answers: rules::Rules,
    objects: LockingInTheTotalCost<'_, '_>,
) {
    for (spell, unpaid) in objects.iter() {
        let base = unpaid.mana;
        let mut total = base;
        let mut increases: Vec<cards::Cost> = Vec::new();
        let mut reductions: Vec<cards::Cost> = Vec::new();
        match legality::DatalogLegality::cost_changes(&answers, spell) {
            Ok(changes) => {
                let mut every_answer_read_back = true;
                for (source, ordinal, times) in changes {
                    let entries = answers
                        .definitions
                        .get(source)
                        .map(legality::DatalogLegality::ordered_cost_changes);
                    let change = entries.ok().and_then(|entries| {
                        entries.get(ordinal).and_then(|entry| match entry {
                            effects::Modification::Continuous(continuous) => {
                                match &continuous.modification {
                                    effects::Modification::Rule(rule) => Some(rule.change.clone()),
                                    _ => None,
                                }
                            }
                            effects::Modification::Rule(rule) => Some(rule.change.clone()),
                            _ => None,
                        })
                    });
                    let Some(change) = change else {
                        bevy::log::trace!(
                            target: "verdigris::datalog::fallback",
                            ?spell,
                            ?source,
                            ordinal,
                            times,
                            "cost change answer cannot be read back from its source definition; locking in the base cost"
                        );
                        every_answer_read_back = false;
                        break;
                    };
                    match change {
                        rules::Change::CostIncrease { amount } => {
                            increases.push(amount.mana.times(times));
                        }
                        rules::Change::CostReduction { amount } => {
                            reductions.push(amount.mana.times(times));
                        }
                        _ => {}
                    }
                }
                if every_answer_read_back {
                    total =
                        legality::DatalogLegality::total_mana_cost(base, &increases, &reductions);
                }
            }
            Err(error) => {
                bevy::log::trace!(
                    target: "verdigris::datalog::fallback",
                    ?spell,
                    ?error,
                    "cost changes are untranslatable; locking in the base cost"
                );
                failure.push(error);
            }
        }
        bevy::log::trace!(
            target: "verdigris::601.2f",
            ?spell,
            ?base,
            ?total,
            increases = increases.len(),
            reductions = reductions.len(),
            "total cost locked in"
        );
        commands.entity(spell).insert((
            stack::UnpaidCost {
                mana: total,
                ..*unpaid
            },
            stack::TotalCostLockedIn,
        ));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn noncreature_spells_cost_one_more_with_thalia() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2,
        ]);
        let [_thalia] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THALIA_GUARDIAN_OF_THRABEN)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let err = game.play([p1.cast(bolt).targeting(p2)]).unwrap_err();
        let [bolt_back] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: bolt_back.into()
            })
        );
        assert_eq!(game.mana_pool(p1), mana![R]);
        assert!(game.player(p1).cards_in(BATTLEFIELD).has(THALIA_GUARDIAN_OF_THRABEN));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN])
                .hand([LIGHTNING_BOLT])
                .mana_pool(mana![1, R]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 17);
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);

        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN])
                .hand([GRIZZLY_BEARS])
                .mana_pool(mana![1, G]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears)])?;
        assert!(game.stack().has(GRIZZLY_BEARS));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn frogmite_costs_two_less_for_two_artifacts() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([ORNITHOPTER, ORNITHOPTER]).hand([FROGMITE]).mana_pool(mana![2]),
            P2,
        ]);
        let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
        game.play([p1.cast(frogmite)])?;
        assert!(game.stack().has(FROGMITE));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);

        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([ORNITHOPTER, ORNITHOPTER]).hand([FROGMITE]).mana_pool(mana![1]),
            P2,
        ]);
        let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
        let err = game.play([p1.cast(frogmite)]).unwrap_err();
        let [frogmite_back] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: frogmite_back.into()
            })
        );
        assert_eq!(game.mana_pool(p1), mana![1]);
        Ok(())
    }
}
