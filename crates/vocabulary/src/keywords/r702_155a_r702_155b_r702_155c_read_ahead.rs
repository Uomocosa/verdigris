use crate::prelude::*;

/// 702.155a
///
/// Read ahead is a keyword found on some Saga cards. “Read ahead” means “Chapter
/// abilities of this Saga can’t trigger the turn it entered the battlefield unless it has
/// exactly the number of lore counters on it specified in the chapter symbol of that ability.”
/// See rule 714, “Saga Cards.”
///
/// 702.155b As a Saga with the read ahead ability enters the battlefield, its controller
/// chooses a number from one to that Saga’s final chapter number. That Saga enters the
/// battlefield with the chosen number of lore counters on it. See rule 714, “Saga Cards.”
///
/// 702.155c Multiple instances of read ahead on the same object are redundant.
///
/// # Notes
///
/// 702.155a: the turn it entered restriction is met by the chapter trigger itself (714.2b):
/// on entry the lore count is the chosen number, so only a chapter whose number is exactly
/// that count reaches it. A chapter ability triggered later by a `PutCounters` of exactly its
/// number is not restricted, as the rule requires. 702.155b/714.3a: the choice of a number
/// from one to the final chapter number is made before the Saga enters (614.12a), through the
/// same `as_enters` choice as devour and amplify; the Saga enters with that many lore
/// counters (`chosen.count()`, "what was chosen as this entered"). The final chapter number
/// is read from the entering Saga's characteristics when the choice is asked.
#[must_use]
pub fn read_ahead() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.155/read-ahead");

fn abilities() -> Vec<terms::Modification> {
    modifications![as_enters(YOU.choose_number()).then(|chosen| enters_with(chosen.count() * LORE)),]
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::terms;

    use super::read_ahead;

    #[test]
    fn read_ahead_ability_matches_its_definition() {
        assert_eq!(read_ahead().id, terms::KeywordId("702.155/read-ahead"));
        assert_eq!(
            read_ahead().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::MoveToZone>(),
                change: terms::Change::Modify {
                    holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
                    when: crate::card_text::zone_is(crate::BATTLEFIELD).of(events::MoveToZone::TO),
                    modification: terms::EnteringModification::AsEnters {
                        choice: Box::new(terms::EnteringChoice::ChooseNumber),
                        then: Box::new(terms::EnteringModification::EntersWithCounters(
                            terms::CounterAmount {
                                count: terms::Amount::ChosenAsEntersCount,
                                kind: crate::LORE,
                            },
                        )),
                    },
                },
            })]
        );
    }
}
