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
        assert_eq!(haste().id, terms::KeywordId("702.10/haste"));
        assert_eq!(
            haste::haste().abilities(),
            vec![
                terms::Modification::Rule(terms::RuleChange {
                    target: terms::Target::Restriction(events::attack::SUMMONING_SICK),
                    change: terms::Change::AsThough {
                        holder: events::Attack::ATTACKER.into(),
                    },
                }),
                terms::Modification::Rule(terms::RuleChange {
                    target: terms::Target::Restriction(events::activate::SUMMONING_SICK),
                    change: terms::Change::AsThough {
                        holder: events::Activate::PERMANENT.into(),
                    },
                }),
            ]
        );
    }
    #[test]
    fn hexproof_ability_matches_its_definition() {
        assert_eq!(hexproof().id, terms::KeywordId("702.11/hexproof"));
        assert_eq!(
            hexproof::hexproof().abilities(),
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
        assert_eq!(indestructible::indestructible().id, indestructible().id);
        assert_eq!(
            indestructible::indestructible().abilities(),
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
        assert_eq!(reach().id, terms::KeywordId("702.17/reach"));
        assert_eq!(
            reach::reach().abilities(),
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
        assert_eq!(shroud().id, terms::KeywordId("702.18/shroud"));
        assert_eq!(
            shroud::shroud().abilities(),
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
        assert_eq!(shadow().id, terms::KeywordId("702.28/shadow"));
        assert_eq!(
            shadow::shadow().abilities(),
            vec![
                terms::Modification::Rule(terms::RuleChange {
                    target: terms::Target::event::<events::DeclareBlocker>(),
                    change: terms::Change::Restrict {
                        holder: events::DeclareBlocker::ATTACKER.into(),
                        restriction: shadow::CANT_BE_BLOCKED_WITHOUT_SHADOW.restriction(
                            !(creature() & !card_text::with(shadow()))
                                .of(events::DeclareBlocker::BLOCKER)
                        ),
                    },
                }),
                terms::Modification::Rule(terms::RuleChange {
                    target: terms::Target::event::<events::DeclareBlocker>(),
                    change: terms::Change::Restrict {
                        holder: events::DeclareBlocker::BLOCKER.into(),
                        restriction: shadow::CANT_BLOCK_WITHOUT_SHADOW.restriction(
                            !(creature() & !card_text::with(shadow()))
                                .of(events::DeclareBlocker::ATTACKER)
                        ),
                    },
                }),
            ]
        );
    }
    #[test]
    fn defender_ability_matches_its_definition() {
        assert_eq!(defender().id, terms::KeywordId("702.3/defender"));
        assert_eq!(
            defender::defender().abilities(),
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
        assert_eq!(flash().id, terms::KeywordId("702.8/flash"));
        assert_eq!(
            flash::flash().abilities(),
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
        assert_eq!(horsemanship().id, terms::KeywordId("702.31/horsemanship"));
        assert_eq!(
            horsemanship::horsemanship().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DeclareBlocker>(),
                change: terms::Change::Restrict {
                    holder: events::DeclareBlocker::ATTACKER.into(),
                    restriction: horsemanship::BLOCKERS.restriction(
                        !(!(creature() & card_text::with(horsemanship()))
                            .of(events::DeclareBlocker::BLOCKER))
                    ),
                },
            })]
        );
    }
    #[test]
    fn fear_ability_matches_its_definition() {
        assert_eq!(fear().id, terms::KeywordId("702.36/fear"));
        assert_eq!(
            fear::fear().abilities(),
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
        assert_eq!(intimidate().id, terms::KeywordId("702.13/intimidate"));
        assert_eq!(
            intimidate::intimidate().abilities(),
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
        assert_eq!(flying().id, terms::KeywordId("702.9/flying"));
        assert_eq!(
            flying::flying().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DeclareBlocker>(),
                change: terms::Change::Restrict {
                    holder: events::DeclareBlocker::ATTACKER.into(),
                    restriction: flying::BLOCKERS.restriction(
                        !(!(creature() & (card_text::with(flying()) | card_text::with(reach())))
                            .of(events::DeclareBlocker::BLOCKER))
                    ),
                },
            })]
        );
    }
    #[test]
    fn enchant_ability_matches_its_definition() {
        let keyword = enchant::enchant(creature());
        assert_eq!(keyword.id, terms::KeywordId("702.5/enchant"));
        assert_eq!(
            keyword.params::<terms::EnchantFilter>(),
            Some(&terms::EnchantFilter(creature()))
        );
        assert_eq!(keyword.abilities(), Vec::new());
    }
    #[test]
    fn vigilance_ability_matches_its_definition() {
        assert_eq!(vigilance().id, terms::KeywordId("702.20/vigilance"));
        assert_eq!(
            vigilance::vigilance().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Tap>(),
                change: terms::Change::Skip {
                    when: logic::Condition::CausedBy(events::Attack::ID),
                },
            })]
        );
    }

    #[test]
    fn swampwalk_is_landwalk_over_swamps() {
        assert_eq!(
            vocabulary::card_text::swampwalk().id,
            terms::KeywordId("702.14/landwalk")
        );
        assert_eq!(
            vocabulary::card_text::swampwalk().params::<terms::LandwalkFilter>(),
            Some(&terms::LandwalkFilter(
                card_text::land() & card_text::subtype(vocabulary::SWAMP)
            ))
        );
    }
}
