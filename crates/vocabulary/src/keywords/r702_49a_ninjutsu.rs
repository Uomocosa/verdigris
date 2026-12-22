use crate::prelude::*;

/// 702.49a Ninjutsu is an activated ability that functions only while the card with ninjutsu is
/// in a player’s hand.
///
/// “Ninjutsu [cost]” means “[Cost], Reveal this card from your hand, Return an unblocked
/// attacking creature you control to its owner’s hand: Put this card onto the battlefield from
/// your hand tapped and attacking.”
///
/// # See also
///
/// 702.49b The card with ninjutsu remains revealed from the time the ability is announced until
/// the ability leaves the stack.
///
/// 702.49c A ninjutsu ability may be activated only while a creature on the battlefield is
/// unblocked (see rule 509.1h). The creature with ninjutsu is put onto the battlefield unblocked.
/// It will be attacking the same player, planeswalker, or battle as the creature that was
/// returned to its owner’s hand.
///
/// 702.49d Commander ninjutsu is a variant of the ninjutsu ability that also functions while the
/// card with commander ninjutsu is in the command zone. “Commander ninjutsu [cost]” means
/// “[Cost], Reveal this card from your hand or from the command zone, Return an unblocked
/// attacking creature you control to its owner’s hand: Put this card onto the battlefield tapped
/// and attacking.”
///
/// # Notes
///
/// 702.49d is not covered: the engine has no command zone, so commander ninjutsu waits for one.
/// “the same player, planeswalker, or battle” (702.49c) is the defending player only:
/// `cards::Attacking` holds a player, not a planeswalker or battle (506.2’s note in `r508_1a`),
/// so a ninja returned from attacking a planeswalker attacks that planeswalker’s controller
/// instead. 509.3g’s attacks-and-isn’t-blocked trigger for a creature put onto the battlefield
/// attacking is not fired either: `Did<BecomeUnblocked>` is written only at declaration
/// (509.1h), a gap shared with mobilize (702.181a) and myriad (702.116a) tokens. Paying
/// `reveal_this()` changes no state (701.20b), so 702.49b’s “remains revealed” is only the
/// payment log at `verdigris::701.20a`, as with forecast (702.57b).
#[must_use]
pub fn ninjutsu(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.49/ninjutsu");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        activated(
            terms::ActivationCost {
                mana: cost,
                permanent: None,
                self_cost: Some(reveal_this()),
                tap_others: None,
                return_to_hand: Some(unblocked_attacker()),
                exile_materials: None,
            },
            put(THIS)
                .from(HAND)
                .tapped()
                .into(BATTLEFIELD.under(OWNER))
                .then(|returned| attack_with(returned.new_object(), DEFENDING_PLAYER)),
        )
        .from(HAND)
        .only_if(unblocked_attacker_this_combat())
    ]
}

/// The return part of the 702.49a cost: an attacking creature (509.1h) with no
/// creature declared as a blocker for it, so no `Blocked` marker.
fn unblocked_attacker() -> logic::Filter {
    creature() & controlled_by(YOU) & attacking() & !logic::Filter::from_condition(has::<Blocked>())
}

/// The 702.49c activation condition: before blockers are declared an attacking
/// creature is neither blocked nor unblocked (Scryfall ruling 2021-03-19), so this
/// asks for a 509.1h unblocking this combat, not merely an attacker with no
/// `Blocked` marker yet.
fn unblocked_attacker_this_combat() -> logic::Condition {
    happened((creature() & controlled_by(YOU) & attacking()).provided(ATTACK_AND_ISNT_BLOCKED))
        .this_combat()
}
