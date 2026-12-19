use crate::prelude::*;

/// 702.151a
///
/// Reconfigure represents two activated abilities. Reconfigure [cost] means “[Cost]:
/// Attach this permanent to another target creature you control. Activate only as a sorcery” and
/// “[Cost]: Unattach this permanent. Activate only if this permanent is attached to a creature and
/// only as a sorcery.”
///
/// # See also
///
/// 702.151b Attaching an Equipment with reconfigure to another creature causes the Equipment to
/// stop being a creature until it becomes unattached from that creature.
///
/// # Notes
///
/// The “stop being a creature” effect is not a static ability here: 702.151b creates it at the
/// moment the Equipment becomes attached, so it continues even if the Equipment loses reconfigure
/// while attached (Scryfall ruling 2022-02-18, Rabbit Battery) and ends when it becomes unattached.
/// That effect lives in its rule file (`r702_151b_reconfigure_stops_being_a_creature`), with
/// duration `UntilUnattached`. The unattach half’s “only if this permanent is attached to a
/// creature” is `count(creature() & equipped()).is(at_least(1))`: the equipped viewpoint is the
/// creature this permanent is attached to.
#[must_use]
pub fn reconfigure(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.151a/reconfigure");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        activated(
            cost,
            attach(THIS).to(target(1, another_creature() & controlled_by(YOU)))
        )
        .only_as_a_sorcery(),
        activated(cost, detach(THIS))
            .only_as_a_sorcery()
            .only_if(count(creature() & logic::Filter::equipped()).is(at_least(1))),
    ]
}
