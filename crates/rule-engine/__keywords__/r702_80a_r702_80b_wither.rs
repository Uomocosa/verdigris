use crate::DAMAGE_MARKED;
use crate::MINUS_ONE_MINUS_ONE;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;

/// 702.80a Wither is a static ability. Damage dealt to a creature by a source with wither isn’t
/// marked on that creature. Rather, it causes that source’s controller to put that many -1/-1
/// counters on that creature. See rule 120.3.
///
/// 702.80b If an object changes zones before an effect causes it to deal damage, its last known
/// information is used to determine whether it had wither.
///
/// # Restates
///
/// 120.3d Damage dealt to a creature by a source with wither and/or infect causes that source’s
/// controller to put that many -1/-1 counters on that creature.
#[must_use]
pub fn r702_80a_r702_80b_wither() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.80/wither");

fn abilities() -> Vec<effects::Modification> {
    vec![effects::Modification::Rule(rules::RuleChange {
        target: rules::Target::Result(DAMAGE_MARKED),
        change: rules::Change::Instead {
            holder: events::DealDamage::SOURCE.into(),
            when: rules::Condition::True,
            then: rules::Then::Events(vec![rules::EventTemplate::PutCounters {
                who: events::DealDamage::RECIPIENT.into(),
                kind: MINUS_ONE_MINUS_ONE,
                amount: rules::Amount::FromArg(events::DealDamage::AMOUNT),
            }]),
        },
    })]
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::MINUS_ONE_MINUS_ONE;
    use crate::counters;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_80a_r702_80b_wither().id, super::ID);
        assert_eq!(
            super::r702_80a_r702_80b_wither().abilities(),
            super::abilities()
        );
    }

    #[test]
    fn wither_damage_puts_minus_one_minus_one_counters_instead_of_marking_damage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SICKLE_RIPPER]),
            P2.battlefield([GIANT_SPIDER]),
        ]);
        let [ripper] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SICKLE_RIPPER)?;
        let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([ripper]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(spider, ripper)])])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        let mut expected = counters::Counters::default();
        expected.add(MINUS_ONE_MINUS_ONE, 2);
        assert_eq!(game.get::<counters::Counters>(spider), Some(expected));
        assert_eq!(game.pt(spider), Some(crate::pt!(0, 2)));
        assert_eq!(game.damage(spider), 0);
        Ok(())
    }
}
