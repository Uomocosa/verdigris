use vocabulary::logic::event::Event;
use vocabulary::logic::hook_event::HookEvent;

#[cfg(any(test, feature = "testing"))]
use crate::cards;
use crate::events;
use crate::legality_rules;
use crate::rules;
#[cfg(any(test, feature = "testing"))]
use crate::testing;

pub fn base_restrictions<E: Event>() -> Vec<rules::Restriction> {
    if E::ID == events::Attack::ID {
        return legality_rules::r508_1a_declare_attackers::r508_1a_declare_attackers();
    }
    if E::ID == events::Activate::ID {
        let mut restrictions = legality_rules::r602_5a_activate_ability::r602_5a_activate_ability();
        restrictions.extend(legality_rules::r117_1b_activate_ability::r117_1b_activate_ability());
        restrictions.extend(legality_rules::r602_2_activate_ability::r602_2_activate_ability());
        restrictions.extend(legality_rules::r602_5d_activate_ability::r602_5d_activate_ability());
        restrictions.extend(
            legality_rules::r107_5_r107_6_permanent_symbols::r107_5_r107_6_permanent_symbols(),
        );
        restrictions.extend(legality_rules::r602_5b_activate_ability::r602_5b_activate_ability());
        return restrictions;
    }
    if E::ID == events::Cast::ID {
        return legality_rules::r601_2a_cast::r601_2a_cast();
    }
    if E::ID == events::DeclareBlocker::ID {
        return legality_rules::r509_1a_declare_blockers::r509_1a_declare_blockers();
    }
    if E::ID == events::Play::ID {
        let mut restrictions = legality_rules::r305_1_play::r305_1_play();
        restrictions.extend(legality_rules::r305_3_own_turn::r305_3_own_turn());
        restrictions.extend(legality_rules::r305_2_land_plays::r305_2_land_plays());
        return restrictions;
    }
    if E::ID == events::DealDamage::ID {
        return legality_rules::r120_8_deal_damage::r120_8_deal_damage();
    }
    if E::ID == events::AssignCombatDamage::ID {
        return legality_rules::r510_1c_assign_combat_damage::r510_1c_assign_combat_damage();
    }
    if E::ID == events::Sacrifice::ID {
        return legality_rules::r701_21a_sacrifice::r701_21a_sacrifice();
    }
    if E::ID == events::OpeningHandAction::ID {
        return legality_rules::r103_6_opening_hand_action::r103_6_opening_hand_action();
    }
    #[cfg(any(test, feature = "testing"))]
    if E::ID == testing::TestRule::ID {
        return vec![
            testing::UNTAPPED
                .restriction((!rules::has::<cards::Tapped>()).of(testing::TestRule::ATTACKER)),
        ];
    }
    #[cfg(any(test, feature = "testing"))]
    if E::ID == testing::AbsoluteRule::ID {
        return vec![
            testing::UNTAPPED
                .restriction((!rules::has::<cards::Tapped>()).of(testing::AbsoluteRule::ATTACKER))
                .unwaivable(),
        ];
    }
    #[cfg(any(test, feature = "testing"))]
    if E::ID == testing::RestrictedRule::ID {
        return vec![testing::UNTAPPED.restriction(rules::always())];
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use crate::events;

    use super::base_restrictions;

    #[test]
    fn test_usage() {
        let activate = base_restrictions::<events::Activate>();
        assert_eq!(activate.len(), 9);
        assert_eq!(activate[0].id, events::activate::SUMMONING_SICK);
        assert_eq!(activate[1].id, events::activate::NO_PRIORITY);
        assert_eq!(activate[2].id, events::activate::NOT_CONTROLLER);
        assert_eq!(activate[3].id, events::activate::SORCERY_TIMING);
        assert_eq!(activate[4].id, events::activate::TAP_SYMBOL_ON_TAPPED);
        assert_eq!(activate[5].id, events::activate::UNTAP_SYMBOL_ON_UNTAPPED);
        assert_eq!(
            activate[6].id,
            events::activate::PERMANENT_SYMBOL_OFF_BATTLEFIELD
        );
        assert_eq!(activate[7].id, events::activate::ONCE_EACH_TURN);
        assert_eq!(activate[8].id, events::activate::ONCE);
        let attack = base_restrictions::<events::Attack>();
        assert_eq!(attack.len(), 4);
        assert_eq!(attack[0].id, events::attack::NOT_A_CREATURE);
        assert_eq!(attack[1].id, events::attack::NOT_CONTROLLED);
        assert_eq!(attack[2].id, events::attack::TAPPED);
        assert_eq!(attack[3].id, events::attack::SUMMONING_SICK);
        let play = base_restrictions::<events::Play>();
        assert_eq!(play.len(), 8);
        assert_eq!(play[0].id, events::play::NO_PRIORITY);
        assert_eq!(play[1].id, events::play::NOT_A_LAND_CARD);
        assert_eq!(play[2].id, events::play::NOT_IN_HAND);
        assert_eq!(play[3].id, events::play::NOT_MAIN_PHASE);
        assert_eq!(play[4].id, events::play::STACK_NOT_EMPTY);
        assert_eq!(play[5].id, events::play::NOT_OWNED);
        assert_eq!(play[6].id, events::play::NOT_OWN_TURN);
        assert!(play[6].unwaivable);
        assert_eq!(play[7].id, events::play::NO_LAND_PLAYS_LEFT);
        let cast = base_restrictions::<events::Cast>();
        assert_eq!(cast.len(), 5);
        assert_eq!(cast[0].id, events::cast::NO_PRIORITY);
        assert_eq!(cast[1].id, events::cast::NOT_IN_HAND);
        assert_eq!(cast[2].id, events::cast::NOT_OWNED);
        assert_eq!(cast[3].id, events::cast::NOT_A_LAND);
        assert!(cast[3].unwaivable);
        assert_eq!(cast[4].id, events::cast::SORCERY_TIMING);
        let blocker = base_restrictions::<events::DeclareBlocker>();
        assert_eq!(blocker.len(), 3);
        assert_eq!(blocker[0].id, events::declare_blocker::NOT_A_CREATURE);
        assert_eq!(blocker[1].id, events::declare_blocker::NOT_CONTROLLED);
        assert_eq!(blocker[2].id, events::declare_blocker::TAPPED);
        assert_eq!(
            base_restrictions::<events::BecomeTarget>(),
            Vec::new(),
            "events without a CR restriction return no restrictions"
        );
    }
}
