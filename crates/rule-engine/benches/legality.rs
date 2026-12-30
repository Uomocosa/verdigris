use std::hint::black_box;
use std::time::Duration;

use criterion::BenchmarkGroup;
use criterion::Criterion;
use criterion::criterion_group;
use criterion::criterion_main;
use criterion::measurement::WallTime;
use frogmyr::Facts;
use magic_vocabulary::datalog::constants;
use magic_vocabulary::logic::ArgValue;
use magic_vocabulary::logic::EventArgs;
use magic_vocabulary::logic::event::Event;
use verdigris_rule_engine::BATTLEFIELD;
use verdigris_rule_engine::GRAVEYARD;
use verdigris_rule_engine::HAND;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::effects;
use verdigris_rule_engine::events;
use verdigris_rule_engine::mana;
use verdigris_rule_engine::players;
use verdigris_rule_engine::rule_interpreters::datalog;
use verdigris_rule_engine::rule_interpreters::datalog::Solver;
use verdigris_rule_engine::rule_interpreters::datalog::traits::datalog_event::DatalogEvent;
use verdigris_rule_engine::testing;
use verdigris_rule_engine::testing::DISOWNED_ANCESTOR;
use verdigris_rule_engine::testing::DIVINATION;
use verdigris_rule_engine::testing::FOREST;
use verdigris_rule_engine::testing::GRIZZLY_BEARS;
use verdigris_rule_engine::testing::LIGHTNING_BOLT;
use verdigris_rule_engine::testing::LLANOWAR_ELVES;
use verdigris_rule_engine::testing::MockGame;
use verdigris_rule_engine::testing::P1;
use verdigris_rule_engine::testing::P2;
use verdigris_rule_engine::testing::THALIA_GUARDIAN_OF_THRABEN;
use verdigris_rule_engine::testing::THINK_TWICE;
use verdigris_rule_engine::testing::TYPHOID_RATS;
use verdigris_rule_engine::testing::WALKING_CORPSE;
use verdigris_rule_engine::testing::WALL_OF_STONE;
use verdigris_rule_engine::testing::WIND_DRAKE;

struct Board {
    game: MockGame,
    viewer: players::PlayerId,
    other: players::PlayerId,
    bears_1: testing::TestCard,
    bears_2: testing::TestCard,
    forest: testing::TestCard,
    bolt_stack: testing::TestCard,
    ancestor: testing::TestCard,
}

fn default_board() -> Result<Board, testing::TestError> {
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
    let [bolt_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
    Ok(Board {
        game,
        viewer: players::PlayerId(*p1),
        other: players::PlayerId(*p2),
        bears_1,
        bears_2,
        forest,
        bolt_stack,
        ancestor,
    })
}

fn busy_board() -> Result<Board, testing::TestError> {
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
    let [bolt_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
    let [walking_corpse] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(WALKING_CORPSE)?;
    let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
    game.play([p1.arrange_graveyard([walking_corpse, think_twice])])?;
    Ok(Board {
        game,
        viewer: players::PlayerId(*p1),
        other: players::PlayerId(*p2),
        bears_1,
        bears_2,
        forest,
        bolt_stack,
        ancestor,
    })
}

fn add_event_args<E: EventArgs>(facts: &mut Facts, event: &E) {
    for id in E::args() {
        let Some(argument) = event.arg(*id) else {
            continue;
        };
        let value = match argument {
            ArgValue::Entity(found) => frogmyr::Value::Entity(found.to_bits()),
            ArgValue::ObjectOrPlayer(found) => frogmyr::Value::Entity(found.entity().to_bits()),
            ArgValue::Player(found) => frogmyr::Value::Entity(found.to_bits()),
            ArgValue::Amount(found) => frogmyr::Value::Int(i64::from(found)),
            ArgValue::Event(found) => frogmyr::Value::Sym(*found),
            ArgValue::Counter(found) => frogmyr::Value::Sym(*found),
            ArgValue::Entities(_) => continue,
        };
        let _added = facts.add(constants::EVENT_ARG, vec![frogmyr::Value::Sym(**id), value]);
    }
}

fn bench_all(
    group: &mut BenchmarkGroup<'_, WallTime>,
    answers: &datalog::Answers,
    viewer: players::PlayerId,
) {
    group.bench_function("legal_actions", |b| {
        b.iter(|| black_box(Solver::legal_actions(answers, viewer)));
    });
    group.bench_function("project_facts", |b| {
        b.iter(|| black_box(Solver::project_facts(answers, viewer)));
    });
    group.bench_function("build_all_program", |b| {
        b.iter(|| black_box(testing::legality_all_program(answers)));
    });
    if let Ok(program) = testing::legality_all_program(answers)
        && let Ok(facts) = Solver::project_facts_for_program(answers, viewer, &program)
    {
        group.bench_function("legal_actions/project_facts_for_program", |b| {
            b.iter(|| black_box(Solver::project_facts_for_program(answers, viewer, &program)));
        });
        group.bench_function("legal_actions/evaluate", |b| {
            b.iter(|| black_box(program.evaluate(&facts)));
        });
    }
}

fn bench_pick(
    group: &mut BenchmarkGroup<'_, WallTime>,
    answers: &datalog::Answers,
    viewer: players::PlayerId,
    bears_1: testing::TestCard,
    check: actions::CandidateCheck,
    prefix: &str,
) {
    let pick = actions::PickChoice {
        id: actions::ChoiceId("may"),
        player: viewer,
        source: None,
        among: actions::Candidates::Matching {
            filter: effects::creature(),
            context: events::AbilityContext {
                spell_or_ability: *bears_1,
            },
            check,
        },
        count: actions::Count::up_to(2),
        ordered: false,
    };
    group.bench_function(format!("{prefix}/build_pick_program"), |b| {
        b.iter(|| black_box(testing::legality_pick_program(answers, &pick)));
    });
    if let Ok(program) = testing::legality_pick_program(answers, &pick)
        && let Ok(mut facts) = Solver::project_facts_for_program(answers, viewer, &program)
    {
        group.bench_function(format!("{prefix}/pick_candidate_facts"), |b| {
            let mut template_facts = facts.clone();
            b.iter(|| {
                testing::legality_pick_candidate_facts(answers, &mut template_facts, &pick);
                black_box(&template_facts);
            });
        });
        testing::legality_pick_candidate_facts(answers, &mut facts, &pick);
        group.bench_function(format!("{prefix}/project_facts_for_program"), |b| {
            b.iter(|| black_box(Solver::project_facts_for_program(answers, viewer, &program)));
        });
        group.bench_function(format!("{prefix}/evaluate"), |b| {
            b.iter(|| black_box(program.evaluate(&facts)));
        });
    }
}

fn bench_cost(
    group: &mut BenchmarkGroup<'_, WallTime>,
    answers: &datalog::Answers,
    viewer: players::PlayerId,
) {
    group.bench_function("cost_changes/build_card_cost_changes", |b| {
        b.iter(|| black_box(testing::legality_card_cost_changes(answers)));
    });
    if let Ok(program) = testing::legality_card_cost_changes(answers)
        && let Ok(facts) = Solver::project_facts_for_program(answers, viewer, &program)
    {
        group.bench_function("cost_changes/project_facts_for_program", |b| {
            b.iter(|| black_box(Solver::project_facts_for_program(answers, viewer, &program)));
        });
        group.bench_function("cost_changes/evaluate", |b| {
            b.iter(|| black_box(program.evaluate(&facts)));
        });
    }
}

fn bench_activation<E: EventArgs + DatalogEvent>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    answers: &datalog::Answers,
    viewer: players::PlayerId,
    event: &E,
    prefix: &str,
) {
    group.bench_function(format!("{prefix}/build_activation_program"), |b| {
        b.iter(|| black_box(testing::legality_activation_program::<E>(answers, event)));
    });
    if let Ok(program) = testing::legality_activation_program(answers, event)
        && let Ok(mut facts) = Solver::project_facts_for_program(answers, viewer, &program)
    {
        add_event_args(&mut facts, event);
        group.bench_function(format!("{prefix}/project_facts_for_program"), |b| {
            b.iter(|| black_box(Solver::project_facts_for_program(answers, viewer, &program)));
        });
        group.bench_function(format!("{prefix}/evaluate"), |b| {
            b.iter(|| black_box(program.evaluate(&facts)));
        });
    }
}

fn bench_block(
    group: &mut BenchmarkGroup<'_, WallTime>,
    answers: &datalog::Answers,
    other: players::PlayerId,
    bears_1: testing::TestCard,
    bears_2: testing::TestCard,
) {
    let event = events::DeclareBlocker {
        blocker: *bears_2,
        attacker: *bears_1,
        player: other,
    };
    bench_activation(group, answers, other, &event, "legality_declare_blocker");
    if let Ok(program) = testing::legality_activation_program(answers, &event)
        && let Ok(mut facts) = Solver::project_facts_for_program(answers, other, &program)
    {
        add_event_args(&mut facts, &event);
        let _added = facts.add(
            constants::BLOCKING,
            vec![
                frogmyr::Value::Entity((*bears_2).to_bits()),
                frogmyr::Value::Entity((*bears_1).to_bits()),
            ],
        );
        group.bench_function("proposal_declare_blocker/evaluate", |b| {
            b.iter(|| black_box(program.evaluate(&facts)));
        });
    }
}

fn bench_board(criterion: &mut Criterion, label: &str, board: Board) {
    let Board {
        mut game,
        viewer,
        other,
        bears_1,
        bears_2,
        forest,
        bolt_stack,
        ancestor,
    } = board;
    let mut group = criterion.benchmark_group(label);
    let _result = game.read_rules(|answers, _legal| {
        bench_all(&mut group, answers, viewer);
        bench_pick(
            &mut group,
            answers,
            viewer,
            bears_1,
            actions::CandidateCheck::None,
            "pick_none",
        );
        bench_pick(
            &mut group,
            answers,
            viewer,
            bears_1,
            actions::CandidateCheck::BecomeTarget,
            "pick_become_target",
        );
        bench_pick(
            &mut group,
            answers,
            viewer,
            bears_1,
            actions::CandidateCheck::Discard {
                cause: events::Discard::ID,
                spell: *bears_1,
            },
            "pick_discard",
        );
        bench_cost(&mut group, answers, viewer);
        bench_activation(
            &mut group,
            answers,
            viewer,
            &events::Play {
                card: *forest,
                player: viewer,
            },
            "legality_play",
        );
        bench_activation(
            &mut group,
            answers,
            viewer,
            &events::Cast {
                spell: *bolt_stack,
                caster: viewer,
            },
            "legality_cast",
        );
        bench_activation(
            &mut group,
            answers,
            viewer,
            &events::Attack {
                attacker: *bears_1,
                player: viewer,
            },
            "legality_attack",
        );
        bench_block(&mut group, answers, other, bears_1, bears_2);
        bench_activation(
            &mut group,
            answers,
            viewer,
            &events::Activate {
                permanent: *ancestor,
                player: viewer,
                permanent_symbols: 1,
                ability: 0,
            },
            "legality_activate",
        );
    });
    group.finish();
}

fn bench_default(criterion: &mut Criterion) {
    let Ok(board) = default_board() else {
        return;
    };
    bench_board(criterion, "default", board);
}

fn bench_busy(criterion: &mut Criterion) {
    let Ok(board) = busy_board() else {
        return;
    };
    bench_board(criterion, "busy", board);
}

criterion_group! {
    name = benches;
    config = Criterion::default().sample_size(20).warm_up_time(Duration::from_millis(500)).measurement_time(Duration::from_secs(1));
    targets = bench_default, bench_busy
}
criterion_main!(benches);
