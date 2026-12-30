use crate::rules;
use magic_vocabulary::logic;

pub fn reads_total_lost(performer: &rules::EffectPerformer, effect: &logic::Effect) -> bool {
    performer.kind_reads_total(&effect.kind)
        || effect.follow_ups.iter().flatten().any(|kind| performer.kind_reads_total(kind))
        || effect.then.as_deref().is_some_and(|next| performer.reads_total_lost(next))
}

#[cfg(test)]
mod tests {
    use crate::rules;
    use magic_vocabulary::card_text;
    use magic_vocabulary::logic;

    use super::reads_total_lost;

    #[test]
    fn test_usage() {
        let performer = &rules::EffectPerformer;
        let gaining = card_text::gain_life(logic::LifeLost.total());
        assert!(reads_total_lost(performer, &gaining));
        let fixed = card_text::gain_life(2);
        assert!(!reads_total_lost(performer, &fixed));
    }
}
