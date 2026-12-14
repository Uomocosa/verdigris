#[cfg(test)]
macro_rules! measure_trigger_case {
    ($label:expr, $game:expr, $event:expr, $sources:expr, $viewer:expr, $matcher:ident, $binding:ident, $compile:ident, $event_id:expr, $candidate:expr, $candidate_values:expr, $match_rel:expr) => {{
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
                let measure_phases = |run: &mut dyn FnMut() -> (f64, f64, f64, f64)| {
                    run();
                    let mut compile = Vec::with_capacity(1_000);
                    let mut project = Vec::with_capacity(1_000);
                    let mut eval = Vec::with_capacity(1_000);
                    let mut extract = Vec::with_capacity(1_000);
                    for _ in 0..1_000 {
                        let (compile_us, project_us, eval_us, extract_us) = run();
                        compile.push(compile_us);
                        project.push(project_us);
                        eval.push(eval_us);
                        extract.push(extract_us);
                    }
                    (compile, project, eval, extract)
                };
                let mut r_run = || {
                    let mut queue = stack::TriggerQueue::default();
                    queue.push_provided(&$event, $sources, answers);
                    let _ = black_box(queue.len());
                };
                let mut d_run = || {
                    let _ = black_box(L::$matcher(answers, &$event));
                };
                let mut phase_run = || {
                    let started = Instant::now();
                    let mut program_rules = Vec::new();
                    let mut controllers = Vec::new();
                    for source in $sources {
                        if let Some(found) = answers.entities.get(source).ok()
                            && let Some(you) = found
                                .get::<cards::Controller>()
                                .map(|controller| **controller)
                                .or_else(|| found.get::<cards::Owner>().map(|owner| **owner))
                        {
                            controllers.push((source, you));
                        }
                        let characteristics = answers.characteristics(source, true);
                        for (ability_ordinal, ability) in
                            characteristics.triggered_abilities.iter().enumerate()
                        {
                            let Some(binding) = L::$binding(answers, &$event, ability).unwrap()
                            else {
                                continue;
                            };
                            let key = legality::TriggerRulesKey {
                                event: $event_id,
                                source,
                                ability: ability.clone(),
                                ability_ordinal,
                                binding,
                            };
                            let cached = L::trigger_rules_cache(key, || {
                                L::$compile(source, ability, ability_ordinal, binding)
                            })
                            .unwrap();
                            if let Some(compiled) = cached.rules.as_ref() {
                                program_rules.extend(compiled.iter().cloned());
                            }
                        }
                    }
                    let compile_us = started.elapsed().as_secs_f64() * 1_000_000.0;
                    let program = Program {
                        rules: program_rules,
                    }
                    .canonical();
                    let mut needed = program.base_relations();
                    needed.remove(&$candidate);
                    let started = Instant::now();
                    let mut facts = L::project_facts_for(answers, $viewer, &needed).unwrap();
                    let project_us = started.elapsed().as_secs_f64() * 1_000_000.0;
                    let _ = facts.add($candidate, $candidate_values);
                    for (source, you) in controllers {
                        let _ = facts.add(
                            L::CONTROLLER,
                            vec![
                                Value::Entity(source.to_bits()),
                                Value::Entity(you.to_bits()),
                            ],
                        );
                    }
                    let started = Instant::now();
                    let derived = program.evaluate(&facts).unwrap();
                    let eval_us = started.elapsed().as_secs_f64() * 1_000_000.0;
                    let started = Instant::now();
                    let mut found = Vec::new();
                    for row in derived.matching(
                        &$match_rel,
                        &[Term::Var("Src"), Term::Var("Ord"), Term::Var("Holder")],
                    ) {
                        if let (
                            Some(Value::Entity(source)),
                            Some(Value::Int(ordinal)),
                            Some(Value::Entity(holder)),
                        ) = (row.first(), row.get(1), row.get(2))
                            && let Ok(ordinal) = usize::try_from(*ordinal)
                        {
                            found.push(legality::TriggerMatch {
                                source: Entity::from_bits(*source),
                                ability_ordinal: ordinal,
                                holder: Entity::from_bits(*holder),
                            });
                        }
                    }
                    found.sort();
                    found.dedup();
                    let extract_us = started.elapsed().as_secs_f64() * 1_000_000.0;
                    assert_eq!(found.len(), 1);
                    (compile_us, project_us, eval_us, extract_us)
                };
                (
                    measure(&mut r_run),
                    measure(&mut d_run),
                    measure_phases(&mut phase_run),
                )
            })
            .unwrap();
        let (mut rust, mut datalog, phases) = samples;
        let (mut compile, mut project, mut eval, mut extract) = phases;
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
        let (cm, ca) = stats(&mut compile);
        let (pm, pa) = stats(&mut project);
        let (em, ea) = stats(&mut eval);
        let (xm, xa) = stats(&mut extract);
        eprintln!("measure {}", $label);
        eprintln!("rust median={rm:.1} mean={ra:.1} us");
        eprintln!("datalog median={dm:.1} mean={da:.1} us");
        eprintln!("compile median={cm:.1} mean={ca:.1} us");
        eprintln!("project median={pm:.1} mean={pa:.1} us");
        eprintln!("eval median={em:.1} mean={ea:.1} us");
        eprintln!("extract median={xm:.1} mean={xa:.1} us");
    }};
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;
    use std::time::Instant;

    use bevy::prelude::Entity;
    use frogmyr::Program;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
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
        measure_trigger_case!("prowess_cast", game, event, sources, event.caster, match_cast_triggers, cast_trigger_binding, compile_cast_trigger, *events::Cast::ID, legality::DatalogLegality::CAST_TRIGGER_CANDIDATE, vec![Value::Entity(event.spell.to_bits()), Value::Entity(event.caster.to_bits())], legality::DatalogLegality::CAST_TRIGGER_MATCH);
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
        measure_trigger_case!("exalted_lone_attack", game, event, sources, viewer, match_attack_triggers, attack_trigger_binding, compile_attack_trigger, *events::Attack::ID, legality::DatalogLegality::ATTACK_TRIGGER_CANDIDATE, vec![Value::Entity(event.attacker.to_bits()), Value::Entity(event.player.to_bits())], legality::DatalogLegality::ATTACK_TRIGGER_MATCH);
        Ok(())
    }
}

// no test_usage necessary
