use crate::Waiting;
use crate::basic::structs::GuestQuestion;

pub fn questions_of(waiting: &Waiting) -> Vec<GuestQuestion> {
    waiting
        .questions
        .iter()
        .map(|pending| GuestQuestion {
            player: u32::try_from(pending.player.to_bits()).unwrap_or_default(),
            count: pending.count,
            among: pending
                .among
                .iter()
                .map(|entity| u32::try_from(entity.to_bits()).unwrap_or_default())
                .collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::Waiting;
    use crate::basic::structs::PendingQuestion;
    use magic_vocabulary::terms;

    use super::questions_of;

    #[test]
    fn test_usage() {
        let waiting = Waiting {
            questions: vec![PendingQuestion {
                player: terms::PlayerId(Entity::from_bits(2)),
                count: 1,
                among: vec![Entity::from_bits(10)],
            }],
        };
        let questions = questions_of(&waiting);
        assert_eq!(questions.len(), 1);
        assert_eq!(questions.first().map(|question| question.player), Some(2));
    }
}
