use crate::card_text;
use crate::logic;
use crate::terms;

pub fn controlled_by_target(
    target: logic::Target,
    base: u32,
    targets: &mut Vec<logic::Target>,
) -> logic::Condition {
    let found = targets.iter().position(|known| *known == target);
    let offset = found.map_or(0, |index| {
        targets.iter().take(index).map(|known| known.count).sum::<u32>()
    });
    if found.is_some() {
        return card_text::points_to::<terms::Controller>(terms::ArgRef::ChosenTargetPlayer(
            base.saturating_add(offset),
        ));
    }
    if targets.is_empty() {
        targets.push(target);
        return card_text::points_to::<terms::Controller>(terms::ArgRef::ChosenTargetPlayer(base));
    }
    logic::Condition::ControlledByTarget(Box::new(target))
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::controlled_by_target;

    #[test]
    fn test_usage() {
        let target = card_text::target(1, card_text::player());
        let mut targets = Vec::new();
        let first = controlled_by_target(target.clone(), 0, &mut targets);
        assert_eq!(targets, vec![target.clone()]);
        assert_eq!(
            first,
            card_text::points_to::<terms::Controller>(terms::ArgRef::ChosenTargetPlayer(0))
        );
        let repeat = controlled_by_target(target, 0, &mut targets);
        assert_eq!(repeat, first);
        let other = card_text::target_up_to(1, card_text::player());
        let second = controlled_by_target(other.clone(), 0, &mut targets);
        assert_eq!(
            second,
            logic::Condition::ControlledByTarget(Box::new(other))
        );
    }
}
