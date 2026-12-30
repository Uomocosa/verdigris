macro_rules! keyword_translation_tests {
    ($name:ident => $sample:expr $(, $($rest:tt)*)?) => {
        #[test]
        fn $name() -> Result<(), crate::datalog::TranslationError> {
            let probe = magic_vocabulary::card_text::cards::creature(
                "Keyword Probe",
                magic_vocabulary::logic::Mana::default(),
                magic_vocabulary::terms::PowerToughness {
                    power: 1,
                    toughness: 1,
                },
            )
            .keyword($sample);
            let (mut game, [_p1, _p2]) = crate::testing::MockGame::new([
                crate::testing::P1.battlefield([probe]),
                crate::testing::P2,
            ]);
            game.pass_priority().unwrap();
            game.read_rules(|answers, _legal| {
                let sources: Vec<_> =
                    answers.rules.entities.iter().map(|entity| entity.id()).collect();
                for source in sources {
                    let modifications = answers.rules.mods(source);
                    for modification in &modifications {
                        assert!(
                            !modification.has_unpayable_cost(),
                            "keyword sample {} carries a cost holding an unpayable part",
                            stringify!($name)
                        );
                    }
                    crate::datalog::Solver::compile_card::<crate::events::Activate>(
                        &answers.rules,
                        source,
                        &modifications,
                    )?;
                    crate::datalog::Solver::compile_card::<crate::events::Play>(
                        &answers.rules,
                        source,
                        &modifications,
                    )?;
                    crate::datalog::Solver::compile_card::<crate::events::Cast>(
                        &answers.rules,
                        source,
                        &modifications,
                    )?;
                    crate::datalog::Solver::compile_card::<crate::events::Attack>(
                        &answers.rules,
                        source,
                        &modifications,
                    )?;
                    crate::datalog::Solver::compile_card::<crate::events::DeclareBlocker>(
                        &answers.rules,
                        source,
                        &modifications,
                    )?;
                    crate::datalog::Solver::compile_card::<crate::events::MoveToZone>(
                        &answers.rules,
                        source,
                        &modifications,
                    )?;
                    crate::datalog::Solver::compile_card::<crate::events::BecomeTarget>(
                        &answers.rules,
                        source,
                        &modifications,
                    )?;
                    crate::datalog::Solver::compile_card::<crate::events::Destroy>(
                        &answers.rules,
                        source,
                        &modifications,
                    )?;
                }
                Ok(())
            })
            .unwrap()
        }
        $( keyword_translation_tests!($($rest)*); )?
    };
    () => {};
}

magic_vocabulary::for_each_keyword_sample!(keyword_translation_tests);

// no test_usage necessary
