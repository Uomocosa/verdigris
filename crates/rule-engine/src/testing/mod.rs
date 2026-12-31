#[allow(clippy::missing_panics_doc)]
#[allow(clippy::panic_in_result_fn)]
mod battles;
mod cards;
mod datalog_checks;
mod fakes;
mod mock_game;
pub mod prelude;
mod wasm_guest_bytes;

#[path = "__traits__/mod.rs"]
pub mod traits;

pub use battles::*;
pub use cards::*;
pub use datalog_checks::{
    ActivateCase, ActivateConditionRow, ConditionRow, EventKind, Sample, SnapshotA, SnapshotAPrime,
    SnapshotB, SnapshotC, SnapshotCombat, SubjectCase, attack_candidate, block_candidate,
    compile_card_pool_part, legality_activation_program, legality_all_program,
    legality_card_cost_changes, legality_pick_candidate_facts, legality_pick_program,
    play_candidate,
};
pub use fakes::{AbsoluteRule, RestrictedRule, TestRule, TestStep, UNTAPPED};
pub use mock_game::{
    AutoPassUntil, Card, CardCheck, CardQuery, Cards, CardsError, CardsInZone, ExpectError,
    ExpectedTargets, GameBuilder, MockGame, MoveCheck, MoveDestination, P1, P2, P3, P4, P5, P6, P7,
    P8, PlayError, PlayStep, PlayerSeat, PlayerSetup, PlayerView, RecordedAction, Targets,
    TestAbility, TestCard, TestError, TestPlayer, TestPlayerActions, TestResult, TestTrigger,
    TriggerQuery, ZoneCheck, ZoneObject, ZoneOwner, pick,
};
pub use wasm_guest_bytes::wasm_guest_bytes;

#[cfg(test)]
pub(crate) use datalog_checks::{
    assert_new_translation_matches_old, assert_old_translation_matches_new, datalog_derived,
    sample, snapshot_a, snapshot_a_prime, snapshot_b, snapshot_c, snapshot_combat,
    translate_holds_unbound,
};

pub(crate) use mock_game::{ActiveAutoPass, PassBudget};
