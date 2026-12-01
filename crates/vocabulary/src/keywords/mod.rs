#[path = "__basic__/mod.rs"]
mod basic;

pub use basic::all::ALL;
pub use basic::card_text::{
    deathtouch, defender, double_strike, enchant, first_strike, flash, flying, haste, hexproof,
    indestructible, infect, lifelink, reach, shadow, shroud, trample, vigilance, wither,
};
pub use basic::enchant_filter::EnchantFilter;
pub use basic::keyword_id::KeywordId;

#[path = "__traits__/mod.rs"]
pub mod traits;

mod keyword;
pub use keyword::Keyword;

pub(crate) mod hasher_proxy;
pub(crate) use hasher_proxy::HasherProxy;

pub mod r702_10a_haste;
pub mod r702_11b_hexproof;
pub mod r702_12b_indestructible;
pub mod r702_15b_lifelink;
pub mod r702_17b_reach;
pub mod r702_18a_r702_18b_shroud;
pub mod r702_19b_r702_19d_trample;
pub mod r702_20a_vigilance;
pub mod r702_28a_r702_28b_r702_28c_shadow;
pub mod r702_2c_deathtouch;
pub mod r702_3a_defender;
pub mod r702_4b_double_strike;
pub mod r702_5a_enchant;
pub mod r702_7b_first_strike;
pub mod r702_80a_r702_80b_wither;
pub mod r702_8a_r702_8b_flash;
pub mod r702_90b_infect;
pub mod r702_9b_flying;

pub use r702_2c_deathtouch as deathtouch;
pub use r702_3a_defender as defender;
pub use r702_4b_double_strike as double_strike;
pub use r702_5a_enchant as enchant;
pub use r702_7b_first_strike as first_strike;
pub use r702_8a_r702_8b_flash as flash;
pub use r702_9b_flying as flying;
pub use r702_10a_haste as haste;
pub use r702_11b_hexproof as hexproof;
pub use r702_12b_indestructible as indestructible;
pub use r702_15b_lifelink as lifelink;
pub use r702_17b_reach as reach;
pub use r702_18a_r702_18b_shroud as shroud;
pub use r702_19b_r702_19d_trample as trample;
pub use r702_20a_vigilance as vigilance;
pub use r702_28a_r702_28b_r702_28c_shadow as shadow;
pub use r702_80a_r702_80b_wither as wither;
pub use r702_90b_infect as infect;
