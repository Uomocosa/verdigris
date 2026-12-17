#[cfg(test)]
macro_rules! add_event_args {
    ($facts:expr, $event:expr, $ty:ty) => {{
        for id in <$ty as vocabulary::logic::EventArgs>::args() {
            let Some(argument) = $event.arg(*id) else {
                continue;
            };
            let value = match argument {
                crate::rules::ArgValue::Entity(found) => frogmyr::Value::Entity(found.to_bits()),
                crate::rules::ArgValue::ObjectOrPlayer(found) => {
                    frogmyr::Value::Entity(found.entity().to_bits())
                }
                crate::rules::ArgValue::Player(found) => frogmyr::Value::Entity(found.to_bits()),
                crate::rules::ArgValue::Amount(found) => frogmyr::Value::Int(i64::from(found)),
                crate::rules::ArgValue::Event(found) => frogmyr::Value::Sym(*found),
                crate::rules::ArgValue::Counter(found) => frogmyr::Value::Sym(*found),
                crate::rules::ArgValue::Entities(_) => continue,
            };
            let _ = $facts.add(
                vocabulary::datalog::constants::EVENT_ARG,
                vec![frogmyr::Value::Sym(**id), value],
            );
        }
    }};
}

#[cfg(test)]
macro_rules! measure_legality_case {
    ($label:expr, $answers:expr, $program:expr, $viewer:expr, $extend:expr) => {{
        use std::collections::BTreeSet;

        use crate::datalog::Solver as L;

        let label = $label;
        let program = $program;
        let viewer = $viewer;
        let extend_facts = $extend;
        let produced: BTreeSet<frogmyr::Rel> =
            L::PROJECTORS.iter().flat_map(|projector| projector.produces.iter().copied()).collect();
        let heads: BTreeSet<frogmyr::Rel> =
            program.rules.iter().map(|rule| rule.head.rel).collect();
        let mut body_all: BTreeSet<frogmyr::Rel> = BTreeSet::new();
        for rule in &program.rules {
            for literal in &rule.body {
                match literal {
                    frogmyr::Literal::Pos(atom) | frogmyr::Literal::Neg(atom) => {
                        body_all.insert(atom.rel);
                    }
                    frogmyr::Literal::Count { body, .. } => {
                        for atom in body {
                            body_all.insert(atom.rel);
                        }
                    }
                    frogmyr::Literal::Cmp(..) => {}
                }
            }
        }
        let base = program.base_relations();
        let needed: BTreeSet<frogmyr::Rel> = body_all
            .union(&heads)
            .copied()
            .filter(|relation| produced.contains(relation))
            .collect();
        let head_input: Vec<String> = body_all
            .intersection(&heads)
            .filter(|relation| produced.contains(relation))
            .map(|relation| relation.0.to_string())
            .collect();
        let seeded_only: Vec<String> = heads
            .difference(&body_all)
            .filter(|relation| produced.contains(relation))
            .map(|relation| relation.0.to_string())
            .collect();
        let unprojected_body: Vec<String> =
            body_all.difference(&produced).map(|relation| relation.0.to_string()).collect();
        let mut ran: Vec<&str> = Vec::new();
        let mut skipped: Vec<&str> = Vec::new();
        let mut base_ran: Vec<&str> = Vec::new();
        for projector in L::PROJECTORS {
            if projector.produces.iter().any(|relation| needed.contains(relation)) {
                ran.push(projector.name);
            } else {
                skipped.push(projector.name);
            }
            if projector.produces.iter().any(|relation| base.contains(relation)) {
                base_ran.push(projector.name);
            }
        }
        let base_only_skipped: Vec<&str> =
            ran.iter().filter(|name| !base_ran.contains(name)).copied().collect();
        let mut full_facts = L::project_facts($answers, viewer);
        extend_facts(&mut full_facts);
        let mut needed_facts = L::project_facts_for_program($answers, viewer, &program).unwrap();
        extend_facts(&mut needed_facts);
        let derived_full = program.evaluate(&full_facts).unwrap();
        let derived_needed = program.evaluate(&needed_facts).unwrap();
        let filtered = |facts: &frogmyr::Facts| {
            facts
                .iter()
                .filter(|(relation, _tuple)| heads.contains(relation))
                .map(|(relation, tuple)| (relation, tuple.to_vec()))
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(
            filtered(&derived_full),
            filtered(&derived_needed),
            "case {label}: selective projection changes the derived heads"
        );
        let measure = |run: &mut dyn FnMut()| {
            run();
            let mut samples = Vec::with_capacity(200);
            for _ in 0..200 {
                let start = Instant::now();
                run();
                samples.push(start.elapsed().as_secs_f64() * 1_000_000.0);
            }
            samples
        };
        let mut full_run = || {
            let _ = black_box(L::project_facts($answers, viewer));
        };
        let mut needed_run = || {
            let _ = black_box(L::project_facts_for_program($answers, viewer, &program).unwrap());
        };
        let mut eval_run = || {
            let _ = black_box(program.evaluate(&needed_facts).unwrap());
        };
        let mut full_samples = measure(&mut full_run);
        let mut needed_samples = measure(&mut needed_run);
        let mut eval_samples = measure(&mut eval_run);
        let stats = |samples: &mut [f64]| {
            samples.sort_by(f64::total_cmp);
            let median = f64::midpoint(
                samples[(samples.len() / 2).saturating_sub(1)],
                samples[samples.len() / 2],
            );
            (median, samples.iter().sum::<f64>() / 200.0)
        };
        let (full_median, full_mean) = stats(&mut full_samples);
        let (needed_median, needed_mean) = stats(&mut needed_samples);
        let (eval_median, eval_mean) = stats(&mut eval_samples);
        eprintln!("measure {label}");
        eprintln!(
            " base={:?} needed_safe={:?} head_input={head_input:?} seeded_only={seeded_only:?} \
             unprojected_body={unprojected_body:?}",
            base.iter().map(|relation| relation.0.to_string()).collect::<Vec<_>>(),
            needed.iter().map(|relation| relation.0.to_string()).collect::<Vec<_>>()
        );
        eprintln!(" ran={ran:?} skipped={skipped:?} base_only_skipped={base_only_skipped:?}");
        eprintln!(" full median={full_median:.1} mean={full_mean:.1} us");
        eprintln!(" needed median={needed_median:.1} mean={needed_mean:.1} us");
        eprintln!(" eval median={eval_median:.1} mean={eval_mean:.1} us");
    }};
}

#[cfg(test)]
macro_rules! measure_legality_board {
    ($label:expr, $answers:ident, $p1:expr, $p2:expr, $bears1:ident, $bears2:ident, $forest:ident, $bolt_stack:ident, $ancestor:ident) => {{
        use crate::datalog::Solver as L;

        measure_legality_case!(
            format!("{}/legal_actions", $label),
            $answers,
            L::build_all_program($answers).unwrap(),
            $p1,
            |_facts: &mut frogmyr::Facts| {}
        );
        let pick_none = actions::PickChoice {
            id: actions::ChoiceId("may"),
            player: $p1,
            source: None,
            among: actions::Candidates::Matching {
                filter: effects::creature(),
                context: events::AbilityContext {
                    spell_or_ability: *$bears1,
                },
                check: actions::CandidateCheck::None,
            },
            count: actions::Count::up_to(2),
            ordered: false,
        };
        measure_legality_case!(
            format!("{}/pick_none", $label),
            $answers,
            L::build_pick_program(&$answers.rules, &pick_none).unwrap(),
            $p1,
            |facts: &mut frogmyr::Facts| {
                L::pick_candidate_facts(&$answers.rules, facts, &pick_none);
            }
        );
        let pick_targeted = actions::PickChoice {
            id: actions::ChoiceId("may"),
            player: $p1,
            source: None,
            among: actions::Candidates::Matching {
                filter: effects::creature(),
                context: events::AbilityContext {
                    spell_or_ability: *$bears1,
                },
                check: actions::CandidateCheck::BecomeTarget,
            },
            count: actions::Count::up_to(2),
            ordered: false,
        };
        measure_legality_case!(
            format!("{}/pick_become_target", $label),
            $answers,
            L::build_pick_program(&$answers.rules, &pick_targeted).unwrap(),
            $p1,
            |facts: &mut frogmyr::Facts| {
                L::pick_candidate_facts(&$answers.rules, facts, &pick_targeted);
            }
        );
        let pick_discard = actions::PickChoice {
            id: actions::ChoiceId("may"),
            player: $p1,
            source: None,
            among: actions::Candidates::Matching {
                filter: effects::creature(),
                context: events::AbilityContext {
                    spell_or_ability: *$bears1,
                },
                check: actions::CandidateCheck::Discard {
                    cause: events::Discard::ID,
                },
            },
            count: actions::Count::up_to(2),
            ordered: false,
        };
        measure_legality_case!(
            format!("{}/pick_discard", $label),
            $answers,
            L::build_pick_program(&$answers.rules, &pick_discard).unwrap(),
            $p1,
            |facts: &mut frogmyr::Facts| {
                L::pick_candidate_facts(&$answers.rules, facts, &pick_discard);
            }
        );
        let cost_program = {
            let mut compiled = Vec::new();
            for entity in $answers.rules.entities.iter() {
                let entity_id = entity.id();
                if $answers.rules.definitions.get(entity_id).is_err() {
                    continue;
                }
                compiled.extend(L::compile_card_cost_changes(&$answers.rules, entity_id).unwrap());
            }
            frogmyr::Program { rules: compiled }.canonical()
        };
        measure_legality_case!(
            format!("{}/cost_changes", $label),
            $answers,
            cost_program,
            $p1,
            |_facts: &mut frogmyr::Facts| {}
        );
        let play_event = events::Play {
            card: *$forest,
            player: $p1,
        };
        let mut play_program = L::build_program($answers, &play_event).unwrap();
        let _ = L::extend_activation_program(&$answers.rules, &mut play_program, &play_event);
        measure_legality_case!(
            format!("{}/legality_play", $label),
            $answers,
            play_program,
            $p1,
            |facts: &mut frogmyr::Facts| add_event_args!(facts, play_event, events::Play)
        );
        let cast_event = events::Cast {
            spell: *$bolt_stack,
            caster: $p1,
        };
        let mut cast_program = L::build_program($answers, &cast_event).unwrap();
        let _ = L::extend_activation_program(&$answers.rules, &mut cast_program, &cast_event);
        measure_legality_case!(
            format!("{}/legality_cast", $label),
            $answers,
            cast_program,
            $p1,
            |facts: &mut frogmyr::Facts| add_event_args!(facts, cast_event, events::Cast)
        );
        let attack_event = events::Attack {
            attacker: *$bears1,
            player: $p1,
        };
        let mut attack_program = L::build_program($answers, &attack_event).unwrap();
        let _ = L::extend_activation_program(&$answers.rules, &mut attack_program, &attack_event);
        measure_legality_case!(
            format!("{}/legality_attack", $label),
            $answers,
            attack_program,
            $p1,
            |facts: &mut frogmyr::Facts| add_event_args!(facts, attack_event, events::Attack)
        );
        let block_event = events::DeclareBlocker {
            blocker: *$bears2,
            attacker: *$bears1,
            player: $p2,
        };
        let mut block_program = L::build_program($answers, &block_event).unwrap();
        let _ = L::extend_activation_program(&$answers.rules, &mut block_program, &block_event);
        let proposal_program = block_program.clone();
        measure_legality_case!(
            format!("{}/legality_declare_blocker", $label),
            $answers,
            block_program,
            $p2,
            |facts: &mut frogmyr::Facts| add_event_args!(
                facts,
                block_event,
                events::DeclareBlocker
            )
        );
        measure_legality_case!(
            format!("{}/proposal_declare_blocker", $label),
            $answers,
            proposal_program,
            $p2,
            |facts: &mut frogmyr::Facts| {
                add_event_args!(facts, block_event, events::DeclareBlocker);
                let _ = facts.add(
                    L::BLOCKING,
                    vec![
                        frogmyr::Value::Entity($bears2.to_bits()),
                        frogmyr::Value::Entity($bears1.to_bits()),
                    ],
                );
            }
        );
        let activate_event = events::Activate {
            permanent: *$ancestor,
            player: $p1,
            permanent_symbols: 1,
            ability: 0,
        };
        let mut activate_program = L::build_program($answers, &activate_event).unwrap();
        let _ =
            L::extend_activation_program(&$answers.rules, &mut activate_program, &activate_event);
        measure_legality_case!(
            format!("{}/legality_activate", $label),
            $answers,
            activate_program,
            $p1,
            |facts: &mut frogmyr::Facts| add_event_args!(facts, activate_event, events::Activate)
        );
    }};
}

#[cfg(test)]
mod tests {

    use std::hint::black_box;
    use std::time::Instant;

    use vocabulary::logic::EventArgs;
    use vocabulary::logic::event::Event;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::abilities;
    use crate::actions;
    use crate::cards;
    use crate::effects;
    use crate::events;
    use crate::mana;
    use crate::testing::DISOWNED_ANCESTOR;
    use crate::testing::DIVINATION;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::LLANOWAR_ELVES;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::THALIA_GUARDIAN_OF_THRABEN;
    use crate::testing::THINK_TWICE;
    use crate::testing::TYPHOID_RATS;
    use crate::testing::TestResult;
    use crate::testing::WALKING_CORPSE;
    use crate::testing::WALL_OF_STONE;
    use crate::testing::WIND_DRAKE;
    use crate::zones;
    use frogmyr::Facts;

    #[test]
    #[ignore = "perf: manual P10 measurement"]
    #[allow(
        clippy::too_many_lines,
        clippy::cast_precision_loss,
        clippy::as_conversions,
        clippy::arithmetic_side_effects,
        clippy::explicit_iter_loop,
        clippy::match_same_arms,
        clippy::collapsible_if
    )]
    fn measure_legality_projection() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, DISOWNED_ANCESTOR])
                .hand([FOREST, LIGHTNING_BOLT])
                .mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.read_rules(|answers, _legal| {
            measure_legality_board!(
                "default",
                answers,
                p1.id,
                p2.id,
                bears_1,
                bears_2,
                forest,
                bolt_on_stack,
                ancestor
            );
            // --- P11-J3: per-projector (order), legal_actions, activate_checks ---
            {
                use crate::datalog::Solver as L;
                use std::hint::black_box;
                use std::time::Instant;
                let viewer = p1.id;
                eprintln!("=== P11J3 board=default ===");
                // (1) per-projector medians in order context
                for (idx, projector) in L::PROJECTORS.iter().enumerate() {
                    let mut samples = Vec::with_capacity(120);
                    for _ in 0..120 {
                        let mut facts = Facts::default();
                        for p in &L::PROJECTORS[0..idx] {
                            (p.run)(answers, viewer, &mut facts);
                        }
                        let start = Instant::now();
                        (projector.run)(answers, viewer, &mut facts);
                        samples.push(start.elapsed().as_secs_f64() * 1_000_000.0);
                        let _ = black_box(&facts);
                    }
                    samples.sort_by(f64::total_cmp);
                    let median = if samples.is_empty() {
                        0.0
                    } else {
                        f64::midpoint(
                            samples[(samples.len() / 2).saturating_sub(1)],
                            samples[samples.len() / 2],
                        )
                    };
                    let mean = samples.iter().sum::<f64>() / (samples.len() as f64);
                    eprintln!("  projector[{idx}] {} median={median:.1}us mean={mean:.1}us", projector.name);
                }
                // (2) legal_actions median + activate_checks
                let mut activate_checks: usize = 0;
                for entity in answers.rules.entities.iter() {
                    let source = entity.id();
                    let Ok(found) = answers.rules.entities.get(source) else { continue; };
                    let Some(definition) = found.get::<cards::CardDefinition>() else { continue; };
                    let Some(in_zone) = found.get::<zones::InZone>() else { continue; };
                    for (index, ability) in definition.ordered_activated_abilities().iter().enumerate() {
                        let (zone, _permanent_symbols, is_mana) = match ability {
                            abilities::ActivatedAbility::Mana { zone, cost, .. } => (*zone, u32::from(cost.permanent.is_some()), true),
                            abilities::ActivatedAbility::Effect { zone, cost, .. } => (*zone, u32::from(cost.permanent.is_some()), false),
                        };
                        if is_mana || !answers.rules.zones.contains(zone, **in_zone) { continue; }
                        if u32::try_from(index).is_err() { continue; }
                        activate_checks += 1;
                    }
                }
                let mut la_samples = Vec::with_capacity(120);
                for _ in 0..120 {
                    let start = Instant::now();
                    let res = L::legal_actions(answers, viewer);
                    let _ = black_box(&res);
                    la_samples.push(start.elapsed().as_secs_f64() * 1_000_000.0);
                }
                la_samples.sort_by(f64::total_cmp);
                let la_median = if la_samples.is_empty() {
                    0.0
                } else {
                    f64::midpoint(
                        la_samples[(la_samples.len() / 2).saturating_sub(1)],
                        la_samples[la_samples.len() / 2],
                    )
                };
                let la_mean = if la_samples.is_empty() { 0.0 } else { la_samples.iter().sum::<f64>() / (la_samples.len() as f64) };
                eprintln!("  legal_actions median={la_median:.1}us mean={la_mean:.1}us activate_checks={activate_checks} proj_formula=(1+activate_checks)={}", 1 + activate_checks);
                // (3)+(4)
                let facts_full = L::project_facts(answers, viewer);
                let mut c_waived = 0usize; let mut c_added = 0usize; let mut c_waived_act = 0usize; let mut c_added_act = 0usize;
                for (rel, _tuple) in facts_full.iter() {
                    if rel == L::WAIVED { c_waived += 1; }
                    else if rel == L::ADDED { c_added += 1; }
                    else if rel == L::WAIVED_ACTIVATE { c_waived_act += 1; }
                    else if rel == L::ADDED_ACTIVATE { c_added_act += 1; }
                }
                eprintln!("  fallback_facts waived={c_waived} added={c_added} waived_activate={c_waived_act} added_activate={c_added_act}");
                let visible = L::visible_entities(&answers.rules, viewer);
                let players_in_game = answers.rules.players_in_game(crate::rules::Players::All, Some(viewer));
                let mut pair_calls: usize = 0;
                for ent in &visible {
                    for _pl in &players_in_game {
                        pair_calls += 3;
                        if let Ok(found) = answers.rules.entities.get(*ent) {
                            if let Some(def) = found.get::<cards::CardDefinition>() {
                                if let Some(in_zone) = found.get::<zones::InZone>() {
                                    for ability in def.ordered_activated_abilities().iter() {
                                        let ability_zone = match ability {
                                            abilities::ActivatedAbility::Mana { zone, .. } => *zone,
                                            abilities::ActivatedAbility::Effect { zone, .. } => *zone,
                                        };
                                        if answers.rules.zones.contains(ability_zone, **in_zone) {
                                            pair_calls += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                let declare_calls = visible.len() * visible.len();
                eprintln!("  pair_call_counts pair_facts_calls_est={pair_calls} declare_blocker_pair_facts_calls={declare_calls}");
            }
        })
        .unwrap();
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([
                GRIZZLY_BEARS,
                TYPHOID_RATS,
                LLANOWAR_ELVES,
                DISOWNED_ANCESTOR,
                THALIA_GUARDIAN_OF_THRABEN,
                FOREST,
            ])
            .hand([FOREST, LIGHTNING_BOLT, DIVINATION])
            .graveyard([WALKING_CORPSE, THINK_TWICE])
            .mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS, WIND_DRAKE, WALL_OF_STONE])
                .hand([FOREST])
                .graveyard([LIGHTNING_BOLT]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        let [walking_corpse] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(WALKING_CORPSE)?;
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        game.play([p1.arrange_graveyard([walking_corpse, think_twice])])?;
        eprintln!("  busy pending_choice={:?}", game.pending_choice());
        game.read_rules(|answers, _legal| {
            measure_legality_board!(
                "busy",
                answers,
                p1.id,
                p2.id,
                bears_1,
                bears_2,
                forest,
                bolt_on_stack,
                ancestor
            );
            {
                use crate::datalog::Solver as L;
                use std::hint::black_box;
                use std::time::Instant;
                let viewer = p1.id;
                eprintln!("=== P11J3 board=busy ===");
                for (idx, projector) in L::PROJECTORS.iter().enumerate() {
                    let mut samples = Vec::with_capacity(120);
                    for _ in 0..120 {
                        let mut facts = Facts::default();
                        for p in &L::PROJECTORS[0..idx] {
                            (p.run)(answers, viewer, &mut facts);
                        }
                        let start = Instant::now();
                        (projector.run)(answers, viewer, &mut facts);
                        samples.push(start.elapsed().as_secs_f64() * 1_000_000.0);
                        let _ = black_box(&facts);
                    }
                    samples.sort_by(f64::total_cmp);
                    let median = if samples.is_empty() { 0.0 } else { f64::midpoint(samples[(samples.len()/2).saturating_sub(1)], samples[samples.len()/2]) };
                    let mean = samples.iter().sum::<f64>() / (samples.len() as f64);
                    eprintln!("  projector[{idx}] {} median={median:.1}us mean={mean:.1}us", projector.name);
                }
                let mut activate_checks: usize = 0;
                for entity in answers.rules.entities.iter() {
                    let source = entity.id();
                    let Ok(found) = answers.rules.entities.get(source) else { continue; };
                    let Some(definition) = found.get::<cards::CardDefinition>() else { continue; };
                    let Some(in_zone) = found.get::<zones::InZone>() else { continue; };
                    for (index, ability) in definition.ordered_activated_abilities().iter().enumerate() {
                        let (zone, _permanent_symbols, is_mana) = match ability {
                            abilities::ActivatedAbility::Mana { zone, cost, .. } => (*zone, u32::from(cost.permanent.is_some()), true),
                            abilities::ActivatedAbility::Effect { zone, cost, .. } => (*zone, u32::from(cost.permanent.is_some()), false),
                        };
                        if is_mana || !answers.rules.zones.contains(zone, **in_zone) { continue; }
                        if u32::try_from(index).is_err() { continue; }
                        activate_checks += 1;
                    }
                }
                let busy_state = answers.rules.state.single().ok();
                eprintln!(
                    "  busy priority_holder={:?} step={:?} active={:?}",
                    busy_state.map(|state| state.priority.holder),
                    busy_state.map(|state| state.turn.step),
                    busy_state.map(|state| state.turn.active)
                );
                let busy_legal = L::legal_actions(answers, viewer).unwrap();
                assert!(
                    busy_legal.actions.len() > 2,
                    "busy legal_actions should compute more than Pass+Concede, got {} actions",
                    busy_legal.actions.len()
                );
                let mut la_samples = Vec::with_capacity(120);
                for _ in 0..120 {
                    let start = Instant::now();
                    let res = L::legal_actions(answers, viewer);
                    let _ = black_box(&res);
                    la_samples.push(start.elapsed().as_secs_f64() * 1_000_000.0);
                }
                la_samples.sort_by(f64::total_cmp);
                let la_median = if la_samples.is_empty() { 0.0 } else { f64::midpoint(la_samples[(la_samples.len()/2).saturating_sub(1)], la_samples[la_samples.len()/2]) };
                let la_mean = if la_samples.is_empty() { 0.0 } else { la_samples.iter().sum::<f64>() / (la_samples.len() as f64) };
                eprintln!("  legal_actions median={la_median:.1}us mean={la_mean:.1}us activate_checks={activate_checks} proj_formula=(1+activate_checks)={}", 1 + activate_checks);
                // (3)+(4)
                let facts_full = L::project_facts(answers, viewer);
                let mut c_waived = 0usize; let mut c_added = 0usize; let mut c_waived_act = 0usize; let mut c_added_act = 0usize;
                for (rel, _tuple) in facts_full.iter() {
                    if rel == L::WAIVED { c_waived += 1; }
                    else if rel == L::ADDED { c_added += 1; }
                    else if rel == L::WAIVED_ACTIVATE { c_waived_act += 1; }
                    else if rel == L::ADDED_ACTIVATE { c_added_act += 1; }
                }
                eprintln!("  fallback_facts waived={c_waived} added={c_added} waived_activate={c_waived_act} added_activate={c_added_act}");
                let visible = L::visible_entities(&answers.rules, viewer);
                let players_in_game = answers.rules.players_in_game(crate::rules::Players::All, Some(viewer));
                let mut pair_calls: usize = 0;
                for ent in &visible {
                    for _pl in &players_in_game {
                        pair_calls += 3;
                        if let Ok(found) = answers.rules.entities.get(*ent) {
                            if let Some(def) = found.get::<cards::CardDefinition>() {
                                if let Some(in_zone) = found.get::<zones::InZone>() {
                                    for ability in def.ordered_activated_abilities().iter() {
                                        let ability_zone = match ability {
                                            abilities::ActivatedAbility::Mana { zone, .. } => *zone,
                                            abilities::ActivatedAbility::Effect { zone, .. } => *zone,
                                        };
                                        if answers.rules.zones.contains(ability_zone, **in_zone) {
                                            pair_calls += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                let declare_calls = visible.len() * visible.len();
                eprintln!("  pair_call_counts pair_facts_calls_est={pair_calls} declare_blocker_pair_facts_calls={declare_calls}");
            }
        })
        .unwrap();
        Ok(())
    }
}
