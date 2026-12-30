use crate::logic;
use crate::terms;

pub fn per<E: logic::Event>(
    restriction: logic::CantRestriction<E>,
    id: logic::RestrictionId,
) -> terms::Modification {
    logic::EventRule {
        event: restriction.event,
        holder: restriction.subject.into(),
    }
    .forbid(restriction.condition)
    .citing(id)
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::events;
    use crate::logic;

    use super::per;

    #[test]
    fn test_usage() {
        let id = logic::RestrictionId::rule("test/cant-restriction-per");
        let restriction = logic::CantRestriction::<events::Destroy>::from_roles(
            events::Destroy::PERMANENT,
            events::Destroy::CAUSE,
        );
        let written = logic::EventRule::new::<events::Destroy>(events::Destroy::PERMANENT)
            .forbid(card_text::always())
            .citing(id);
        assert_eq!(per(restriction, id), written);
    }
}
