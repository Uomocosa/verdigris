use crate::prelude::*;

/// 702.84a Unearth is an activated ability that functions while the card with unearth is in a
/// graveyard.
///
/// “Unearth [cost]” means “[Cost]: Return this card from your graveyard to the
/// battlefield. It gains haste. Exile it at the beginning of the next end step. If it would leave
/// the battlefield, exile it instead of putting it anywhere else. Activate only as a sorcery.”
///
/// # Notes
///
/// 400.7j: the follow-up names the NEW object the card became on the battlefield, not the graveyard
/// card entity. 603.7c: when the delayed ability fires, that object is supplied again as the
/// effect's object, so "exile it" finds the same permanent. 611.2a: the haste and exile-instead
/// grants state no duration, so they last until the end of the game; 400.7 ends them for this
/// object when it leaves the battlefield. 603.7b: "the next end step" is the controller's next end
/// step under 603.7's controller gate; unearth is sorcery speed, so it is always that turn.
#[must_use]
pub fn unearth(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.84/unearth");

const EXILE_INSTEAD_ID: terms::KeywordId = terms::KeywordId("702.84a/exile-instead");

fn exile_instead_abilities() -> Vec<terms::Modification> {
    modifications![
        if_(THIS)
            .would(logic::Definition::<events::PutIntoGraveyard>::event::<
                events::PutIntoGraveyard,
            >())
            .instead(exile(THIS))
            .modification,
        if_(THIS)
            .would(logic::Definition::<events::PutIntoZone>::event::<
                events::PutIntoZone,
            >())
            .when(
                logic::Condition::InZone(
                    terms::ZoneName::Battlefield,
                    events::PutIntoZone::OBJECT.controller(),
                )
                .of(events::PutIntoZone::OBJECT),
            )
            .instead(exile(THIS))
            .modification,
    ]
}

fn exile_instead() -> logic::Keyword {
    logic::Keyword::from_plain(EXILE_INSTEAD_ID, exile_instead_abilities)
}

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        activated(
            cost,
            put(THIS).from(GRAVEYARD).into(BATTLEFIELD.under(OWNER)).then(|returned| {
                let it = returned.new_object();
                it.gain(haste()).until_end_of_game()
                    & it.gain(exile_instead()).until_end_of_game()
                    & delayed(at(the_next(END_STEP), move |_| exile(it)))
            }),
        )
        .from(GRAVEYARD)
        .only_as_a_sorcery()
    ]
}
