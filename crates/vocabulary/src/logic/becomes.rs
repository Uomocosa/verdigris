use crate::card_text;
use crate::logic;
use crate::terms;

/// "X becomes Y".
///
/// Y is a designation (`THIS.becomes(SOLVED)`, a one-shot marking) or a type line
/// (`THIS.becomes(ARTIFACT & CREATURE)`, a lasting type change). The receiver decides
/// what the call returns; there is one `becomes` word for both.
pub trait Becomes<Receiver> {
    type Output;

    #[must_use]
    fn becomes(self, receiver: Receiver) -> Self::Output;
}

fn become_types(line: logic::TypeLine) -> terms::Layered {
    let retention = line.becomes_retention();
    terms::Layered::BecomeTypes {
        supertypes: line.supertypes,
        types: line.types,
        subtypes: line.subtypes,
        retention,
    }
}

fn on_this(line: logic::TypeLine, this: terms::This) -> logic::Lasting {
    this.apply(terms::Modification::Characteristic(become_types(line)))
}

fn on_target(line: logic::TypeLine, target: logic::Target) -> logic::Lasting {
    target.apply(terms::Modification::Characteristic(become_types(line)))
}

impl Becomes<terms::This> for terms::Designation {
    type Output = logic::Effect;

    fn becomes(self, receiver: terms::This) -> logic::Effect {
        card_text::becomes(self).object_from(receiver)
    }
}

impl Becomes<logic::Created> for terms::Designation {
    type Output = logic::Effect;

    fn becomes(self, receiver: logic::Created) -> logic::Effect {
        card_text::becomes(self).object_from(receiver)
    }
}

impl Becomes<terms::This> for logic::TypeLine {
    type Output = logic::Lasting;

    fn becomes(self, receiver: terms::This) -> logic::Lasting {
        on_this(self, receiver)
    }
}

impl Becomes<logic::Target> for logic::TypeLine {
    type Output = logic::Lasting;

    fn becomes(self, receiver: logic::Target) -> logic::Lasting {
        on_target(self, receiver)
    }
}

macro_rules! becomes_from_single {
    ($single:ty) => {
        impl Becomes<terms::This> for $single {
            type Output = logic::Lasting;

            fn becomes(self, receiver: terms::This) -> logic::Lasting {
                on_this(logic::TypeLine::from(self), receiver)
            }
        }

        impl Becomes<logic::Target> for $single {
            type Output = logic::Lasting;

            fn becomes(self, receiver: logic::Target) -> logic::Lasting {
                on_target(logic::TypeLine::from(self), receiver)
            }
        }
    };
}

becomes_from_single!(terms::CardType);
becomes_from_single!(terms::SubtypeId);
becomes_from_single!(terms::Supertype);

#[cfg(test)]
mod tests {
    use crate::ARTIFACT;
    use crate::CREATURE;
    use crate::ELEMENTAL;
    use crate::THIS;
    use crate::card_text;
    use crate::creature;
    use crate::logic;
    use crate::terms;

    use super::Becomes;

    #[test]
    fn test_usage() {
        let designation = terms::Designation("test/designation");
        let marked = designation.becomes(THIS);
        assert_eq!(
            marked.kind,
            terms::EffectKind::BecomeDesignation(designation)
        );
        assert_eq!(marked.object, Some(THIS.into()));
        let crewed = (ARTIFACT & CREATURE).becomes(THIS).until_end_of_turn();
        assert_eq!(
            crewed.kind,
            terms::EffectKind::ApplyModification(terms::Modification::Characteristic(
                terms::Layered::BecomeTypes {
                    supertypes: Vec::new(),
                    types: vec![ARTIFACT, CREATURE],
                    subtypes: Vec::new(),
                    retention: terms::BecomeTypesRetention::RetainAll,
                }
            )),
            "205.1b: no creature type named retains all prior types"
        );
        assert_eq!(crewed.object, Some(THIS.into()));
        let land = card_text::target(1, creature());
        let awakened = (ELEMENTAL & CREATURE).becomes(land.clone()).for_the_rest_of_the_game();
        assert_eq!(
            awakened.kind,
            terms::EffectKind::ApplyModification(terms::Modification::Characteristic(
                terms::Layered::BecomeTypes {
                    supertypes: Vec::new(),
                    types: vec![CREATURE],
                    subtypes: vec![ELEMENTAL],
                    retention: terms::BecomeTypesRetention::ReplaceCreatureSubtypes,
                }
            )),
            "205.1b: a creature type named replaces existing creature types"
        );
        assert_eq!(awakened.target, Some(land));
        let legendary = (terms::Supertype::Legendary & ELEMENTAL & CREATURE).becomes(THIS);
        assert_eq!(
            legendary.kind,
            terms::EffectKind::ApplyModification(terms::Modification::Characteristic(
                terms::Layered::BecomeTypes {
                    supertypes: vec![terms::Supertype::Legendary],
                    types: vec![CREATURE],
                    subtypes: vec![ELEMENTAL],
                    retention: terms::BecomeTypesRetention::ReplaceCreatureSubtypes,
                }
            )),
            "205.1: a supertype named in the line is part of the type change"
        );
        let single: logic::Lasting = CREATURE.becomes(THIS);
        assert_eq!(
            single.kind,
            terms::EffectKind::ApplyModification(terms::Modification::Characteristic(
                terms::Layered::BecomeTypes {
                    supertypes: Vec::new(),
                    types: vec![CREATURE],
                    subtypes: Vec::new(),
                    retention: terms::BecomeTypesRetention::RetainAll,
                }
            )),
            "a single card type works alone"
        );
    }
}
