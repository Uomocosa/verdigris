use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// A change an ability makes to an object or to a rule.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Modification {
    Characteristic(terms::Layered),
    Rule(terms::RuleChange),
    /// A keyword's static ability that applies to the objects its filter names (e.g. 702.89a's
    /// “enchanted permanent”), not to the keyword's holder.
    Continuous(Box<terms::Continuous>),
    Triggered(Box<terms::TriggeredAbility>),
    Activated(Box<terms::ActivatedAbility>),
    /// A keyword's spell ability (113.3a): an effect the spell carries as it resolves, at the
    /// place the card lists the keyword among its own instructions (608.2c: “The controller of
    /// the spell or ability follows its instructions in the order written”). Read into the
    /// spell's characteristics, so a copy may leave it out.
    Spell(Box<logic::Effect>),
    /// A keyword's static ability of a permanent performed any time its condition holds
    /// (702.131b: “Any time you control ten or more permanents and you don’t have the city’s
    /// blessing, you get the city’s blessing for the rest of the game”). Read into the
    /// permanent's characteristics; the engine rule in the settle slot that owns it checks
    /// the condition and performs the effect.
    AnyTime(Box<terms::AnyTime>),
    /// A keyword's static ability performed as a state-based action any time its
    /// condition holds (702.179a: "This is a state-based action."). Read into the
    /// permanent's characteristics; the one generic reader in the state-based pass
    /// (704.3) checks the condition and performs the effect.
    StateBased(Box<terms::StateBased>),
    /// A keyword's static ability performed as a turn-based action at a named moment
    /// (702.26a: phasing out at the beginning of its controller's untap step). Read into the
    /// permanent's characteristics; the engine rule that owns the moment (502.1 for the untap
    /// step) checks the moment and performs the effect. Nothing is put on the stack (703.4).
    TurnBased(Box<terms::TurnBased>),
    /// A cost the ability grants (118.8, 118.9; 601.2b, 601.2f): one `ActionCost` whole,
    /// paid rather than the mana cost or on top of it (`ActionCost::rather_than`), read from
    /// the object's abilities as layered (613.1f), printed or granted. The enclosing keyword
    /// stamps its id and instance onto the cost (`Keyword::abilities_with_instance`), since
    /// the builder that writes the cost does not name it.
    Cost(Box<terms::ActionCost>),
    /// 612: a text-changing effect on a spell (702.96a overload, 702.148a cleave),
    /// held only while its cost was paid. Read by
    /// `terms::CastForm::considered_definition` (601.3e), never by keyword id.
    TextChange(Box<terms::TextChange>),
    /// A special action (116.1): an action a player may take when they have priority that
    /// doesn’t use the stack, written in a keyword (`special_action(..)`, 116.2f–k). The
    /// generic rule for special actions pays its cost and performs its effect immediately;
    /// it is never put on the stack like an activated ability (113.3b).
    SpecialAction(Box<terms::SpecialAction>),
    /// How many modes the spell's controller chooses as the spell is cast (702.172a spree:
    /// “Choose one or more modes”; 702.183a tiered: “Choose one”; 601.2b, 700.2). A keyword
    /// or other ability says it with `choose_mode_count(..)`; the casting rule reads it from
    /// whatever ability says it, never from a keyword id, and a spell with no such ability
    /// keeps the count its own text prints (`choose_modes(modes, count)`).
    ModeCount(terms::ModeCount),
    /// The one object or player this spell or permanent targets or enchants, written
    /// `THIS.targets(quality)` (702.5a: the enchant ability restricts what an Aura spell can
    /// target and what an Aura can enchant). Carried as data, not a rule change: casting an
    /// Aura spell has no printed target to read, so the casting rules read this filter to
    /// ask for the target (115.1b, 601.2c), as they read a mutate cost's target. The
    /// attachment half of the same sentence is a `Rule` restriction beside it.
    Targets(logic::Filter),
    /// One mana symbol of a spell’s total cost may be paid by a player matching `payer`,
    /// chosen as the spell is cast (702.132a: “the player you chose may pay for any amount of
    /// the generic mana in the spell’s total cost”). Unlike `Change::MayPay`, where the caster
    /// pays each such mana with a non-mana part (`..may_pay(symbol).with(part)`), the payer
    /// here pays with mana itself, so there is no part to choose. Carried as data, not a rule
    /// change: the casting rules read it to ask the caster for the payer and that payer for
    /// the amount (601.2f, 601.2h), never a keyword id.
    MayPayBy {
        symbol: terms::PaidSymbol,
        payer: logic::Filter,
    },
    /// “Cast both halves” (702.102a: fuse), written
    /// `YOU.may(cast_both_halves(THIS)).functions_in(HAND)`. Carried as data, not a
    /// rule change or a cost: casting both halves is a choice made before the card
    /// goes on the stack, and the fused spell pays the combined halves' mana costs
    /// (702.102c) like any mana cost. Read by `CardDefinition::has_fuse`, never by
    /// keyword id.
    CastBothHalves(Box<logic::CastBothHalves>),
    /// One card this card may be designated a commander together with, written
    /// `THIS.may_be_commander_with(quality)` (702.124h–m: “You may designate two …
    /// cards as your commander rather than one if …”). Carried as data, not a rule
    /// change: designation happens before the game begins (702.124a), and the reader
    /// (`CardDefinition::may_be_commander_with`) collects the written qualities so
    /// the setup that places two commanders can ask whether the pair matches them,
    /// never a keyword id.
    MayBeCommanderWith(logic::Filter),
    /// “Reveal this card as your companion” (103.2b, 702.139a), written
    /// `YOU.may(reveal_companion(condition))`. Carried as data, not a rule change:
    /// the reveal happens before the game begins, so the placement that puts the
    /// chosen card outside the game reads the printed condition it carries, never
    /// the keyword’s id.
    RevealCompanion(Box<logic::RevealCompanion>),
    /// “Secretly choose a card name” as the card is put into a zone (702.106a: hidden
    /// agenda, “As you put this conspiracy card into the command zone, turn it face
    /// down and secretly choose a card name”; 702.106f: double agenda names two),
    /// written `secretly_choose_names(1).when_put_into(COMMAND).face_down()`.
    /// Carried as data, not a rule change: the choice is made before the game begins
    /// (905.4, 315.2), where this engine answers it in the `MockGame` setup
    /// (`.hidden_agenda(..)` / `.double_agenda(..)`), and the placement that spawns
    /// the card reads this carrier — how many names, whether face down, and into
    /// which zone — never the keyword’s id. Read by
    /// `CardDefinition::secretly_chosen_names`, never by keyword id.
    SecretlyChosenNames(Box<logic::SecretlyChosenNames>),
    /// The sector designations a permanent with space sculptor causes creatures
    /// to gain (702.158b: “The sector designations are alpha sector, beta
    /// sector, and gamma sector”), written
    /// `choose_sector_designation([ALPHA_SECTOR, BETA_SECTOR, GAMMA_SECTOR])`
    /// (702.158c: “each player ... chooses a sector designation for each of
    /// those creatures”). Carried as data, not a rule change: choosing is
    /// the state-based action of 704.5u, which reads this written list from
    /// the sculptor's characteristics, never the keyword's id.
    SectorChoice(Box<terms::SectorChoice>),
    /// How a permanent may attack in a band (702.22a banding, 702.22b “bands with
    /// other [quality]”), written `attack_in_a_band()` or
    /// `attack_in_a_band_with(quality)`. Carried as data, not a rule change:
    /// declaring attackers (508.1e, 702.22c) and assigning combat damage
    /// (702.22j, 702.22k) read this written ability from the permanent's
    /// characteristics, never the keyword's id.
    Banding(Box<terms::Banding>),
    /// “Splice onto [quality] [cost]” (702.47a), written
    /// `YOU.may(THIS.splice_onto(quality, cost).functions_in(HAND))`: reveal this
    /// card from your hand as you cast a [quality] spell, that spell gains this
    /// card's rules text, and [cost] is paid as an additional cost (601.2b,
    /// 601.2f–h). Carried as data, not a rule change or an alternative cost: the
    /// casting rules read it to offer the splice and charge its cost, and append
    /// the spliced card's own spell effect to the spell's (702.47c/d). Read by
    /// `CardDefinition::splice_abilities`, never by keyword id.
    Splice(Box<logic::Splice>),
}

/// What a line of a `#[keyword(..)]` body gives.
///
/// One ability, or several at once (`MayCastFrom::with(..)` gives the permission and
/// its additional cost, 702.81a, 702.133a). The macro splices each line's
/// modifications into the keyword's abilities.
pub trait IntoModifications {
    fn into_modifications(self) -> Vec<Modification>;
}

#[rustfmt::skip]
impl IntoModifications for Modification {
    fn into_modifications(self) -> Vec<Modification> {
        vec![self]
    }
}

#[rustfmt::skip]
impl IntoModifications for Vec<Modification> {
    fn into_modifications(self) -> Vec<Modification> {
        self
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::Effect {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::CostOrEffect {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::Additional {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::RatherThan {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::Splice {
    fn into_modifications(self) -> Vec<Modification> {
        vec![self.into()]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::RevealCompanion {
    fn into_modifications(self) -> Vec<Modification> {
        vec![self.into()]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::CastBothHalves {
    fn into_modifications(self) -> Vec<Modification> {
        vec![self.into()]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::SecretlyChosenNames {
    fn into_modifications(self) -> Vec<Modification> {
        vec![self.into()]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::CastPrototyped {
    fn into_modifications(self) -> Vec<Modification> {
        vec![self.into()]
    }
}

#[rustfmt::skip]
impl IntoModifications for logic::MayCastFrom {
    fn into_modifications(self) -> Vec<Modification> {
        self.build().into_iter().collect()
    }
}

#[rustfmt::skip]
impl IntoModifications for terms::TriggeredAbility {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for terms::ActivatedAbility {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for terms::SpecialAction {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

impl IntoModifications for terms::Continuous {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for terms::Replacement {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[rustfmt::skip]
impl IntoModifications for terms::OptionalEntering {
    fn into_modifications(self) -> Vec<Modification> {
        vec![Modification::from(self)]
    }
}

#[atomic_delegates]
impl Modification {
    pub(crate) fn stamp_instance(&mut self, id: terms::KeywordId, instance: u32) {}
}

#[rustfmt::skip]
impl From<logic::Effect> for Modification {
    fn from(effect: logic::Effect) -> Self { Self::Spell(Box::new(effect)) }
}

impl Modification {
    /// 607.2b: a replacement whose change exiles (`Instead` with an exile effect) opens a pair.
    #[must_use]
    pub fn exiles_as_replacement(&self) -> bool {
        let Self::Rule(rule) = self else {
            return false;
        };
        let terms::Change::Instead {
            then: terms::Then::Effects(effects),
            ..
        } = &rule.change
        else {
            return false;
        };
        effects
            .iter()
            .flat_map(|effect| std::iter::successors(Some(effect), |node| node.then.as_deref()))
            .any(|node| {
                matches!(
                    node.kind,
                    terms::EffectKind::Exile | terms::EffectKind::ExileObjects(_)
                )
            })
    }
}

impl Modification {
    /// True when a cost inside this modification holds [`logic::Cost::unpayable_part`]:
    /// an action with no cost form placed where a cost is wanted (118.3), so the cost
    /// can never be paid. No keyword or card definition may carry one.
    #[must_use]
    pub fn has_unpayable_cost(&self) -> bool {
        let modification = self;
        modification_has_unpayable_cost(modification)
    }

    /// True for the variants keyword expansion leaves alone at both steps: it neither
    /// stamps them with the keyword instance nor collects them into characteristics.
    /// They stay in the keyword's abilities and are read from there by their readers.
    #[must_use]
    pub const fn is_left_alone_by_keyword_expansion(&self) -> bool {
        match self {
            Self::ModeCount(_)
            | Self::Targets(_)
            | Self::MayPayBy { .. }
            | Self::CastBothHalves(_)
            | Self::Splice(_)
            | Self::MayBeCommanderWith(_)
            | Self::RevealCompanion(_)
            | Self::SecretlyChosenNames(_) => true,
            Self::Characteristic(_)
            | Self::Rule(_)
            | Self::Continuous(_)
            | Self::Triggered(_)
            | Self::Activated(_)
            | Self::Spell(_)
            | Self::AnyTime(_)
            | Self::StateBased(_)
            | Self::TurnBased(_)
            | Self::Cost(_)
            | Self::TextChange(_)
            | Self::SpecialAction(_)
            | Self::SectorChoice(_)
            | Self::Banding(_) => false,
        }
    }
}

/// No `_` arm on purpose: a new variant must be classified here rather than silently
/// skipping this check, so this match stays as the compiler's reminder.
fn modification_has_unpayable_cost(modification: &Modification) -> bool {
    match modification {
        Modification::Characteristic(layered) => layered_has_unpayable_cost(layered),
        Modification::Rule(rule) => change_has_unpayable_cost(&rule.change),
        Modification::Continuous(continuous) => {
            modification_has_unpayable_cost(&continuous.modification)
        }
        Modification::Triggered(triggered) => triggered_has_unpayable_cost(triggered),
        Modification::Activated(activated) => activated_has_unpayable_cost(activated),
        Modification::Spell(effect) => effect_has_unpayable_cost(effect),
        Modification::AnyTime(any_time) => effect_has_unpayable_cost(&any_time.then),
        Modification::StateBased(state_based) => effect_has_unpayable_cost(&state_based.then),
        Modification::TurnBased(turn_based) => effect_has_unpayable_cost(&turn_based.then),
        Modification::Cost(cost) => cost.pay.has_unpayable_part(),
        Modification::SpecialAction(action) => {
            action.cost.has_unpayable_part() || effect_has_unpayable_cost(&action.effect)
        }
        Modification::TextChange(_)
        | Modification::ModeCount(_)
        | Modification::Targets(_)
        | Modification::SecretlyChosenNames(_)
        | Modification::SectorChoice(_)
        | Modification::CastBothHalves(_)
        | Modification::Banding(_)
        | Modification::Splice(_)
        | Modification::MayBeCommanderWith(_)
        | Modification::RevealCompanion(_)
        | Modification::MayPayBy { .. } => false,
    }
}

fn layered_has_unpayable_cost(layered: &terms::Layered) -> bool {
    match layered {
        terms::Layered::GainKeyword(keyword) | terms::Layered::LoseKeyword(keyword) => {
            keyword.abilities().iter().any(modification_has_unpayable_cost)
        }
        terms::Layered::GainAbilities(abilities) => {
            abilities.iter().any(ability_has_unpayable_cost)
        }
        _ => false,
    }
}

fn ability_has_unpayable_cost(ability: &logic::Ability) -> bool {
    match ability {
        logic::Ability::Spell(effect) => effect_has_unpayable_cost(effect),
        logic::Ability::Triggered(triggered) => triggered_has_unpayable_cost(triggered),
        logic::Ability::Activated(activated) => activated_has_unpayable_cost(activated),
        logic::Ability::Static(terms::StaticAbility::Continuous(continuous)) => {
            modification_has_unpayable_cost(&continuous.modification)
        }
        logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) => {
            keyword.abilities().iter().any(modification_has_unpayable_cost)
        }
        logic::Ability::Static(terms::StaticAbility::Replacement(replacement)) => {
            let terms::Replacement::Rule(rule) = replacement;
            change_has_unpayable_cost(&rule.change)
        }
    }
}

fn triggered_has_unpayable_cost(triggered: &terms::TriggeredAbility) -> bool {
    effect_has_unpayable_cost(&triggered.effect)
}

fn activated_has_unpayable_cost(activated: &terms::ActivatedAbility) -> bool {
    match activated {
        terms::ActivatedAbility::Mana { cost, .. } => cost.has_unpayable_part(),
        terms::ActivatedAbility::Effect { cost, effect, .. } => {
            cost.has_unpayable_part() || effect_has_unpayable_cost(effect)
        }
    }
}

fn change_has_unpayable_cost(change: &terms::Change) -> bool {
    match change {
        terms::Change::Instead { then, .. } | terms::Change::Hook { then, .. } => {
            let terms::Then::Effects(effects) = then;
            effects.iter().any(effect_has_unpayable_cost)
        }
        terms::Change::Modify { modification, .. } => entering_has_unpayable_cost(modification),
        terms::Change::MayPay { with, .. } => *with == logic::Cost::unpayable_part(),
        _ => false,
    }
}

fn entering_has_unpayable_cost(modification: &terms::EnteringModification) -> bool {
    match modification {
        terms::EnteringModification::AsEnters { then, .. } => entering_has_unpayable_cost(then),
        terms::EnteringModification::Optional {
            modification,
            otherwise,
            ..
        } => {
            entering_has_unpayable_cost(modification)
                || otherwise.as_deref().is_some_and(effect_has_unpayable_cost)
        }
        terms::EnteringModification::Declined(effect) => {
            effect.as_deref().is_some_and(effect_has_unpayable_cost)
        }
        terms::EnteringModification::FollowUp(effect) => effect_has_unpayable_cost(effect),
        _ => false,
    }
}

fn effect_has_unpayable_cost(effect: &logic::Effect) -> bool {
    kind_has_unpayable_cost(&effect.kind)
        || effect.follow_ups.iter().flatten().any(kind_has_unpayable_cost)
        || effect.then.as_deref().is_some_and(effect_has_unpayable_cost)
}

fn kind_has_unpayable_cost(kind: &terms::EffectKind) -> bool {
    match kind {
        terms::EffectKind::CastForAlternativeCost(cost) => cost.pay.has_unpayable_part(),
        terms::EffectKind::Modes(modes) => {
            modes.mode_costs.iter().any(|cost| cost.pay.has_unpayable_part())
                || modes.modes.iter().any(effect_has_unpayable_cost)
        }
        terms::EffectKind::ApplyModification(modification) => {
            modification_has_unpayable_cost(modification)
        }
        terms::EffectKind::CreateDelayedTrigger(triggered) => {
            triggered_has_unpayable_cost(triggered)
        }
        terms::EffectKind::Each(_, kind) => kind_has_unpayable_cost(kind),
        terms::EffectKind::Conditional {
            then, otherwise, ..
        } => kind_has_unpayable_cost(then) || kind_has_unpayable_cost(otherwise),
        terms::EffectKind::MayOrElse { then, otherwise } => {
            effect_has_unpayable_cost(then) || effect_has_unpayable_cost(otherwise)
        }
        terms::EffectKind::Search {
            then: Some(effect), ..
        }
        | terms::EffectKind::ExileFromTop {
            then: Some(effect), ..
        }
        | terms::EffectKind::RevealTop {
            then: Some(effect), ..
        }
        | terms::EffectKind::LookAtTop {
            then: Some(effect), ..
        }
        | terms::EffectKind::ForEachPlayers { effect, .. } => effect_has_unpayable_cost(effect),
        terms::EffectKind::GainKeyword(keyword) => {
            keyword.abilities().iter().any(modification_has_unpayable_cost)
        }
        terms::EffectKind::CreateTokens { definition, .. } => {
            let definition = definition.definition();
            definition.text.iter().any(ability_has_unpayable_cost)
                || definition
                    .added_keywords
                    .iter()
                    .any(|keyword| keyword.abilities().iter().any(modification_has_unpayable_cost))
        }
        terms::EffectKind::CreateCopyTokens { keyword_grants, .. } => keyword_grants
            .iter()
            .any(|keyword| keyword.abilities().iter().any(modification_has_unpayable_cost)),
        _ => false,
    }
}

#[rustfmt::skip]
impl From<terms::TriggeredAbility> for Modification {
    fn from(ability: terms::TriggeredAbility) -> Self { Self::Triggered(Box::new(ability)) }
}

#[rustfmt::skip]
impl From<terms::ActivatedAbility> for Modification {
    fn from(ability: terms::ActivatedAbility) -> Self { Self::Activated(Box::new(ability)) }
}

#[rustfmt::skip]
impl From<terms::SpecialAction> for Modification {
    fn from(action: terms::SpecialAction) -> Self {
        Self::SpecialAction(Box::new(action))
    }
}

impl From<terms::Continuous> for Modification {
    fn from(continuous: terms::Continuous) -> Self {
        Self::Continuous(Box::new(continuous))
    }
}

impl From<terms::Replacement> for Modification {
    fn from(replacement: terms::Replacement) -> Self {
        match replacement {
            terms::Replacement::Rule(change) => Self::Rule(*change),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::card_text::one;
    use crate::creature;
    use crate::logic;
    use crate::terms;

    use super::Modification;

    #[test]
    fn test_usage() {
        let mut cost =
            terms::ActionCost::optional(terms::KeywordId("test/cost"), logic::Mana::default());
        assert!(!Modification::Cost(Box::new(cost.clone())).has_unpayable_cost());
        cost.pay = logic::Cost::not_a_cost();
        assert!(Modification::Cost(Box::new(cost)).has_unpayable_cost());
        let mut alt_cost =
            terms::ActionCost::optional(terms::KeywordId("test/alt"), logic::Mana::default());
        alt_cost.pay = logic::Cost::not_a_cost();
        let unpayable_effect = logic::Effect::from_kind(terms::EffectKind::CastForAlternativeCost(
            Box::new(alt_cost),
        ));
        assert!(
            Modification::Spell(Box::new(unpayable_effect.clone())).has_unpayable_cost(),
            "an alternative cost holding an unpayable part is seen"
        );
        let follow_up: Modification = card_text::statics::enter_tapped().into();
        let mut follow_up = follow_up;
        if let Modification::Rule(rule) = &mut follow_up
            && let terms::Change::Modify { modification, .. } = &mut rule.change
        {
            *modification =
                terms::EnteringModification::FollowUp(Box::new(unpayable_effect.clone()));
        }
        assert!(
            follow_up.has_unpayable_cost(),
            "EnteringModification::FollowUp walks its effect"
        );
        let declined: Modification = card_text::statics::enter_tapped().into();
        let mut declined = declined;
        if let Modification::Rule(rule) = &mut declined
            && let terms::Change::Modify { modification, .. } = &mut rule.change
        {
            *modification = terms::EnteringModification::Declined(Some(Box::new(unpayable_effect)));
        }
        assert!(
            declined.has_unpayable_cost(),
            "EnteringModification::Declined walks its effect"
        );
        let token: fn() -> logic::CardDefinition = || {
            logic::CardDefinition::Single(logic::CardFace {
                name: terms::CardName::from("Test Token"),
                cost: logic::Mana::default(),
                stated_colors: Vec::new(),
                type_line: logic::TypeLine::default(),
                power_toughness: None,
                loyalty: None,
                lit_up: Vec::new(),
                text: vec![logic::Ability::from(card_text::activated(
                    card_text::exile(one(creature())),
                    card_text::draw(1),
                ))],
                added_keywords: Vec::new(),
            })
        };
        let create_tokens = logic::Effect::from_kind(terms::EffectKind::CreateTokens {
            count: terms::Amount::Fixed(1),
            definition: logic::TokenDefinition::from(token),
            enters_tapped: false,
            attacking: None,
        });
        assert!(
            Modification::Spell(Box::new(create_tokens)).has_unpayable_cost(),
            "CreateTokens walks its definition's abilities"
        );
        let abilities: fn() -> Vec<Modification> = || {
            vec![Modification::Activated(Box::new(card_text::activated(
                card_text::exile(one(creature())),
                card_text::draw(1),
            )))]
        };
        let keyword = logic::Keyword::from_plain(terms::KeywordId("test/granted"), abilities);
        let create_copies = logic::Effect::from_kind(terms::EffectKind::CreateCopyTokens {
            count: terms::Amount::Fixed(1),
            source: terms::ArgRef::Created,
            colors: None,
            additional_subtypes: Vec::new(),
            power_toughness: None,
            no_mana_cost: false,
            keyword_grants: vec![keyword],
            enters_tapped: false,
            attacking: None,
        });
        assert!(
            Modification::Spell(Box::new(create_copies)).has_unpayable_cost(),
            "CreateCopyTokens walks its keyword grants"
        );
    }
}
