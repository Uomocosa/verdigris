use crate::logic;
use crate::terms;

#[must_use]
pub fn copy(object: impl Into<terms::ArgRef>) -> CopyOf {
    CopyOf {
        object: object.into(),
        except: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CopyOf {
    object: terms::ArgRef,
    except: Option<terms::KeywordId>,
}

impl CopyOf {
    #[must_use]
    pub const fn except(mut self, keyword: &logic::Keyword) -> Self {
        self.except = Some(keyword.id);
        self
    }

    const fn with_count(self, count: terms::Amount) -> logic::Effect {
        logic::Effect {
            kind: terms::EffectKind::CopySpell {
                count,
                except: self.except,
            },
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target: None,
            affected: None,
            may: None,
            object: Some(self.object),
        }
    }
}

impl From<CopyOf> for logic::Effect {
    fn from(copy: CopyOf) -> Self {
        copy.with_count(terms::Amount::Fixed(1))
    }
}

impl std::ops::Mul<terms::Amount> for CopyOf {
    type Output = logic::Effect;

    fn mul(self, count: terms::Amount) -> logic::Effect {
        self.with_count(count)
    }
}

impl std::ops::BitAnd<logic::Effect> for CopyOf {
    type Output = logic::Effect;

    fn bitand(self, next: logic::Effect) -> Self::Output {
        self.with_count(terms::Amount::Fixed(1)) & next
    }
}
