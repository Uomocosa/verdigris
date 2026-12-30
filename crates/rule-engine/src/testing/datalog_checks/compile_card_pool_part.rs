use crate::datalog;
use crate::events;
use crate::testing;

pub fn compile_card_pool_part(part: usize, parts: usize) -> Result<(), String> {
    for card in testing::ALL_CARDS.iter().skip(part).step_by(parts) {
        let definition = (card.definition)();
        let back_text: &[magic_vocabulary::logic::Ability] =
            definition.back().map_or(&[], |face| &face.text);
        if definition
            .front()
            .text
            .iter()
            .chain(back_text)
            .any(magic_vocabulary::logic::Ability::has_unpayable_cost)
        {
            return Err(format!(
                "card {} carries a cost holding an unpayable part",
                card.name
            ));
        }
        let (mut game, _) = testing::MockGame::new([testing::P1.battlefield([*card]), testing::P2]);
        game.pass_priority().map_err(|error| error.to_string())?;
        game.read_rules(|answers, _legal| -> Result<(), String> {
            let sources: Vec<_> = answers.rules.entities.iter().map(|entity| entity.id()).collect();
            for source in sources {
                let modifications = answers.rules.mods(source);
                if modifications
                    .iter()
                    .any(magic_vocabulary::terms::Modification::has_unpayable_cost)
                {
                    return Err(format!(
                        "card {} carries a cost holding an unpayable part",
                        card.name
                    ));
                }
                datalog::Solver::compile_card::<events::Play>(
                    &answers.rules,
                    source,
                    &modifications,
                )
                .map_err(|error| format!("card {} Play: {error:?}", card.name))?;
                datalog::Solver::compile_card::<events::Cast>(
                    &answers.rules,
                    source,
                    &modifications,
                )
                .map_err(|error| format!("card {} Cast: {error:?}", card.name))?;
                datalog::Solver::compile_card::<events::Attack>(
                    &answers.rules,
                    source,
                    &modifications,
                )
                .map_err(|error| format!("card {} Attack: {error:?}", card.name))?;
                datalog::Solver::compile_card::<events::DeclareBlocker>(
                    &answers.rules,
                    source,
                    &modifications,
                )
                .map_err(|error| format!("card {} DeclareBlocker: {error:?}", card.name))?;
            }
            Ok(())
        })
        .ok_or_else(|| format!("card {}: read_rules gave no answers", card.name))??;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::compile_card_pool_part;
    use crate::testing;

    #[test]
    fn test_usage() {
        const PARTS: usize = 8;
        let visited: usize = (0..PARTS)
            .map(|part| testing::ALL_CARDS.iter().skip(part).step_by(PARTS).count())
            .sum();
        assert_eq!(
            visited,
            testing::ALL_CARDS.len(),
            "the parts visit every card exactly once"
        );
        assert_eq!(
            compile_card_pool_part(testing::ALL_CARDS.len(), PARTS),
            Ok(()),
            "a part past the end of ALL_CARDS has no cards to compile"
        );
    }
}
