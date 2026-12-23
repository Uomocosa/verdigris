use crate::prelude::*;

/// 702.61a
///
/// Split second is a static ability that functions only while the spell with split second
/// is on the stack. “Split second” means “As long as this spell is on the stack, players
/// can’t cast other spells or activate abilities that aren’t mana abilities.”
///
/// # Restates
///
/// 702.61b Players may activate mana abilities and take special actions while a spell with
/// split second is on the stack. Triggered abilities trigger and are put on the stack as
/// normal while a spell with split second is on the stack.
///
/// 702.61c Multiple instances of split second on the same spell are redundant.
///
/// # Notes
///
/// The keyword is a marker (like enchant, 702.5a): it carries no modification of its own.
/// The restriction it names is checked where casting and activating are checked, in
/// `r601_2a_cast` (601.2a) and `r602_2_activate_ability` (602.2): while a spell with this
/// keyword is on the stack, other spells cannot be cast and non-mana abilities cannot be
/// activated. Mana abilities (605.3a) stay allowed, and triggered abilities are untouched.
#[must_use]
pub fn split_second() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.61/split-second");

/// The 702.61a restriction: no other spell may be cast, and no non-mana ability may be
/// activated, while a spell with split second is on the stack.
pub const SPLIT_SECOND: logic::RestrictionId = logic::RestrictionId::rule("702.61a/split-second");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        all(PLAYER)
            .cant::<events::Cast>(players_casting())
            .as_long_as(in_zone(STACK).of(THIS))
            .functions_in(STACK),
        all(PLAYER)
            .cant::<events::Activate>(activating_player())
            .as_long_as(in_zone(STACK).of(THIS))
            .functions_in(STACK),
    ]
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::split_second;

    #[test]
    fn split_second_ability_matches_its_definition() {
        assert_eq!(split_second().id, terms::KeywordId("702.61/split-second"));
        assert_eq!(split_second().abilities().len(), 2);
    }
}
