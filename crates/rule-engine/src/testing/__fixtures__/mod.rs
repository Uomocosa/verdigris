mod candidates;
mod cards;
pub use cards::*;
mod compile_card_pool_part;
mod expected_targets;
mod pick;
mod snapshot_a;
mod snapshot_a_prime;
mod snapshot_b;
mod snapshot_c;
mod snapshot_combat;

#[path = "__basic__/mod.rs"]
mod basic;

pub use self::candidates::{attack_candidate, block_candidate, play_candidate};
pub use self::compile_card_pool_part::compile_card_pool_part;
pub use basic::structs::{SnapshotA, SnapshotAPrime, SnapshotB, SnapshotC, SnapshotCombat};
pub use expected_targets::ExpectedTargets;
pub use pick::pick;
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
