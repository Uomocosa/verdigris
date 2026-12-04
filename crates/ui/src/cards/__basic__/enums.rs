use verdigris_rule_engine::cards::ManaSymbol;

pub enum PrintedSymbol {
    Mana(ManaSymbol),
    Tap,
    Unparsed(String),
}
