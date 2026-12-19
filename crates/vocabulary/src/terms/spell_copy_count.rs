use crate::terms;

/// How many copies of a spell an effect puts on the stack (707.10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpellCopyCount {
    /// Once (702.144a).
    Once,
    /// 702.40a: “copy it for each other spell that was cast before it this turn”.
    Storm,
    /// 702.69a: “copy it for each permanent that was put into a graveyard from the
    /// battlefield this turn”.
    Gravestorm,
    /// 702.56a: “copy it for each time its replicate cost was paid”: how often the named
    /// additional cost was paid for this spell.
    TimesPaid(terms::KeywordId),
}
