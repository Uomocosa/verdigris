use crate::rules;
use crate::zones;
use vocabulary::terms;

pub fn eval_stack_has_keyword(answers: &rules::Rules, keyword: terms::KeywordId) -> bool {
    answers.static_sources.iter().any(|(entity, _definition, in_zone)| {
        answers.zones.get(**in_zone).is_ok_and(|(_, zone, _)| *zone == zones::ZoneName::Stack)
            && answers
                .characteristics(entity, false)
                .keywords
                .iter()
                .any(|found| found.id == keyword)
    })
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::mana;
    use crate::testing::*;
    use vocabulary::keywords::split_second;

    use super::eval_stack_has_keyword;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([KROSAN_GRIP]).mana_pool(mana![2, G]),
            P2.battlefield([RULE_OF_LAW]),
        ]);
        let [grip] = game.player(p1).cards_in(HAND).exactly::<1>(KROSAN_GRIP)?;
        let [rule] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RULE_OF_LAW)?;
        game.read_rules(|answers, _legal| {
            assert!(!eval_stack_has_keyword(&answers.rules, split_second::ID));
        })
        .unwrap();
        game.play([p1.cast(grip).targeting(rule).pass_priority()])?;
        game.read_rules(|answers, _legal| {
            assert!(eval_stack_has_keyword(&answers.rules, split_second::ID));
        })
        .unwrap();
        Ok(())
    }
}
