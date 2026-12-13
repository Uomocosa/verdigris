#[cfg(test)]
mod tests {
    use std::hint::black_box;
    use std::time::Instant;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::events;
    use crate::legality;
    use crate::mana;
    use crate::players;
    use crate::stack;
    use crate::testing::Card;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use crate::turns;
    use vocabulary::testing::AKRASAN_SQUIRE;
    use vocabulary::testing::MONASTERY_SWIFTSPEAR;

    #[test]
    #[ignore = "perf: manual P8 measurement"]
    fn measure_trigger_match_rust_vs_datalog() -> TestResult {
        macro_rules! measure {
            ($label:expr, $game:expr, $event:expr, $sources:expr, $viewer:expr, $matcher:ident) => {{
                let samples = $game
                    .read_rules(|answers, _legal| {
                        use legality::DatalogLegality as L;

                        let found = L::$matcher(answers, &$event);
                        assert_eq!(found.map(|f| f.len()), Ok(1));
                        let measure = |run: &mut dyn FnMut()| {
                            run();
                            let mut samples = Vec::with_capacity(1_000);
                            for _ in 0..1_000 {
                                let start = Instant::now();
                                run();
                                samples.push(start.elapsed().as_secs_f64() * 1_000_000.0);
                            }
                            samples
                        };
                        let mut r_run = || {
                            let mut queue = stack::TriggerQueue::default();
                            queue.push_provided(&$event, $sources, answers);
                            let _ = black_box(queue.len());
                        };
                        let mut d_run = || {
                            let _ = black_box(L::$matcher(answers, &$event));
                        };
                        let mut p_run = || {
                            let _ = black_box(L::project_facts(answers, $viewer));
                        };
                        (
                            measure(&mut r_run),
                            measure(&mut d_run),
                            measure(&mut p_run),
                        )
                    })
                    .unwrap();
                let (mut rust, mut datalog, mut projection) = samples;
                let stats = |samples: &mut [f64]| {
                    samples.sort_by(f64::total_cmp);
                    let median = f64::midpoint(
                        samples[(samples.len() / 2).saturating_sub(1)],
                        samples[samples.len() / 2],
                    );
                    (median, samples.iter().sum::<f64>() / 1_000.0)
                };
                let (rm, ra) = stats(&mut rust);
                let (dm, da) = stats(&mut datalog);
                let (pm, pa) = stats(&mut projection);
                eprintln!("measure {}", $label);
                eprintln!("rust median={rm:.1} mean={ra:.1} us");
                eprintln!("datalog median={dm:.1} mean={da:.1} us");
                eprintln!("projection median={pm:.1} mean={pa:.1} us");
                eprintln!(
                    "compile_evaluate median={:.1} mean={:.1} us",
                    dm - pm,
                    da - pa
                );
            }};
        }
        const SWIFTSPEAR_CARD: Card = Card::from_reference(MONASTERY_SWIFTSPEAR);
        const AKRASAN_SQUIRE_CARD: Card = Card::from_reference(AKRASAN_SQUIRE);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SWIFTSPEAR_CARD]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [swiftspear] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SWIFTSPEAR_CARD)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bolt).targeting(bears)])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        #[rustfmt::skip]
        let event = events::Cast { spell: *bolt_on_stack, caster: players::PlayerId(*p1) };
        let sources = [*swiftspear, *bears];
        #[rustfmt::skip]
        measure!("prowess_cast", game, event, sources, event.caster, match_cast_triggers);
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([AKRASAN_SQUIRE_CARD, GRIZZLY_BEARS]), P2]);
        let [squire] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(AKRASAN_SQUIRE_CARD)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        #[rustfmt::skip]
        let event = events::Attack { attacker: *bears, player: p2.id };
        let viewer = players::PlayerId(*p1);
        let sources = [*squire, *bears];
        #[rustfmt::skip]
        measure!("exalted_lone_attack", game, event, sources, viewer, match_attack_triggers);
        Ok(())
    }
}

// no test_usage necessary
