#[cfg(test)]
mod tests {
    use crate::events;
    use vocabulary::card_text;
    use vocabulary::creature;
    use vocabulary::keywords::{
        defender, enchant, fear, flash, flying, haste, hexproof, horsemanship, indestructible,
        intimidate, reach, shadow, shroud, vigilance,
    };
    use vocabulary::logic;
    use vocabulary::logic::event::Event;
    use vocabulary::terms;

    #[test]
    fn haste_ability_matches_its_definition() {
        assert_eq!(haste::r702_10a_haste().id, haste::ID);
        assert_eq!(
            haste::r702_10a_haste().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::attack::SUMMONING_SICK),
                change: terms::Change::AsThough {
                    holder: events::Attack::ATTACKER.into(),
                },
            })]
        );
    }
    #[test]
    fn hexproof_ability_matches_its_definition() {
        assert_eq!(hexproof::r702_11b_hexproof().id, hexproof::ID);
        assert_eq!(
            hexproof::r702_11b_hexproof().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::BecomeTarget>(),
                change: terms::Change::Restrict {
                    holder: events::BecomeTarget::TARGET.into(),
                    restriction: hexproof::CANT_BE_TARGETED.restriction(
                        !(!(card_text::points_to::<terms::Controller>(
                            events::BecomeTarget::SPELL_OR_ABILITY.controller()
                        ) | card_text::is(
                            events::BecomeTarget::SPELL_OR_ABILITY.controller()
                        ))
                        .of(events::BecomeTarget::TARGET))
                    ),
                },
            })]
        );
    }
    #[test]
    fn indestructible_ability_matches_its_definition() {
        assert_eq!(
            indestructible::r702_12b_indestructible().id,
            indestructible::ID
        );
        assert_eq!(
            indestructible::r702_12b_indestructible().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Destroy>(),
                change: terms::Change::Restrict {
                    holder: events::Destroy::PERMANENT.into(),
                    restriction: indestructible::CANT_BE_DESTROYED
                        .restriction(!logic::Condition::True),
                },
            })]
        );
    }
    #[test]
    fn reach_ability_matches_its_definition() {
        assert_eq!(reach::r702_17b_reach().id, reach::ID);
        assert_eq!(
            reach::r702_17b_reach().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(flying::BLOCKERS),
                change: terms::Change::AsThough {
                    holder: events::DeclareBlocker::BLOCKER.into(),
                },
            })]
        );
    }
    #[test]
    fn shroud_ability_matches_its_definition() {
        assert_eq!(shroud::r702_18a_r702_18b_shroud().id, shroud::ID);
        assert_eq!(
            shroud::r702_18a_r702_18b_shroud().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::BecomeTarget>(),
                change: terms::Change::Restrict {
                    holder: events::BecomeTarget::TARGET.into(),
                    restriction: shroud::CANT_BE_TARGETED.restriction(!logic::Condition::True),
                },
            })]
        );
    }
    #[test]
    fn shadow_ability_matches_its_definition() {
        assert_eq!(shadow::r702_28a_r702_28b_r702_28c_shadow().id, shadow::ID);
        assert_eq!(
            shadow::r702_28a_r702_28b_r702_28c_shadow().abilities(),
            vec![
                terms::Modification::Rule(terms::RuleChange {
                    target: terms::Target::event::<events::DeclareBlocker>(),
                    change: terms::Change::Restrict {
                        holder: events::DeclareBlocker::ATTACKER.into(),
                        restriction: shadow::CANT_BE_BLOCKED_WITHOUT_SHADOW
                            .restriction(!(!events::DeclareBlocker::BLOCKER.has(shadow::ID))),
                    },
                }),
                terms::Modification::Rule(terms::RuleChange {
                    target: terms::Target::event::<events::DeclareBlocker>(),
                    change: terms::Change::Restrict {
                        holder: events::DeclareBlocker::BLOCKER.into(),
                        restriction: shadow::CANT_BLOCK_WITHOUT_SHADOW
                            .restriction(!(!events::DeclareBlocker::ATTACKER.has(shadow::ID))),
                    },
                }),
            ]
        );
    }
    #[test]
    fn defender_ability_matches_its_definition() {
        assert_eq!(defender::r702_3a_defender().id, defender::ID);
        assert_eq!(
            defender::r702_3a_defender().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Attack>(),
                change: terms::Change::Restrict {
                    holder: events::Attack::ATTACKER.into(),
                    restriction: defender::CANT_ATTACK.restriction(!logic::Condition::True),
                },
            })]
        );
    }
    #[test]
    fn flash_ability_matches_its_definition() {
        assert_eq!(flash::r702_8a_r702_8b_flash().id, flash::ID);
        assert_eq!(
            flash::r702_8a_r702_8b_flash().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::cast::SORCERY_TIMING),
                change: terms::Change::AsThough {
                    holder: events::Cast::SPELL.into(),
                },
            })]
        );
    }
    #[test]
    fn horsemanship_ability_matches_its_definition() {
        assert_eq!(horsemanship::r702_31b_horsemanship().id, horsemanship::ID);
        assert_eq!(
            horsemanship::r702_31b_horsemanship().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DeclareBlocker>(),
                change: terms::Change::Restrict {
                    holder: events::DeclareBlocker::ATTACKER.into(),
                    restriction: horsemanship::BLOCKERS.restriction(
                        !(!logic::Condition::Any(vec![
                            events::DeclareBlocker::BLOCKER.has(horsemanship::ID)
                        ]))
                    ),
                },
            })]
        );
    }
    #[test]
    fn fear_ability_matches_its_definition() {
        assert_eq!(fear::r702_36b_fear().id, fear::ID);
        assert_eq!(
            fear::r702_36b_fear().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DeclareBlocker>(),
                change: terms::Change::Restrict {
                    holder: events::DeclareBlocker::ATTACKER.into(),
                    restriction: fear::BLOCKERS.restriction(
                        !(!((card_text::creature()
                            & (card_text::artifact() | card_text::black()))
                        .of(events::DeclareBlocker::BLOCKER)))
                    ),
                },
            })]
        );
    }
    #[test]
    fn intimidate_ability_matches_its_definition() {
        assert_eq!(intimidate::r702_13b_intimidate().id, intimidate::ID);
        assert_eq!(
            intimidate::r702_13b_intimidate().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DeclareBlocker>(),
                change: terms::Change::Restrict {
                    holder: events::DeclareBlocker::ATTACKER.into(),
                    restriction: intimidate::BLOCKERS.restriction(
                        !(!((card_text::creature()
                            & (card_text::artifact()
                                | card_text::sharing_a_color_with(
                                    events::DeclareBlocker::ATTACKER
                                )))
                        .of(events::DeclareBlocker::BLOCKER)))
                    ),
                },
            })]
        );
    }
    #[test]
    fn flying_ability_matches_its_definition() {
        assert_eq!(flying::r702_9b_flying().id, flying::ID);
        assert_eq!(
            flying::r702_9b_flying().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DeclareBlocker>(),
                change: terms::Change::Restrict {
                    holder: events::DeclareBlocker::ATTACKER.into(),
                    restriction: flying::BLOCKERS.restriction(
                        !(!(events::DeclareBlocker::BLOCKER.has(flying::ID)
                            | events::DeclareBlocker::BLOCKER.has(reach::ID)))
                    ),
                },
            })]
        );
    }
    #[test]
    fn enchant_ability_matches_its_definition() {
        let keyword = enchant::r702_5a_enchant(creature());
        assert_eq!(keyword.id, enchant::ID);
        assert_eq!(
            keyword.params::<terms::EnchantFilter>(),
            Some(&terms::EnchantFilter(creature()))
        );
        assert_eq!(keyword.abilities(), Vec::new());
    }
    #[test]
    fn vigilance_ability_matches_its_definition() {
        assert_eq!(vigilance::r702_20a_vigilance().id, vigilance::ID);
        assert_eq!(
            vigilance::r702_20a_vigilance().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Tap>(),
                change: terms::Change::Skip {
                    when: logic::Condition::CausedBy(events::Attack::ID),
                },
            })]
        );
    }
}
