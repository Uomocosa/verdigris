//! Every keyword's legality changes translate to Datalog.
//!
//! For each keyword sample from `vocabulary::for_each_keyword_sample!`, this suite builds a probe
//! creature bearing that keyword and compiles it through
//! `DatalogLegality::compile_card::<E>` for every event a keyword can change legality on. A
//! keyword that changes legality must translate: `compile_card` returns
//! `TranslationError::Untranslatable` instead of falling back to the Rust answer, and that error
//! fails the keyword's test.
//!
//! User rule: if a keyword changes legality, Datalog must be able to translate it.
//!
//! Paying a debt: fix the translator, then delete the `#[ignore]` arm that names it. Red first
//! (CLAUDE.md rule 6): the ignored test must fail without its `#[ignore]` before the fix, and pass
//! after it.

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::legality;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestError;
    use crate::testing::TestResult;
    use vocabulary::card_text::cards;
    use vocabulary::logic;
    use vocabulary::terms;

    fn compile_keyword_translation(keyword: logic::Keyword) -> TestResult {
        let probe = cards::creature(
            "Keyword Probe",
            logic::Cost::default(),
            terms::PowerToughness {
                power: 1,
                toughness: 1,
            },
        )
        .keyword(keyword);
        let (mut game, [_p1, _p2]) = MockGame::new([P1.battlefield([probe]), P2]);
        game.pass_priority()?;
        let result: Result<(), legality::TranslationError> = game
            .read_rules(|answers, _legal| {
                let sources: Vec<_> = answers.entities.iter().map(|entity| entity.id()).collect();
                for source in sources {
                    legality::DatalogLegality::compile_card::<events::Activate>(answers, source)?;
                    legality::DatalogLegality::compile_card::<events::Play>(answers, source)?;
                    legality::DatalogLegality::compile_card::<events::Cast>(answers, source)?;
                    legality::DatalogLegality::compile_card::<events::Attack>(answers, source)?;
                    legality::DatalogLegality::compile_card::<events::DeclareBlocker>(
                        answers, source,
                    )?;
                    legality::DatalogLegality::compile_card::<events::MoveToZone>(answers, source)?;
                    legality::DatalogLegality::compile_card::<events::BecomeTarget>(
                        answers, source,
                    )?;
                    legality::DatalogLegality::compile_card::<events::Destroy>(answers, source)?;
                }
                Ok(())
            })
            .unwrap();
        result.map_err(|error| {
            TestError::ActionNotSent(format!(
                "keyword legality did not translate via compile_card: {error:?}"
            ))
        })
    }

    macro_rules! keyword_translation_tests {
        // Debt arms go above the default arm: one per keyword whose legality does not translate
        // yet, with the untranslatable condition from the error and the translator that rejects
        // it. Template:
        // (name => $sample:expr $(, $($rest:tt)*)?) => {
        //     #[test]
        //     #[ignore = "needs datalog: <untranslatable condition> rejected by <translator>.rs"]
        //     fn name() -> TestResult { compile_keyword_translation($sample) }
        //     $( keyword_translation_tests!($($rest)*); )?
        // };
        ($name:ident => $sample:expr $(, $($rest:tt)*)?) => {
            #[test]
            fn $name() -> TestResult {
                compile_keyword_translation($sample)
            }
            $( keyword_translation_tests!($($rest)*); )?
        };
        () => {};
    }

    vocabulary::for_each_keyword_sample!(keyword_translation_tests);
}
