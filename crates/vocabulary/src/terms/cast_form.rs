use std::borrow::Cow;

use crate::CREATURE_TYPES;
use crate::logic;
use crate::terms;

/// 601.2b
///
/// If the spell is modal, the player announces the mode choice (see rule 700.2). If the
/// player wishes to splice any cards onto the spell (see rule 702.47), they reveal those cards in
/// their hand. If the spell has alternative or additional costs that will be paid as it’s being
/// cast such as buyback or kicker costs (see rules 118.8 and 118.9), the player announces their
/// intentions to pay any or all of those costs (see rule 601.2f). A player can’t apply two
/// alternative methods of casting or two alternative costs to a single spell. If the spell has a
/// variable cost that will be paid as it’s being cast (such as an {X} in its mana cost; see rule
/// 107.3), the player announces the value of that variable. If the value of that variable is
/// defined in the text of the spell by a choice that player would make later in the announcement
/// or resolution of the spell, that player makes that choice at this time instead of that later
/// time. If a cost that will be paid as the spell is being cast includes hybrid mana symbols, the
/// player announces the nonhybrid equivalent cost they intend to pay. If a cost that will be paid
/// as the spell is being cast includes Phyrexian mana symbols, the player announces whether they
/// intend to pay 2 life or a corresponding colored mana cost for each of those symbols.
/// Previously made choices (such as choosing to cast a spell with flashback from a graveyard or
/// choosing to cast a creature with morph face down) may restrict the player’s options when
/// making these choices.
///
/// # See also
///
/// 118.9a Only one alternative cost can be applied to any one spell as it’s being cast. The
/// controller of the spell announces their intentions to pay that cost as described in rule
/// 601.2b.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CastForm {
    /// 601.2a: the card as printed, for its mana cost.
    #[default]
    Normal,
    /// 118.9: an alternative cost, named by the keyword that grants it (flashback, 702.34a;
    /// warp, 702.185a; ...) and by which instance of that keyword grants it (702.152b:
    /// each blitz instance refers only to its own payment). The cost data stays in that
    /// keyword's parameters (`terms::ActionCost`).
    Alternative(terms::KeywordId, u32),
    /// 702.37a: cast face down as a 2/2 creature with no text, no name, no subtypes, and no mana
    /// cost, named by the face-down ability that grants it (morph, 702.37a). The {3} is an
    /// alternative cost (702.37c), and the considered characteristics are the ones that ability
    /// lists (708.4, 601.3e).
    FaceDown(terms::KeywordId),
    /// 702.103a: cast bestowed, named by the keyword that grants it (bestow, 702.103a). The
    /// cost is that keyword's casting-cost ability; the spell
    /// becomes an Aura enchantment with enchant creature as it is put on the stack (702.103b),
    /// and only its characteristics as modified by bestow are evaluated to determine if it
    /// can be cast (702.103d, 601.3e).
    Bestowed(terms::KeywordId),
    /// 702.146a: cast transformed, named by the keyword that grants it (disturb,
    /// 702.146a, or `more_than_meets_the_eye`, 702.162a). The cost is an alternative-cost
    /// ability of that keyword; the spell is put on the stack
    /// with its back face up (712.11a) and has only the characteristics of its back
    /// face (712.8c), and a resolving permanent spell enters with its back face up
    /// (702.146b, 712.13).
    BackFace(terms::KeywordId),
    /// 702.140a: cast for its mutate cost, named by the keyword that grants it (mutate,
    /// 702.140a). The cost is that keyword's casting-cost ability; the spell becomes a
    /// mutating creature spell and targets a non-Human creature with the same owner as
    /// this spell. The keyword writes that target on its alternative cost
    /// (`ActionCost::target`, 601.2c), read by `mutate_target`; the considered
    /// definition is the printed card, unchanged (a mutating spell's types do not
    /// change, and it has no enchant ability to borrow a target from).
    Mutating(terms::KeywordId),
    /// 702.160a: cast prototyped, named by the keyword that grants it (prototype,
    /// 702.160a). The cost says prototyped on itself; the alternative power and
    /// toughness stay in that keyword's parameters (`terms::PrototypeAbility`); the
    /// considered definition uses only the alternative mana cost, power and toughness
    /// (718.3a–b), and prototyped is a state on the spell (`terms::Prototyped`)
    /// carried to the permanent it becomes (718.3b).
    Prototype(terms::KeywordId),
    /// 709.3a: cast as one half of a split card, named by the half (`Face::Front`
    /// is the left half, `Face::Back` the right). Only the chosen half is evaluated
    /// to see if it can be cast and only that half is put on the stack (709.3a–b), so
    /// the considered definition is that half alone.
    SplitHalf(terms::Face),
    /// 702.102a: cast both halves of a split card with fuse from hand, announced as this
    /// form itself (no keyword id is decoded for it, as for `SplitHalf`; fuse is a choice
    /// before putting the card on the stack, not an alternative cost). The resulting
    /// fused split spell has the combined characteristics of its two halves
    /// (702.102b, 709.4d), so the considered definition is the halves combined and
    /// the total cost includes each half’s mana cost (702.102c).
    Fused,
}

impl CastForm {
    /// 601.3e: the definition whose characteristics are considered to determine if the
    /// card is legal to cast in this form. `Normal` and `Alternative` give the printed card
    /// (118.9c: "An alternative cost doesn’t change a spell’s mana cost, only what its
    /// controller has to pay to cast it"); `FaceDown` gives the definition the face-down
    /// ability lists (708.4: “effects that care about the characteristics of a spell will
    /// see only the face-down spell’s characteristics”); `Bestowed` gives the printed card
    /// as bestow modifies it (702.103d: “only its characteristics as modified by the bestow
    /// ability are evaluated”): no longer a creature, an Aura enchantment with enchant
    /// creature and no power/toughness (702.103b, 208.3); `Prototype` gives the printed card
    /// with only its alternative set (718.3a: “use only its alternative power, toughness, and
    /// mana cost when evaluating those characteristics to see if it can be cast”).
    /// A card whose text-changing ability (`terms::TextChange`, 612) names this form's
    /// alternative cost gives the printed card with its text changed (702.96a “replacing all
    /// instances of the word ‘target’ with the word ‘each’”, 702.148a “removing all text found
    /// within square brackets”): the spell on the stack has the changed text, the printed card
    /// does not. A cleave card cast any other way keeps its bracketed text, with the bracket
    /// marker stripped. A later
    /// form (a back face, 712.11c; a split half, 709.3a) will give its own definition here,
    /// and legality, listing and the cast all read it through this one seam.
    #[must_use]
    pub fn considered_definition<'definition>(
        &self,
        printed: &'definition logic::CardDefinition,
    ) -> Cow<'definition, logic::CardDefinition> {
        match self {
            Self::Normal | Self::Alternative(..) if printed.is_split() => {
                Cow::Owned(combined_definition(printed))
            }
            Self::Normal | Self::Alternative(..) => self.changed_text_definition(printed),
            Self::SplitHalf(face) => Cow::Owned(split_half_definition(printed, *face)),
            Self::Fused => Cow::Owned(combined_definition(printed)),
            Self::BackFace(_) => Cow::Owned(back_face_definition(printed)),
            Self::Bestowed(id) => Cow::Owned(bestowed_definition(printed, *id)),
            Self::Mutating(_) => Cow::Borrowed(printed),
            Self::Prototype(id) => {
                printed.prototype_ability(*id).map_or(Cow::Borrowed(printed), |ability| {
                    Cow::Owned(ability.prototyped_definition(printed))
                })
            }
            Self::FaceDown(id) => {
                printed.face_down_ability(*id).map_or(Cow::Borrowed(printed), |ability| {
                    Cow::Owned(ability.face_down_definition())
                })
            }
        }
    }

    /// The printed card with every text change this form applies (612): a change whose
    /// paid cost this form names, and every bracket-removing change (paid or not, so a
    /// cleave card cast any other way keeps its bracketed text with the marker stripped).
    fn changed_text_definition<'definition>(
        &self,
        printed: &'definition logic::CardDefinition,
    ) -> Cow<'definition, logic::CardDefinition> {
        let changes: Vec<(terms::TextChange, bool)> = printed
            .text_changes()
            .into_iter()
            .map(|change| {
                let paid = text_change_paid(&change, self);
                (change, paid)
            })
            .filter(|(change, paid)| {
                *paid || change.change == terms::TextChangeKind::RemoveAllInSquareBrackets
            })
            .collect();
        if changes.is_empty() {
            Cow::Borrowed(printed)
        } else {
            let mut rewritten = printed.clone();
            for (change, paid) in &changes {
                apply_text_change(&mut rewritten, change, *paid);
            }
            Cow::Owned(rewritten)
        }
    }

    /// The keyword that grants this form, if any: `None` for `Normal`, `SplitHalf` and
    /// `Fused` (702.102a: fuse is announced as the fused form itself, not decoded by
    /// comparing a keyword id), the keyword id for `Alternative`, `FaceDown`,
    /// `Bestowed`, `BackFace` and `Prototype`.
    #[must_use]
    pub const fn keyword_id(&self) -> Option<terms::KeywordId> {
        match self {
            Self::Normal | Self::SplitHalf(_) | Self::Fused => None,
            Self::Alternative(keyword, _)
            | Self::FaceDown(keyword)
            | Self::Bestowed(keyword)
            | Self::BackFace(keyword)
            | Self::Prototype(keyword)
            | Self::Mutating(keyword) => Some(*keyword),
        }
    }

    /// The form an announced alternative cost on a spell of this printed card is: `FaceDown`
    /// when the cost's keyword is a face-down ability (702.37c: morph's {3} "follows the rules
    /// for paying alternative costs"), `Bestowed` when the cost's keyword is bestow
    /// (702.103b: the spell cast bestowed becomes an Aura spell), `Alternative` otherwise.
    /// This is the one decode from the one announced-form memory
    /// (`stack::CastWithAlternativeCost`). A cost that says transformed or converted
    /// on itself is the back-face form, bestow's says bestowed on itself, and mutate's
    /// says mutating on itself (702.140a); none is decoded by comparing keyword ids.
    #[must_use]
    pub fn for_alternative_cost(
        printed: &logic::CardDefinition,
        id: terms::KeywordId,
        instance: u32,
    ) -> Self {
        if let Some(kind) = alternative_cost_form(printed, id, instance)
            && kind != terms::CastFormKind::Alternative
        {
            match kind {
                terms::CastFormKind::FaceDown => Self::FaceDown(id),
                terms::CastFormKind::Bestowed => Self::Bestowed(id),
                terms::CastFormKind::Transformed | terms::CastFormKind::Converted => {
                    Self::BackFace(id)
                }
                terms::CastFormKind::Mutating => Self::Mutating(id),
                terms::CastFormKind::Prototype => Self::Prototype(id),
                terms::CastFormKind::Alternative => Self::Alternative(id, instance),
            }
        } else {
            Self::Alternative(id, instance)
        }
    }

    /// 702.140a: the target a `Mutating` form requires, as the mutate keyword wrote
    /// it on its alternative cost (`ActionCost::target`, 601.2c: “targets a
    /// non-Human creature with the same owner as this spell”); `None` for every
    /// other form, and for a mutating form whose keyword wrote no target.
    #[must_use]
    pub fn mutate_target(&self, printed: &logic::CardDefinition) -> Option<logic::Target> {
        match self {
            Self::Mutating(id) => alternative_cost_of(printed, *id, 0)
                .and_then(|cost| cost.target)
                .map(|target| *target),
            Self::Normal
            | Self::Alternative(..)
            | Self::Bestowed(_)
            | Self::BackFace(_)
            | Self::Prototype(_)
            | Self::SplitHalf(_)
            | Self::FaceDown(_)
            | Self::Fused => None,
        }
    }

    /// 702.37a: the face-down ability named by a `FaceDown` form on this printed card.
    #[must_use]
    pub fn face_down_ability(
        &self,
        printed: &logic::CardDefinition,
    ) -> Option<terms::FaceDownAbility> {
        match self {
            Self::FaceDown(id) => printed.face_down_ability(*id),
            Self::Normal
            | Self::Alternative(..)
            | Self::Bestowed(_)
            | Self::BackFace(_)
            | Self::Mutating(_)
            | Self::Prototype(_)
            | Self::SplitHalf(_)
            | Self::Fused => None,
        }
    }
}

/// The casting form the alternative cost `instance` of the keyword `id` on this
/// printed card says (`ActionCost::form`), if that cost is on the card.
fn alternative_cost_form(
    printed: &logic::CardDefinition,
    id: terms::KeywordId,
    instance: u32,
) -> Option<terms::CastFormKind> {
    alternative_cost_of(printed, id, instance).map(|cost| cost.form)
}

/// The alternative cost `instance` of the keyword `id` on this printed card, if that
/// cost is on the card.
fn alternative_cost_of(
    printed: &logic::CardDefinition,
    id: terms::KeywordId,
    instance: u32,
) -> Option<terms::ActionCost> {
    logic::Keyword::instances_in_order(printed.keywords().collect())
        .into_iter()
        .find(|(keyword, current)| keyword.id == id && *current == instance)
        .and_then(|(keyword, current)| keyword.alternative_cost_with_instance(current))
}

/// 712.8c: the printed card with its back face up, for a card cast transformed. A
/// single-faced card has no back to turn to, so it stays as printed.
fn back_face_definition(printed: &logic::CardDefinition) -> logic::CardDefinition {
    let mut back = printed.clone();
    back.set_up(terms::Face::Back);
    back
}

/// 702.103b: the printed card as bestow modifies it. “It becomes an Aura enchantment and
/// gains enchant creature”: the types, subtype and gained ability are read from what the
/// keyword wrote (`if_(cost_of(ID).was_paid()).becomes(ENCHANTMENT & AURA)
/// .gains(enchant(creature()))`). What 702.103b says beyond that line stays derived here:
/// it is no longer a creature (its creature subtypes go with the creature type, 205.1a)
/// and, not a creature, it has no power/toughness (208.3). Its mana cost is unchanged
/// (118.9c), so its mana value is the printed one.
fn bestowed_definition(
    printed: &logic::CardDefinition,
    id: terms::KeywordId,
) -> logic::CardDefinition {
    let mut bestowed = printed.clone();
    bestowed.type_line.types.retain(|card_type| *card_type != terms::CardType::Creature);
    bestowed.type_line.subtypes.retain(|subtype| !CREATURE_TYPES.contains(subtype));
    bestowed.power_toughness = None;
    for continuous in printed.keyword_continuous_abilities() {
        if paid_cost_of(continuous.as_long_as.as_ref()) != Some(id) {
            continue;
        }
        let terms::Modification::Characteristic(layered) = &continuous.modification else {
            continue;
        };
        match layered {
            terms::Layered::BecomeTypes {
                types, subtypes, ..
            } => {
                for card_type in types {
                    if !bestowed.type_line.types.contains(card_type) {
                        bestowed.type_line.types.push(*card_type);
                    }
                }
                for subtype in subtypes {
                    if !bestowed.type_line.subtypes.contains(subtype) {
                        bestowed.type_line.subtypes.push(*subtype);
                    }
                }
            }
            terms::Layered::GainKeyword(keyword) => {
                if !bestowed.keywords().any(|held| &held == keyword) {
                    bestowed.text.push(logic::Ability::from(keyword.clone()));
                }
            }
            terms::Layered::GainAbilities(abilities) => {
                for ability in abilities {
                    bestowed.text.push(ability.clone());
                }
            }
            _ => {}
        }
    }
    bestowed
}

/// The paid cost `condition` names (702.103a: `cost_of(ID).was_paid()`), if it is one.
fn paid_cost_of(condition: Option<&logic::Condition>) -> Option<terms::KeywordId> {
    fn find(condition: &logic::Condition) -> Option<terms::KeywordId> {
        match condition {
            logic::Condition::PaidAlternativeCost(id, _) => Some(*id),
            logic::Condition::All(conditions) | logic::Condition::Any(conditions) => {
                conditions.iter().find_map(find)
            }
            logic::Condition::Of(_, inner)
            | logic::Condition::Not(inner)
            | logic::Condition::Bracketed(inner)
            | logic::Condition::CountOf(inner, _) => find(inner),
            _ => None,
        }
    }
    condition.and_then(find)
}

/// 709.3a: the half being cast, alone. On the stack only the characteristics of the
/// half being cast exist (709.3b). A split card with a shared type line shares its
/// types and subtypes into each half (709.5a). A card that is not a split card has no
/// half to cast, so it stays as printed.
fn split_half_definition(
    printed: &logic::CardDefinition,
    face: terms::Face,
) -> logic::CardDefinition {
    let logic::CardDefinition::Split {
        left,
        right,
        shared_type_line,
    } = printed
    else {
        return printed.clone();
    };
    let mut half = match face {
        terms::Face::Front => (**left).clone(),
        terms::Face::Back => (**right).clone(),
    };
    if let Some(shared) = shared_type_line {
        half.type_line = shared.clone();
    }
    logic::CardDefinition::Single(half)
}

/// 709.4/702.102b: the two halves combined — in every zone except the stack (709.4),
/// and for a fused split spell on the stack too (709.4d). The mana cost is the
/// combined mana costs of the halves (709.4b); the card has each type specified on
/// either half and each ability in either half’s text box (709.4c). The single name
/// is the left half’s: a split card has two names (709.4a), which `names()` lists;
/// characteristics carry one name, as they do for a double-faced card’s up face.
fn combined_definition(printed: &logic::CardDefinition) -> logic::CardDefinition {
    let logic::CardDefinition::Split {
        left,
        right,
        shared_type_line,
    } = printed
    else {
        return printed.clone();
    };
    logic::CardDefinition::Single(combined_face(left, right, shared_type_line.as_ref()))
}

fn combined_face(
    left: &logic::CardFace,
    right: &logic::CardFace,
    shared_type_line: Option<&logic::TypeLine>,
) -> logic::CardFace {
    fn union<T: Clone + PartialEq>(left: &[T], right: &[T]) -> Vec<T> {
        let mut combined: Vec<T> = left.to_vec();
        for item in right {
            if !combined.contains(item) {
                combined.push(item.clone());
            }
        }
        combined
    }
    let spell_of = |face: &logic::CardFace| {
        face.text.iter().find_map(|ability| match ability {
            logic::Ability::Spell(effect) => Some((**effect).clone()),
            _ => None,
        })
    };
    let fused_spell = match (spell_of(left), spell_of(right)) {
        (Some(left_spell), Some(right_spell)) => Some(fused_effect(&left_spell, &right_spell)),
        (left_spell, right_spell) => left_spell.or(right_spell),
    };
    let mut text: Vec<logic::Ability> = Vec::new();
    let mut spell_emitted = false;
    for ability in left.text.iter().chain(right.text.iter()) {
        if matches!(ability, logic::Ability::Spell(_)) {
            if spell_emitted {
                continue;
            }
            spell_emitted = true;
            if let Some(spell) = &fused_spell {
                text.push(logic::Ability::Spell(Box::new(spell.clone())));
            }
        } else {
            text.push(ability.clone());
        }
    }
    logic::CardFace {
        name: left.name.clone(),
        cost: left.cost.increased_by(right.cost),
        stated_colors: union(&left.stated_colors, &right.stated_colors),
        type_line: shared_type_line.cloned().unwrap_or_else(|| logic::TypeLine {
            supertypes: union(&left.type_line.supertypes, &right.type_line.supertypes),
            types: union(&left.type_line.types, &right.type_line.types),
            subtypes: union(&left.type_line.subtypes, &right.type_line.subtypes),
        }),
        power_toughness: left.power_toughness.or(right.power_toughness),
        loyalty: left.loyalty.or(right.loyalty),
        lit_up: union(&left.lit_up, &right.lit_up),
        text,
        added_keywords: union(&left.added_keywords, &right.added_keywords),
    }
}

/// 702.102d: a fused spell’s effect is the left half’s effect with the right half’s
/// effect as its `then` follow-up, after the left half’s own follow-ups and its own
/// `then` chain (`chain_after`): resolution performs one instruction, settles, then
/// the next, so the right half sees what the left half did. Each half keeps its own
/// target, affected, object and may slots: casting asks a target for each half that
/// has one, in order (601.2c), and resolution takes them in the same order.
fn fused_effect(left: &logic::Effect, right: &logic::Effect) -> logic::Effect {
    chain_after(left.clone(), right.clone())
}

fn chain_after(mut head: logic::Effect, tail: logic::Effect) -> logic::Effect {
    match head.then.take() {
        Some(then) => head.then = Some(Box::new(chain_after(*then, tail))),
        None => head.then = Some(Box::new(tail)),
    }
    head
}

/// Whether `change`'s paid cost (702.96a, 702.148a) is the alternative cost this form
/// announces: its condition names a keyword instance, and only `Alternative` for that
/// instance pays it. A change naming no paid cost always applies.
fn text_change_paid(change: &terms::TextChange, form: &CastForm) -> bool {
    match (change.paid_cost(), form) {
        (Some((id, instance)), CastForm::Alternative(form_id, form_instance)) => {
            *form_id == id && (*form_instance == instance || instance == terms::ANY_INSTANCE)
        }
        (Some(_), _) => false,
        (None, _) => true,
    }
}

/// 702.96a: every “target” becomes “each” over the same filter, so the spell requires no
/// targets (702.96b) and its instructions apply to each object the filter names when it
/// resolves. 702.148a: with its square brackets resolved for a spell on the stack — cast
/// for its cleave cost (`paid`) the bracketed text is removed, cast any other way it is kept
/// with the bracket marker stripped. A Scryfall ruling (2021-11-19) states the cleave spell
/// “doesn't have any of the text in square brackets while it's on the stack”.
fn apply_text_change(
    definition: &mut logic::CardDefinition,
    change: &terms::TextChange,
    paid: bool,
) {
    match change.change {
        terms::TextChangeKind::ReplaceAllTargetWithEach => {
            rewrite_spell_abilities(definition, overload_effect);
        }
        terms::TextChangeKind::RemoveAllInSquareBrackets => {
            rewrite_spell_abilities(definition, |effect| {
                cleave_effect(effect, paid, &change.when)
            });
        }
    }
}

fn rewrite_spell_abilities(
    definition: &mut logic::CardDefinition,
    rewrite: impl Fn(logic::Effect) -> logic::Effect,
) {
    fn rewrite_face(face: &mut logic::CardFace, rewrite: &impl Fn(logic::Effect) -> logic::Effect) {
        for ability in &mut face.text {
            if let logic::Ability::Spell(effect) = ability {
                **effect = rewrite((**effect).clone());
            }
        }
    }
    match definition {
        logic::CardDefinition::Single(face) => rewrite_face(face, &rewrite),
        logic::CardDefinition::DoubleFaced { front, back, .. } => {
            rewrite_face(front, &rewrite);
            rewrite_face(back, &rewrite);
        }
        logic::CardDefinition::Split { left, right, .. } => {
            rewrite_face(left, &rewrite);
            rewrite_face(right, &rewrite);
        }
    }
}

fn overload_effect(effect: logic::Effect) -> logic::Effect {
    let logic::Effect {
        kind,
        follow_ups,
        then,
        target,
        affected,
        duration,
        may,
        object,
    } = effect;
    let kind = overload_kind(kind);
    let (kind, target) = match target {
        Some(target) => (terms::EffectKind::Each(target.filter, Box::new(kind)), None),
        None => (kind, None),
    };
    logic::Effect {
        kind,
        follow_ups: follow_ups.map(|kind| kind.map(overload_kind)),
        then: then.map(|then| Box::new(overload_effect(*then))),
        target,
        affected,
        duration,
        may,
        object,
    }
}

fn overload_kind(kind: terms::EffectKind) -> terms::EffectKind {
    match kind {
        terms::EffectKind::Each(filter, inner) => {
            terms::EffectKind::Each(filter, Box::new(overload_kind(*inner)))
        }
        terms::EffectKind::ForEachPlayers { players, effect } => {
            terms::EffectKind::ForEachPlayers {
                players,
                effect: Box::new(overload_effect(*effect)),
            }
        }
        terms::EffectKind::ForEachObjects { filter, effect } => terms::EffectKind::ForEachObjects {
            filter,
            effect: Box::new(overload_effect(*effect)),
        },
        terms::EffectKind::Conditional {
            when,
            then,
            otherwise,
        } => terms::EffectKind::Conditional {
            when,
            then: Box::new(overload_kind(*then)),
            otherwise: Box::new(overload_kind(*otherwise)),
        },
        terms::EffectKind::MayOrElse { then, otherwise } => terms::EffectKind::MayOrElse {
            then: Box::new(overload_effect(*then)),
            otherwise: Box::new(overload_effect(*otherwise)),
        },
        terms::EffectKind::Modes(mut modes) => {
            modes.modes = modes.modes.into_iter().map(overload_effect).collect();
            terms::EffectKind::Modes(modes)
        }
        terms::EffectKind::CreateDelayedTrigger(mut triggered) => {
            triggered.effect = overload_effect(triggered.effect);
            terms::EffectKind::CreateDelayedTrigger(triggered)
        }
        other => other,
    }
}

fn cleave_effect(effect: logic::Effect, paid: bool, was_paid: &logic::Condition) -> logic::Effect {
    let logic::Effect {
        kind,
        follow_ups,
        then,
        target,
        affected,
        duration,
        may,
        object,
    } = effect;
    let target = target.map(|target| logic::Target {
        filter: cleave_filter(&target.filter, paid),
        when: target.when.map(|when| cleave_condition(when, paid)),
        ..target
    });
    logic::Effect {
        kind: cleave_kind(kind, paid, was_paid),
        follow_ups: follow_ups.map(|kind| kind.map(|kind| cleave_kind(kind, paid, was_paid))),
        then: then.map(|then| Box::new(cleave_effect(*then, paid, was_paid))),
        target,
        affected,
        duration,
        may,
        object,
    }
}

fn cleave_conditional(
    when: logic::Condition,
    then: Box<terms::EffectKind>,
    otherwise: Box<terms::EffectKind>,
    paid: bool,
    was_paid: &logic::Condition,
) -> terms::EffectKind {
    if when == !was_paid.clone() {
        if paid {
            cleave_kind(*otherwise, paid, was_paid)
        } else {
            cleave_kind(*then, paid, was_paid)
        }
    } else {
        terms::EffectKind::Conditional {
            when: cleave_condition(when, paid),
            then: Box::new(cleave_kind(*then, paid, was_paid)),
            otherwise: Box::new(cleave_kind(*otherwise, paid, was_paid)),
        }
    }
}

fn cleave_kind(
    kind: terms::EffectKind,
    paid: bool,
    was_paid: &logic::Condition,
) -> terms::EffectKind {
    match kind {
        terms::EffectKind::Conditional {
            when,
            then,
            otherwise,
        } => cleave_conditional(when, then, otherwise, paid, was_paid),
        terms::EffectKind::Each(filter, inner) => terms::EffectKind::Each(
            cleave_filter(&filter, paid),
            Box::new(cleave_kind(*inner, paid, was_paid)),
        ),
        terms::EffectKind::ForEachPlayers { players, effect } => {
            terms::EffectKind::ForEachPlayers {
                players,
                effect: Box::new(cleave_effect(*effect, paid, was_paid)),
            }
        }
        terms::EffectKind::ForEachObjects { filter, effect } => terms::EffectKind::ForEachObjects {
            filter: cleave_filter(&filter, paid),
            effect: Box::new(cleave_effect(*effect, paid, was_paid)),
        },
        terms::EffectKind::Exchange(filter) => {
            terms::EffectKind::Exchange(cleave_filter(&filter, paid))
        }
        terms::EffectKind::Sacrifice { count, filter } => terms::EffectKind::Sacrifice {
            count: cleave_amount(count, paid),
            filter: cleave_filter(&filter, paid),
        },
        kind @ (terms::EffectKind::LookAtTop { .. }
        | terms::EffectKind::ExileFromTop { .. }
        | terms::EffectKind::RevealTop { .. }) => cleaved_zone_kind(kind, paid),
        terms::EffectKind::Search {
            count,
            zone,
            filter,
            then,
        } => terms::EffectKind::Search {
            count: cleave_amount(count, paid),
            zone,
            filter: cleave_filter(&filter, paid),
            then,
        },
        terms::EffectKind::Choose {
            count,
            filter,
            purpose,
        } => terms::EffectKind::Choose {
            count: cleave_amount(count, paid),
            filter: cleave_filter(&filter, paid),
            purpose,
        },
        terms::EffectKind::Damage(amount) => terms::EffectKind::Damage(cleave_amount(amount, paid)),
        terms::EffectKind::Draw(amount) => terms::EffectKind::Draw(cleave_amount(amount, paid)),
        terms::EffectKind::Mill(amount) => terms::EffectKind::Mill(cleave_amount(amount, paid)),
        terms::EffectKind::LoseLife(amount) => {
            terms::EffectKind::LoseLife(cleave_amount(amount, paid))
        }
        terms::EffectKind::GainLife(amount) => {
            terms::EffectKind::GainLife(cleave_amount(amount, paid))
        }
        terms::EffectKind::Discard(amount) => {
            terms::EffectKind::Discard(cleave_amount(amount, paid))
        }
        terms::EffectKind::PutCounters { kind, amount } => terms::EffectKind::PutCounters {
            kind,
            amount: cleave_amount(amount, paid),
        },
        terms::EffectKind::RemoveCounters { kind, amount } => terms::EffectKind::RemoveCounters {
            kind,
            amount: cleave_amount(amount, paid),
        },
        terms::EffectKind::MayOrElse { then, otherwise } => terms::EffectKind::MayOrElse {
            then: Box::new(cleave_effect(*then, paid, was_paid)),
            otherwise: Box::new(cleave_effect(*otherwise, paid, was_paid)),
        },
        terms::EffectKind::Modes(mut modes) => {
            modes.modes =
                modes.modes.into_iter().map(|mode| cleave_effect(mode, paid, was_paid)).collect();
            terms::EffectKind::Modes(modes)
        }
        terms::EffectKind::CreateDelayedTrigger(mut triggered) => {
            triggered.effect = cleave_effect(triggered.effect, paid, was_paid);
            triggered.intervening_if =
                triggered.intervening_if.map(|when| cleave_condition(when, paid));
            terms::EffectKind::CreateDelayedTrigger(triggered)
        }
        other => other,
    }
}

fn cleaved_zone_kind(kind: terms::EffectKind, paid: bool) -> terms::EffectKind {
    match kind {
        terms::EffectKind::LookAtTop { count, zone, then } => {
            terms::EffectKind::LookAtTop { count, zone, then }
        }
        terms::EffectKind::ExileFromTop { zone, until, then } => terms::EffectKind::ExileFromTop {
            zone,
            until: cleave_filter(&until, paid),
            then,
        },
        terms::EffectKind::RevealTop {
            count,
            zone,
            filter,
            then,
        } => terms::EffectKind::RevealTop {
            count,
            zone,
            filter: filter.map(|held| cleave_filter(&held, paid)),
            then,
        },
        other => other,
    }
}

fn cleave_amount(amount: terms::Amount, paid: bool) -> terms::Amount {
    match amount {
        terms::Amount::Count(filter) => {
            terms::Amount::Count(Box::new(cleave_filter(&filter, paid)))
        }
        terms::Amount::Minus(inner, less) => terms::Amount::Minus(
            Box::new(cleave_amount(*inner, paid)),
            Box::new(cleave_amount(*less, paid)),
        ),
        terms::Amount::Times(times, inner) => {
            terms::Amount::Times(times, Box::new(cleave_amount(*inner, paid)))
        }
        other => other,
    }
}

fn cleave_filter(filter: &logic::Filter, paid: bool) -> logic::Filter {
    logic::Filter::from_condition(cleave_condition((**filter).clone(), paid))
}

fn cleave_condition(condition: logic::Condition, paid: bool) -> logic::Condition {
    match condition {
        logic::Condition::Bracketed(inner) => {
            if paid {
                logic::Condition::True
            } else {
                cleave_condition(*inner, paid)
            }
        }
        logic::Condition::All(conditions) => {
            let kept: Vec<logic::Condition> = conditions
                .into_iter()
                .map(|condition| cleave_condition(condition, paid))
                .filter(|condition| *condition != logic::Condition::True)
                .collect();
            match kept.len() {
                0 => logic::Condition::True,
                1 => kept.into_iter().next().unwrap_or(logic::Condition::True),
                _ => logic::Condition::All(kept),
            }
        }
        logic::Condition::Any(conditions) => logic::Condition::Any(
            conditions.into_iter().map(|condition| cleave_condition(condition, paid)).collect(),
        ),
        logic::Condition::Not(inner) => {
            logic::Condition::Not(Box::new(cleave_condition(*inner, paid)))
        }
        logic::Condition::Of(reference, inner) => {
            logic::Condition::Of(reference, Box::new(cleave_condition(*inner, paid)))
        }
        logic::Condition::Each(players, inner) => {
            logic::Condition::Each(players, Box::new(cleave_condition(*inner, paid)))
        }
        logic::Condition::AnyPlayer(players, inner) => {
            logic::Condition::AnyPlayer(players, Box::new(cleave_condition(*inner, paid)))
        }
        logic::Condition::CountOf(inner, comparison) => {
            logic::Condition::CountOf(Box::new(cleave_condition(*inner, paid)), comparison)
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use crate::AURA;
    use crate::HUMAN;
    use crate::WOLF;
    use crate::card_text;
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::pt;
    use crate::terms;

    use super::CastForm;

    #[test]
    fn test_usage() {
        let form = CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0);
        assert_eq!(
            form.keyword_id(),
            Some(terms::KeywordId("702.34a/flashback"))
        );
        assert_eq!(CastForm::Normal.keyword_id(), None);
        assert_eq!(CastForm::default(), CastForm::Normal);
        assert_ne!(form, CastForm::Normal);
        assert_eq!(
            form,
            CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0)
        );
        let copied = form;
        assert_eq!(copied, form);
        let printed = cards::creature(
            "Test Bear",
            logic::Mana::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        for candidate in [CastForm::Normal, form] {
            assert_eq!(
                candidate.considered_definition(&printed).as_ref(),
                &printed,
                "601.3e: Normal and Alternative both consider the printed card"
            );
        }
        let morph = CastForm::FaceDown(terms::KeywordId("702.37a/morph"));
        let with_morph = printed.keyword(keywords::morph(cost![2]));
        let face_down = morph.considered_definition(&with_morph);
        assert_eq!(face_down.type_line.types, vec![terms::CardType::Creature]);
        assert!(face_down.name.is_empty(), "702.37a: no name");
        assert_eq!(
            CastForm::for_alternative_cost(&with_morph, terms::KeywordId("702.37a/morph"), 0),
            morph,
            "702.37c: morph's alternative cost is the face-down form"
        );
        assert_eq!(
            CastForm::for_alternative_cost(&with_morph, terms::KeywordId("702.34a/flashback"), 0),
            CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0)
        );
        assert_eq!(
            morph.face_down_ability(&with_morph).map(|ability| ability.cast_cost),
            Some(cost![3])
        );
        let bestow = CastForm::Bestowed(terms::KeywordId("702.103a/bestow"));
        let with_bestow = cards::creature(
            "Test Wolf",
            logic::Mana::default(),
            terms::PowerToughness {
                power: 3,
                toughness: 1,
            },
        )
        .keyword(keywords::bestow(logic::Mana {
            generic: 4,
            green: 1,
            ..logic::Mana::default()
        }))
        .subtype(WOLF);
        let bestowed = bestow.considered_definition(&with_bestow);
        assert_eq!(
            bestowed.type_line.types,
            vec![terms::CardType::Enchantment],
            "702.103b: a bestowed spell becomes an Aura enchantment, not a creature"
        );
        assert_eq!(
            bestowed.type_line.subtypes,
            vec![AURA],
            "702.103b: Aura replaces the creature subtypes"
        );
        assert_eq!(bestowed.power_toughness, None, "208.3: no creature, no P/T");
        assert_eq!(
            bestowed.enchant(),
            Some(card_text::creature()),
            "702.103b: gains enchant creature"
        );
        assert_eq!(
            CastForm::for_alternative_cost(&with_bestow, terms::KeywordId("702.103a/bestow"), 0),
            bestow,
            "702.103a: bestow's alternative cost is the bestowed form"
        );
    }

    #[test]
    fn mutating_form_considered_definition_targets_a_non_human_creature() {
        let mutate = CastForm::Mutating(terms::KeywordId("702.140a/mutate"));
        let printed = cards::creature(
            "Test Beast",
            logic::Mana::default(),
            terms::PowerToughness {
                power: 4,
                toughness: 4,
            },
        );
        let with_mutate = printed.keyword(keywords::mutate(cost![1, G, G]));
        let mutating = mutate.considered_definition(&with_mutate);
        assert_eq!(
            mutating.enchant(),
            None,
            "702.140a: a mutating creature spell has no enchant ability; its target is not borrowed from enchant"
        );
        assert_eq!(
            mutate.mutate_target(&with_mutate),
            Some(card_text::target(
                1,
                card_text::creature()
                    & !card_text::subtype(HUMAN)
                    & card_text::same_owner_as(crate::THIS)
            )),
            "702.140a: a mutating creature spell targets a non-Human creature with the same owner as this spell"
        );
        assert_eq!(
            CastForm::for_alternative_cost(&with_mutate, terms::KeywordId("702.140a/mutate"), 0),
            mutate,
            "702.140a: mutate's alternative cost is the mutating form"
        );
        assert_eq!(
            mutate.keyword_id(),
            Some(terms::KeywordId("702.140a/mutate"))
        );
    }

    #[test]
    fn back_face_form_considered_definition_is_the_back_face() {
        let disturb = CastForm::BackFace(terms::KeywordId("702.146a/disturb"));
        let front = cards::creature(
            "Test Bear",
            logic::Mana::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        let mut phantom = front.front().clone();
        phantom.name = "Test Phantom".into();
        let mut front = front.front().clone();
        front.text.push(logic::Ability::from(keywords::disturb(cost![1, U])));
        let two_faced = logic::CardDefinition::DoubleFaced {
            kind: logic::DoubleFacedKind::Nonmodal,
            front: Box::new(front),
            back: Box::new(phantom),
            up: terms::Face::Front,
        };
        let mut front = two_faced.front().clone();
        front.text.push(logic::Ability::from(keywords::more_than_meets_the_eye(
            cost![2, U],
        )));
        let converted = logic::CardDefinition::DoubleFaced {
            kind: logic::DoubleFacedKind::Nonmodal,
            front: Box::new(front),
            back: Box::new(two_faced.back().unwrap().clone()),
            up: terms::Face::Front,
        };
        let back_face = disturb.considered_definition(&two_faced);
        assert_eq!(
            (back_face.name.as_str(), back_face.up()),
            ("Test Phantom", terms::Face::Back),
            "712.8c: cast transformed, only the back face, back face up"
        );
        assert_eq!(
            CastForm::for_alternative_cost(&two_faced, terms::KeywordId("702.146a/disturb"), 0),
            disturb,
            "702.146a: disturb says transformed on its cost, so it is the back-face form"
        );
        assert_eq!(
            CastForm::for_alternative_cost(
                &converted,
                terms::KeywordId("702.162a/more-than-meets-the-eye"),
                0
            ),
            CastForm::BackFace(terms::KeywordId("702.162a/more-than-meets-the-eye")),
            "702.162a: the converted cost is the back-face form"
        );
    }

    #[test]
    fn split_half_and_fused_forms_consider_their_halves() {
        let printed = cards::split(
            cards::sorcery("Alive", cost![3, G]).spell(card_text::gain_life(2)),
            cards::sorcery("Well", cost![W]).spell(card_text::draw(1)),
        );
        assert!(printed.is_split(), "709.1: two halves on one card");
        assert_eq!(
            printed.names().iter().map(|name| name.as_str()).collect::<Vec<_>>(),
            vec!["Alive", "Well"],
            "709.4a: each split card has two names"
        );
        let left = CastForm::SplitHalf(terms::Face::Front).considered_definition(&printed);
        assert_eq!((left.name.as_str(), left.cost), ("Alive", cost![3, G]));
        assert_eq!(
            left.spell_ability().map(|effect| effect.kind.clone()),
            Some(terms::EffectKind::GainLife(terms::Amount::Fixed(2))),
            "709.3a/b: only the chosen half is considered"
        );
        let right = CastForm::SplitHalf(terms::Face::Back).considered_definition(&printed);
        assert_eq!((right.name.as_str(), right.cost), ("Well", cost![W]));
        let fused = CastForm::Fused.considered_definition(&printed);
        assert_eq!(
            fused.cost,
            cost![3, G, W],
            "702.102c/709.4b: the combined mana costs of the halves"
        );
        assert_eq!(
            fused.spell_ability().map(|effect| effect.follow_ups.clone()),
            Some([None, None, None, None]),
            "702.102d: the right half is not folded into the left half’s follow-ups"
        );
        assert_eq!(
            fused
                .spell_ability()
                .and_then(|effect| effect.then.as_deref())
                .map(|effect| effect.kind.clone()),
            Some(terms::EffectKind::Draw(terms::Amount::Fixed(1))),
            "702.102d: the left half’s instructions, then the right half’s (its `then`)"
        );
        assert_eq!(
            fused.spell_ability().map_or_else(Vec::new, terms::fused_target_requirements),
            Vec::<logic::Target>::new(),
            "neither half of this card has a target"
        );
        let combined = CastForm::Normal.considered_definition(&printed);
        assert_eq!(
            combined.cost,
            cost![3, G, W],
            "709.4: combined outside the stack"
        );
        assert_eq!(
            CastForm::Fused.keyword_id(),
            None,
            "702.102a: fuse names no keyword id in cast_form; the announced form is Fused itself"
        );
        assert_eq!(CastForm::SplitHalf(terms::Face::Front).keyword_id(), None);
    }

    #[test]
    fn prototype_form_considered_definition_is_the_alternative_set() {
        let prototype = CastForm::Prototype(terms::KeywordId("702.160a/prototype"));
        let printed = cards::artifact_creature("Test Goliath", cost![10], pt!(10, 10))
            .keyword(keywords::prototype(cost![3, G, G], pt!(3, 5)));
        let prototyped = prototype.considered_definition(&printed);
        assert_eq!(prototyped.cost, cost![3, G, G]);
        assert_eq!(prototyped.power_toughness, Some(pt!(3, 5)));
        assert_eq!(prototyped.colors(), vec![terms::Color::Green]);
        assert_eq!(
            CastForm::for_alternative_cost(&printed, terms::KeywordId("702.160a/prototype"), 0),
            prototype,
            "702.160a: prototype says prototyped on its cost, so it is the prototyped form"
        );
        assert_eq!(
            prototype.keyword_id(),
            Some(terms::KeywordId("702.160a/prototype"))
        );
    }

    #[test]
    fn overload_and_cleave_forms_consider_the_changed_text() {
        use crate::HAND;
        use crate::terms::arg_ref::OWNER;

        let rift = cards::instant("Cyclonic Rift", cost![1, U])
            .keyword(keywords::overload(cost![6, U]))
            .spell(
                card_text::put(card_text::target(
                    1,
                    card_text::permanent() & !card_text::land(),
                ))
                .into(HAND.of(OWNER)),
            );
        let overloaded =
            CastForm::Alternative(keywords::overload::ID, 0).considered_definition(&rift);
        let spell = overloaded.spell_ability().expect("rift has a spell ability");
        assert_eq!(spell.target, None, "702.96b: overload requires no targets");
        assert_eq!(
            spell.kind,
            terms::EffectKind::Each(
                card_text::permanent() & !card_text::land(),
                Box::new(terms::EffectKind::PutIntoZone {
                    zone: HAND.of(OWNER),
                    counters: Vec::new(),
                    from: None,
                    tapped: false,
                    enters_face: None,
                    library_position: None,
                })
            ),
            "702.96a: each target becomes each"
        );
        assert!(
            rift.spell_ability().is_some_and(|spell| spell.target.is_some()),
            "the printed definition keeps its target"
        );
        let normal = CastForm::Normal.considered_definition(&rift);
        assert_eq!(normal.spell_ability(), rift.spell_ability());

        let path = cards::sorcery("Path of Peril", cost![1, B, B])
            .keyword(keywords::cleave(cost![4, W, B]))
            .spell(card_text::destroy(card_text::all(
                card_text::creature()
                    & keywords::bracketed(card_text::mana_value().is(card_text::exactly(2))),
            )));
        let cleaved = CastForm::Alternative(keywords::cleave::ID, 0).considered_definition(&path);
        assert_eq!(
            cleaved.spell_ability().map(|spell| spell.kind.clone()),
            Some(terms::EffectKind::Each(
                card_text::creature(),
                Box::new(terms::EffectKind::Destroy)
            )),
            "702.148a: cleave removes the bracketed quality"
        );
        let kept = CastForm::Normal.considered_definition(&path);
        assert_eq!(
            kept.spell_ability().map(|spell| spell.kind.clone()),
            Some(terms::EffectKind::Each(
                card_text::creature()
                    & logic::Filter::from_condition(
                        card_text::mana_value().is(card_text::exactly(2))
                    ),
                Box::new(terms::EffectKind::Destroy)
            )),
            "cast any other way the bracketed text is kept, marker stripped"
        );
    }
}
