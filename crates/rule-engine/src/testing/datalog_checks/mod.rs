mod assert_new_translation_matches_old;
mod assert_old_translation_matches_new;
#[path = "__basic__/mod.rs"]
mod basic;
mod candidates;
mod compile_card_pool_part;
mod datalog_derived;
mod keyword_translation_compile;
mod legality_activation_program;
mod legality_all_program;
mod legality_card_cost_changes;
mod legality_pick_candidate_facts;
mod legality_pick_program;
mod sample;
mod snapshot_a;
mod snapshot_a_prime;
mod snapshot_b;
mod snapshot_c;
mod snapshot_combat;
mod translate_holds_unbound;

pub use basic::enums::EventKind;
pub use basic::snapshot_structs::{
    SnapshotA, SnapshotAPrime, SnapshotB, SnapshotC, SnapshotCombat,
};
pub use basic::structs::Sample;
pub use basic::type_aliases::{ActivateCase, ActivateConditionRow, ConditionRow, SubjectCase};
pub use candidates::{attack_candidate, block_candidate, play_candidate};
pub use compile_card_pool_part::compile_card_pool_part;
pub use legality_activation_program::legality_activation_program;
pub use legality_all_program::legality_all_program;
pub use legality_card_cost_changes::legality_card_cost_changes;
pub use legality_pick_candidate_facts::legality_pick_candidate_facts;
pub use legality_pick_program::legality_pick_program;

#[cfg(test)]
pub use assert_new_translation_matches_old::assert_new_translation_matches_old;
#[cfg(test)]
pub use assert_old_translation_matches_new::assert_old_translation_matches_new;
#[cfg(test)]
pub use datalog_derived::datalog_derived;
#[cfg(test)]
pub use sample::sample;
#[cfg(test)]
pub use snapshot_a::snapshot_a;
#[cfg(test)]
pub use snapshot_a_prime::snapshot_a_prime;
#[cfg(test)]
pub use snapshot_b::snapshot_b;
#[cfg(test)]
pub use snapshot_c::snapshot_c;
#[cfg(test)]
pub use snapshot_combat::snapshot_combat;
#[cfg(test)]
pub use translate_holds_unbound::translate_holds_unbound;
