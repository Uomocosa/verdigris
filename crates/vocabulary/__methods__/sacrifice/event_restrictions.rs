use crate::card_text;
use crate::events;
use crate::terms;

pub fn event_restrictions() -> Vec<terms::Restriction> {
    vec![
        events::sacrifice::NOT_A_PERMANENT
            .restriction(card_text::has::<terms::OnBattlefield>().of(events::Sacrifice::PERMANENT)),
    ]
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::events;
    use crate::terms;

    use super::event_restrictions;

    #[test]
    fn test_usage() {
        let restrictions = event_restrictions();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, events::sacrifice::NOT_A_PERMANENT);
        assert_eq!(
            restrictions[0].condition,
            card_text::has::<terms::OnBattlefield>().of(events::Sacrifice::PERMANENT)
        );
    }
}
