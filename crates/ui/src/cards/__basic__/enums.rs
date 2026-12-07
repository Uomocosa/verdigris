use std::path::PathBuf;

use verdigris_rule_engine::cards::ManaSymbol;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TiltSourceKey {
    Scan(PathBuf),
    Picture(u64),
}

pub enum PrintedSymbol {
    Mana(ManaSymbol),
    Tap,
    Unparsed(String),
}
