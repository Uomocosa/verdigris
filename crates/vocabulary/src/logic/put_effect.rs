use crate::logic;
use crate::terms;

/// A `put(x).into(ZONE)` effect under construction (400.3, 400.6).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PutEffect {
    pub object: logic::PutObject,
}

impl PutEffect {
    /// 400.3. If an object would go to any library, graveyard, or hand other than its owner’s,
    /// it goes to its owner’s corresponding zone.
    #[must_use]
    pub fn into(self, zone: terms::ZoneName) -> logic::Effect {
        let (target, object) = match self.object {
            logic::PutObject::Target(found) => (Some(found), None),
            logic::PutObject::Arg(reference) => (None, Some(reference)),
        };
        logic::Effect {
            kind: terms::EffectKind::PutIntoZone {
                zone,
                under: terms::arg_ref::OWNER,
                counters: Vec::new(),
            },
            follow_ups: [None, None, None, None],
            duration: terms::Duration::Instant,
            target,
            affected: None,
            may: None,
            object,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::card_text;
    use crate::creature;
    use crate::logic;
    use crate::terms;

    use super::PutEffect;

    #[test]
    fn test_usage() {
        let effect = PutEffect {
            object: logic::PutObject::Target(card_text::target(1, creature())),
        }
        .into(HAND.into());
        assert_eq!(
            effect.kind,
            terms::EffectKind::PutIntoZone {
                zone: HAND.into(),
                under: terms::arg_ref::OWNER,
                counters: Vec::new(),
            }
        );
        assert_eq!(effect.target, Some(card_text::target(1, creature())));
        assert_eq!(effect.object, None);
        let from_role = PutEffect {
            object: logic::PutObject::Arg(terms::ArgRef::TriggerArg(terms::ArgId(
                "603.6c/leave-the-battlefield/new-object",
            ))),
        }
        .into(HAND.into());
        assert!(from_role.target.is_none());
        assert!(from_role.object.is_some());
    }
}
