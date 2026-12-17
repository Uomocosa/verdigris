#[cfg(test)]
mod tests {
    use crate::RESOLUTION_CAUSE;
    use crate::events::AbilityContext;
    use crate::events::Activate;
    use crate::events::AddPhase;
    use crate::events::AddTurn;
    use crate::events::AssignCombatDamage;
    use crate::events::Attack;
    use crate::events::BecomeColor;
    use crate::events::BecomeTarget;
    use crate::events::BeginTheGameOnTheBattlefield;
    use crate::events::Cast;
    use crate::events::Counter;
    use crate::events::Create;
    use crate::events::DealDamage;
    use crate::events::DeclareAttackers;
    use crate::events::DeclareBlocker;
    use crate::events::DeclareBlockers;
    use crate::events::Destroy;
    use crate::events::Discard;
    use crate::events::Draw;
    use crate::events::DrawFromEmptyLibrary;
    use crate::events::GainControl;
    use crate::events::GainKeyword;
    use crate::events::GainLife;
    use crate::events::JoinCombatDamageStep;
    use crate::events::LoseGame;
    use crate::events::LoseLife;
    use crate::events::LoseUnspentMana;
    use crate::events::Mill;
    use crate::events::ModifyPowerToughness;
    use crate::events::MoveToZone;
    use crate::events::OpeningHandAction;
    use crate::events::Play;
    use crate::events::PutCounters;
    use crate::events::Regenerate;
    use crate::events::RegenerationApplied;
    use crate::events::RemoveCounters;
    use crate::events::Sacrifice;
    use crate::events::SetLifeTotal;
    use crate::events::Tap;
    use crate::events::Untap;
    use crate::events::WinGame;
    use bevy::prelude::Entity;
    use vocabulary::PLUS_ONE_PLUS_ONE;
    use vocabulary::POISON;
    use vocabulary::logic;
    use vocabulary::logic::event::Event;
    use vocabulary::logic::event_args::EventArgs;
    use vocabulary::logic::hook_event::HookEvent;
    use vocabulary::terms;

    #[test]
    fn ability_context_args_are_bound() {
        let ability = Entity::PLACEHOLDER;
        let event = AbilityContext {
            spell_or_ability: ability,
        };
        assert_eq!(
            event.arg(AbilityContext::SPELL_OR_ABILITY),
            Some(logic::ArgValue::Entity(ability))
        );
        assert_eq!(AbilityContext::ID, terms::EventId("603.4/ability-context"));
        assert_eq!(
            AbilityContext::HOLDER,
            terms::ArgRef::Arg(AbilityContext::SPELL_OR_ABILITY)
        );
        assert_eq!(AbilityContext::args(), &[AbilityContext::SPELL_OR_ABILITY]);
    }
    #[test]
    fn activate_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = Activate {
            permanent,
            player,
            permanent_symbols: 1,
            ability: 2,
        };
        assert_eq!(
            event.arg(Activate::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Activate::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Activate::PERMANENT_SYMBOLS),
            Some(logic::ArgValue::Amount(1))
        );
        assert_eq!(
            event.arg(Activate::ABILITY),
            Some(logic::ArgValue::Amount(2))
        );
        assert_eq!(Activate::ID, terms::EventId("602.2/activate-ability"));
        assert_eq!(Activate::HOLDER, terms::ArgRef::Arg(Activate::PERMANENT));
        assert_eq!(
            Activate::args(),
            &[
                Activate::PERMANENT,
                Activate::PLAYER,
                Activate::PERMANENT_SYMBOLS,
                Activate::ABILITY
            ]
        );
    }
    #[test]
    fn add_phase_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = AddPhase {
            player,
            phase: logic::Phase::Beginning,
        };
        assert_eq!(
            event.arg(AddPhase::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(AddPhase::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(AddPhase::ID, terms::EventId("500.8/add-phase"));
        assert_eq!(AddPhase::HOLDER, terms::ArgRef::Arg(AddPhase::PLAYER));
        assert_eq!(event.phase, logic::Phase::Beginning);
        assert_eq!(AddPhase::args(), &[AddPhase::PLAYER]);
    }
    #[test]
    fn add_turn_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = AddTurn {
            player,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(AddTurn::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(AddTurn::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(AddTurn::ID, terms::EventId("500.7/add-turn"));
        assert_eq!(AddTurn::HOLDER, terms::ArgRef::Arg(AddTurn::PLAYER));
        assert_eq!(event.cause, terms::EventId("608.2/resolve"));
        assert_eq!(AddTurn::args(), &[AddTurn::PLAYER, AddTurn::CAUSE]);
    }
    #[test]
    fn assign_combat_damage_args_are_bound() {
        let target = Entity::from_raw_u32(1).unwrap();
        let source = Entity::PLACEHOLDER;
        let event = AssignCombatDamage {
            target,
            source,
            amount: 3,
        };
        assert_eq!(
            event.arg(AssignCombatDamage::TARGET),
            Some(logic::ArgValue::Entity(target))
        );
        assert_eq!(
            event.arg(AssignCombatDamage::SOURCE),
            Some(logic::ArgValue::Entity(source))
        );
        assert_eq!(
            AssignCombatDamage::ID,
            terms::EventId("510.1c/assign-combat-damage")
        );
        assert_eq!(
            AssignCombatDamage::HOLDER,
            terms::ArgRef::Arg(AssignCombatDamage::SOURCE)
        );
        assert_eq!(
            AssignCombatDamage::args(),
            &[
                AssignCombatDamage::TARGET,
                AssignCombatDamage::SOURCE,
                AssignCombatDamage::AMOUNT,
            ]
        );
    }
    #[test]
    fn attack_args_are_bound() {
        assert_eq!(Attack::ID, terms::EventId("508.1a/attack"));
        assert_eq!(Attack::HOLDER, terms::ArgRef::Arg(Attack::ATTACKER));
        assert_eq!(Attack::args(), &[Attack::ATTACKER, Attack::PLAYER,]);
        let event = Attack {
            attacker: Entity::PLACEHOLDER,
            player: terms::PlayerId(Entity::PLACEHOLDER),
        };
        assert_eq!(
            event.arg(Attack::ATTACKER),
            Some(logic::ArgValue::Entity(Entity::PLACEHOLDER))
        );
    }
    #[test]
    fn become_target_args_are_bound() {
        let target = Entity::PLACEHOLDER;
        let spell = Entity::from_raw_u32(1).unwrap();
        let event = BecomeTarget {
            target: terms::ObjectOrPlayer::Object(target),
            targeted_by: spell,
        };
        assert_eq!(
            event.arg(BecomeTarget::TARGET),
            Some(logic::ArgValue::ObjectOrPlayer(
                terms::ObjectOrPlayer::Object(target)
            ))
        );
        assert_eq!(
            event.arg(BecomeTarget::TARGETED_BY),
            Some(logic::ArgValue::Entity(spell))
        );
        assert_eq!(BecomeTarget::ID, terms::EventId("601.2c/become-target"));
        assert_eq!(
            BecomeTarget::HOLDER,
            terms::ArgRef::Arg(BecomeTarget::TARGET)
        );
        assert_eq!(
            BecomeTarget::args(),
            &[BecomeTarget::TARGET, BecomeTarget::TARGETED_BY,]
        );
        assert_eq!(
            BecomeTarget::kinds(),
            &[terms::ArgKind::ObjectOrPlayer, terms::ArgKind::Entity,]
        );
    }
    #[test]
    fn begin_the_game_on_the_battlefield_args_are_bound() {
        let card = Entity::PLACEHOLDER;
        let event = BeginTheGameOnTheBattlefield { card };
        assert_eq!(
            event.arg(BeginTheGameOnTheBattlefield::CARD),
            Some(logic::ArgValue::Entity(card))
        );
        assert_eq!(
            BeginTheGameOnTheBattlefield::ID,
            terms::EventId("103.6a/begin-the-game-on-the-battlefield")
        );
        assert_eq!(
            BeginTheGameOnTheBattlefield::HOLDER,
            terms::ArgRef::Arg(BeginTheGameOnTheBattlefield::CARD)
        );
        assert_eq!(
            BeginTheGameOnTheBattlefield::args(),
            &[BeginTheGameOnTheBattlefield::CARD,]
        );
    }
    #[test]
    fn cast_args_are_bound() {
        assert_eq!(Cast::ID, terms::EventId("601.2a/cast"));
        assert_eq!(Cast::HOLDER, terms::ArgRef::Arg(Cast::CASTER));
        assert_eq!(Cast::args(), &[Cast::SPELL, Cast::CASTER,]);
    }
    #[test]
    fn counter_args_are_bound() {
        let spell = Entity::PLACEHOLDER;
        let event = Counter {
            spell,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Counter::SPELL),
            Some(logic::ArgValue::Entity(spell))
        );
        assert_eq!(
            event.arg(Counter::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Counter::ID, terms::EventId("701.6a/counter"));
        assert_eq!(Counter::HOLDER, terms::ArgRef::Arg(Counter::SPELL));
        assert_eq!(Counter::args(), &[Counter::SPELL, Counter::CAUSE,]);
    }
    #[test]
    fn create_args_are_bound() {
        let token = Entity::PLACEHOLDER;
        let event = Create { token };
        assert_eq!(
            event.arg(Create::TOKEN),
            Some(logic::ArgValue::Entity(token))
        );
        assert_eq!(Create::ID, terms::EventId("111.1/create"));
        assert_eq!(Create::HOLDER, terms::ArgRef::Arg(Create::TOKEN));
        assert_eq!(Create::args(), &[Create::TOKEN,]);
    }
    #[test]
    fn deal_damage_args_are_bound() {
        let source = Entity::PLACEHOLDER;
        let recipient = Entity::from_raw_u32(1).unwrap();
        let event = DealDamage {
            source,
            recipient,
            amount: 3,
            cause: RESOLUTION_CAUSE,
        };
        assert_eq!(
            event.arg(DealDamage::RECIPIENT),
            Some(logic::ArgValue::Entity(recipient))
        );
        assert_eq!(DealDamage::ID, terms::EventId("120.3/deal-damage"));
        assert_eq!(DealDamage::HOLDER, terms::ArgRef::Arg(DealDamage::SOURCE));
        assert_eq!(
            event.arg(DealDamage::SOURCE),
            Some(logic::ArgValue::Entity(source))
        );
        assert_eq!(
            event.arg(DealDamage::AMOUNT),
            Some(logic::ArgValue::Amount(3))
        );
        assert_eq!(
            DealDamage::args(),
            &[
                DealDamage::SOURCE,
                DealDamage::RECIPIENT,
                DealDamage::AMOUNT,
                DealDamage::CAUSE,
            ]
        );
    }
    #[test]
    fn declare_attackers_args_are_bound() {
        assert_eq!(
            DeclareAttackers::ID,
            terms::EventId("508.1a/declare-attackers")
        );
        assert_eq!(
            DeclareAttackers::HOLDER,
            terms::ArgRef::Arg(DeclareAttackers::ATTACKERS)
        );
        assert_eq!(DeclareAttackers::args(), &[DeclareAttackers::ATTACKERS,]);
        let attackers = vec![Entity::PLACEHOLDER];
        let event = DeclareAttackers {
            attackers: attackers.clone(),
        };
        assert_eq!(
            event.arg(DeclareAttackers::ATTACKERS),
            Some(logic::ArgValue::Entities(attackers))
        );
    }
    #[test]
    fn declare_blocker_args_are_bound() {
        assert_eq!(DeclareBlocker::ID, terms::EventId("509.1a/declare-blocker"));
        assert_eq!(
            DeclareBlocker::HOLDER,
            terms::ArgRef::Arg(DeclareBlocker::BLOCKER)
        );
        let event = DeclareBlocker {
            blocker: Entity::PLACEHOLDER,
            attacker: Entity::from_raw_u32(1).unwrap(),
            player: terms::PlayerId(Entity::PLACEHOLDER),
        };
        assert_eq!(
            event.arg(DeclareBlocker::BLOCKER),
            Some(logic::ArgValue::Entity(Entity::PLACEHOLDER))
        );
        assert_eq!(
            DeclareBlocker::args(),
            &[
                DeclareBlocker::BLOCKER,
                DeclareBlocker::ATTACKER,
                DeclareBlocker::PLAYER,
            ]
        );
    }
    #[test]
    fn declare_blockers_args_are_bound() {
        assert_eq!(
            DeclareBlockers::ID,
            terms::EventId("509.1a/declare-blockers")
        );
        assert_eq!(
            DeclareBlockers::HOLDER,
            terms::ArgRef::Arg(DeclareBlockers::BLOCKERS)
        );
        assert_eq!(DeclareBlockers::args(), &[DeclareBlockers::BLOCKERS]);
        let blockers = vec![Entity::PLACEHOLDER];
        let event = DeclareBlockers {
            blockers: blockers.clone(),
        };
        assert_eq!(
            event.arg(DeclareBlockers::BLOCKERS),
            Some(logic::ArgValue::Entities(blockers))
        );
    }
    #[test]
    fn destroy_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let event = Destroy {
            permanent,
            cause: terms::EventId("704.5g/lethal-damage"),
        };
        assert_eq!(
            event.arg(Destroy::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Destroy::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId(
                "704.5g/lethal-damage"
            )))
        );
        assert_eq!(Destroy::ID, terms::EventId("701.8a/destroy"));
        assert_eq!(Destroy::HOLDER, terms::ArgRef::Arg(Destroy::PERMANENT));
        assert_eq!(Destroy::args(), &[Destroy::PERMANENT, Destroy::CAUSE,]);
    }
    #[test]
    fn discard_args_are_bound() {
        let card = Entity::PLACEHOLDER;
        let event = Discard {
            cards: vec![card],
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Discard::CARDS),
            Some(logic::ArgValue::Entities(vec![card]))
        );
        assert_eq!(
            event.arg(Discard::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Discard::ID, terms::EventId("701.9a/discard"));
        assert_eq!(Discard::HOLDER, Discard::CARDS.owner());
        assert_eq!(Discard::args(), &[Discard::CARDS, Discard::CAUSE,]);
    }
    #[test]
    fn draw_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = Draw {
            player,
            amount: 2,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Draw::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Draw::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Draw::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Draw::ID, terms::EventId("121.1/draw"));
        assert_eq!(Draw::HOLDER, terms::ArgRef::Arg(Draw::PLAYER));
        assert_eq!(Draw::args(), &[Draw::PLAYER, Draw::AMOUNT, Draw::CAUSE,]);
    }
    #[test]
    fn draw_from_empty_library_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = DrawFromEmptyLibrary { player };
        assert_eq!(
            event.arg(DrawFromEmptyLibrary::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(DrawFromEmptyLibrary::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            DrawFromEmptyLibrary::ID,
            terms::EventId("121.4/draw-from-empty-library")
        );
        assert_eq!(
            DrawFromEmptyLibrary::HOLDER,
            terms::ArgRef::Arg(DrawFromEmptyLibrary::PLAYER)
        );
        assert_eq!(
            DrawFromEmptyLibrary::args(),
            &[DrawFromEmptyLibrary::PLAYER]
        );
    }
    #[test]
    fn gain_life_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = GainLife { player, amount: 2 };
        assert_eq!(
            event.arg(GainLife::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(GainLife::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(GainLife::ID, terms::EventId("119.3/gain-life"));
        assert_eq!(GainLife::HOLDER, terms::ArgRef::Arg(GainLife::PLAYER));
        assert_eq!(GainLife::args(), &[GainLife::PLAYER, GainLife::AMOUNT,]);
    }
    #[test]
    fn join_combat_damage_step_args_are_bound() {
        let creature = Entity::PLACEHOLDER;
        let event = JoinCombatDamageStep { creature };
        assert_eq!(
            event.arg(JoinCombatDamageStep::CREATURE),
            Some(logic::ArgValue::Entity(creature))
        );
        assert_eq!(
            JoinCombatDamageStep::ID,
            terms::EventId("510.4/join-combat-damage-step")
        );
        assert_eq!(
            JoinCombatDamageStep::HOLDER,
            terms::ArgRef::Arg(JoinCombatDamageStep::CREATURE)
        );
        assert_eq!(
            JoinCombatDamageStep::args(),
            &[JoinCombatDamageStep::CREATURE,]
        );
    }
    #[test]
    fn lose_game_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = LoseGame { player };
        assert_eq!(
            event.arg(LoseGame::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(LoseGame::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(LoseGame::ID, terms::EventId("104.3/lose-game"));
        assert_eq!(LoseGame::HOLDER, terms::ArgRef::Arg(LoseGame::PLAYER));
        assert_eq!(LoseGame::args(), &[LoseGame::PLAYER]);
    }
    #[test]
    fn lose_life_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = LoseLife { player, amount: 2 };
        assert_eq!(
            event.arg(LoseLife::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(LoseLife::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(LoseLife::ID, terms::EventId("119.3/lose-life"));
        assert_eq!(LoseLife::HOLDER, terms::ArgRef::Arg(LoseLife::PLAYER));
        assert_eq!(LoseLife::args(), &[LoseLife::PLAYER, LoseLife::AMOUNT,]);
    }
    #[test]
    fn lose_unspent_mana_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = LoseUnspentMana { player };
        assert_eq!(
            event.arg(LoseUnspentMana::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(LoseUnspentMana::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            LoseUnspentMana::ID,
            terms::EventId("106.4/lose-unspent-mana")
        );
        assert_eq!(
            LoseUnspentMana::HOLDER,
            terms::ArgRef::Arg(LoseUnspentMana::PLAYER)
        );
        assert_eq!(LoseUnspentMana::args(), &[LoseUnspentMana::PLAYER]);
    }
    #[test]
    fn mill_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = Mill {
            player,
            amount: 2,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Mill::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Mill::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Mill::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Mill::ID, terms::EventId("701.17a/mill"));
        assert_eq!(Mill::HOLDER, terms::ArgRef::Arg(Mill::PLAYER));
        assert_eq!(Mill::args(), &[Mill::PLAYER, Mill::AMOUNT, Mill::CAUSE,]);
    }
    #[test]
    fn opening_hand_action_args_are_bound() {
        let card = terms::CardId(Entity::PLACEHOLDER);
        let event = OpeningHandAction { card };
        assert_eq!(event.card(), card);
        assert_eq!(
            OpeningHandAction::ID,
            terms::EventId("103.6/opening-hand-action")
        );
        assert_eq!(OpeningHandAction::args(), &[OpeningHandAction::CARD]);
    }
    #[test]
    fn play_args_are_bound() {
        assert_eq!(Play::ID, terms::EventId("305.1/play"));
        assert_eq!(Play::HOLDER, terms::ArgRef::Arg(Play::PLAYER));
        assert_eq!(Play::args(), &[Play::CARD, Play::PLAYER,]);
    }
    #[test]
    fn put_counters_args_are_bound() {
        let recipient = Entity::PLACEHOLDER;
        let event = PutCounters {
            recipient,
            kind: POISON,
            amount: 3,
        };
        assert_eq!(
            event.arg(PutCounters::RECIPIENT),
            Some(logic::ArgValue::Entity(recipient))
        );
        assert_eq!(
            event.arg(PutCounters::AMOUNT),
            Some(logic::ArgValue::Amount(3))
        );
        assert_eq!(PutCounters::ID, terms::EventId("122.6/put-counters"));
        assert_eq!(
            PutCounters::HOLDER,
            terms::ArgRef::Arg(PutCounters::RECIPIENT)
        );
        assert_eq!(
            PutCounters::args(),
            &[PutCounters::RECIPIENT, PutCounters::AMOUNT,]
        );
    }
    #[test]
    fn move_to_zone_args_are_bound() {
        let object = Entity::PLACEHOLDER;
        let from = Entity::PLACEHOLDER;
        let to = Entity::PLACEHOLDER;
        let event = MoveToZone {
            object,
            from: Some(from),
            to,
            cause: terms::EventId("608.2/resolve"),
            counters: Vec::new(),
            is_entering_tapped: false,
            then: None,
        };
        assert_eq!(
            event.arg(MoveToZone::OBJECT),
            Some(logic::ArgValue::Entity(object))
        );
        assert_eq!(
            event.arg(MoveToZone::FROM),
            Some(logic::ArgValue::Entity(from))
        );
        assert_eq!(
            MoveToZone {
                from: None,
                ..event.clone()
            }
            .arg(MoveToZone::FROM),
            None,
            "400.7: an object created in a zone has no prior zone"
        );
        assert_eq!(event.arg(MoveToZone::TO), Some(logic::ArgValue::Entity(to)));
        assert_eq!(
            event.arg(MoveToZone::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(MoveToZone::ID, terms::EventId("400.6/move-to-zone"));
        assert_eq!(MoveToZone::HOLDER, terms::ArgRef::Arg(MoveToZone::OBJECT));
        assert_eq!(
            MoveToZone::args(),
            &[
                MoveToZone::OBJECT,
                MoveToZone::TO,
                MoveToZone::FROM,
                MoveToZone::CAUSE,
            ]
        );
    }
    #[test]
    fn regenerate_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let event = Regenerate {
            permanent,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Regenerate::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Regenerate::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Regenerate::ID, terms::EventId("701.19a/regenerate"));
        assert_eq!(
            Regenerate::HOLDER,
            terms::ArgRef::Arg(Regenerate::PERMANENT)
        );
        assert_eq!(
            Regenerate::args(),
            &[Regenerate::PERMANENT, Regenerate::CAUSE,]
        );
    }
    #[test]
    fn regeneration_applied_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let event = RegenerationApplied {
            permanent,
            cause: terms::EventId("701.8a/destroy"),
        };
        assert_eq!(
            event.arg(RegenerationApplied::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(RegenerationApplied::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("701.8a/destroy")))
        );
        assert_eq!(
            RegenerationApplied::ID,
            terms::EventId("701.19a/regeneration-applied")
        );
        assert_eq!(
            RegenerationApplied::HOLDER,
            terms::ArgRef::Arg(RegenerationApplied::PERMANENT)
        );
        assert_eq!(
            RegenerationApplied::args(),
            &[RegenerationApplied::PERMANENT, RegenerationApplied::CAUSE,]
        );
    }
    #[test]
    fn remove_counters_args_are_bound() {
        let recipient = Entity::PLACEHOLDER;
        let cause = terms::EventId("704.5q/counter-cancellation");
        let event = RemoveCounters {
            recipient,
            kind: PLUS_ONE_PLUS_ONE,
            amount: 1,
            cause,
        };
        assert_eq!(
            event.arg(RemoveCounters::RECIPIENT),
            Some(logic::ArgValue::Entity(recipient))
        );
        assert_eq!(
            event.arg(RemoveCounters::KIND),
            Some(logic::ArgValue::Counter(PLUS_ONE_PLUS_ONE))
        );
        assert_eq!(
            event.arg(RemoveCounters::AMOUNT),
            Some(logic::ArgValue::Amount(1))
        );
        assert_eq!(
            event.arg(RemoveCounters::CAUSE),
            Some(logic::ArgValue::Event(cause))
        );
        assert_eq!(RemoveCounters::ID, terms::EventId("122.3/remove-counters"));
        assert_eq!(
            RemoveCounters::HOLDER,
            terms::ArgRef::Arg(RemoveCounters::RECIPIENT)
        );
        assert_eq!(
            RemoveCounters::args(),
            &[
                RemoveCounters::RECIPIENT,
                RemoveCounters::KIND,
                RemoveCounters::AMOUNT,
                RemoveCounters::CAUSE,
            ]
        );
    }
    #[test]
    fn sacrifice_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let source = Entity::from_raw_u32(1).unwrap();
        let event = Sacrifice {
            permanent,
            cause: terms::EventId("608.2/resolve"),
            player: terms::PlayerId(Entity::PLACEHOLDER),
            source,
        };
        assert_eq!(
            event.arg(Sacrifice::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Sacrifice::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(
            event.arg(Sacrifice::SOURCE),
            Some(logic::ArgValue::Entity(source))
        );
        assert_eq!(Sacrifice::ID, terms::EventId("701.21a/sacrifice"));
        assert_eq!(Sacrifice::HOLDER, terms::ArgRef::Arg(Sacrifice::PERMANENT));
        assert_eq!(
            Sacrifice::args(),
            &[
                Sacrifice::PERMANENT,
                Sacrifice::CAUSE,
                Sacrifice::PLAYER,
                Sacrifice::SOURCE,
            ]
        );
    }
    #[test]
    fn tap_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let event = Tap {
            permanent,
            cause: terms::EventId("508.1a/declare-attackers"),
        };
        assert_eq!(
            event.arg(Tap::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Tap::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId(
                "508.1a/declare-attackers"
            )))
        );
        assert_eq!(Tap::ID, terms::EventId("701.26a/tap"));
        assert_eq!(Tap::HOLDER, terms::ArgRef::Arg(Tap::PERMANENT));
        assert_eq!(Tap::args(), &[Tap::PERMANENT, Tap::CAUSE,]);
    }
    #[test]
    fn untap_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let event = Untap {
            permanent,
            cause: terms::EventId("502.3/untap-step"),
        };
        assert_eq!(
            event.arg(Untap::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Untap::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("502.3/untap-step")))
        );
        assert_eq!(Untap::ID, terms::EventId("701.26b/untap"));
        assert_eq!(Untap::HOLDER, terms::ArgRef::Arg(Untap::PERMANENT));
        assert_eq!(Untap::args(), &[Untap::PERMANENT, Untap::CAUSE,]);
    }
    #[test]
    fn win_game_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = WinGame { player };
        assert_eq!(
            event.arg(WinGame::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(WinGame::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(WinGame::ID, terms::EventId("104.2/win-game"));
        assert_eq!(WinGame::HOLDER, terms::ArgRef::Arg(WinGame::PLAYER));
        assert_eq!(WinGame::args(), &[WinGame::PLAYER]);
    }
    #[test]
    fn modify_power_toughness_args_are_bound() {
        let target = Entity::PLACEHOLDER;
        let event = ModifyPowerToughness {
            target,
            power: 1,
            toughness: 2,
            duration: terms::Duration::UntilEndOfTurn,
            cause: RESOLUTION_CAUSE,
        };
        assert_eq!(
            event.arg(ModifyPowerToughness::TARGET),
            Some(logic::ArgValue::Entity(target))
        );
        assert_eq!(
            event.arg(ModifyPowerToughness::CAUSE),
            Some(logic::ArgValue::Event(RESOLUTION_CAUSE))
        );
        assert_eq!(
            ModifyPowerToughness::ID,
            terms::EventId("613.4c/modify-power-toughness")
        );
        assert_eq!(
            ModifyPowerToughness::HOLDER,
            terms::ArgRef::Arg(ModifyPowerToughness::TARGET)
        );
        assert_eq!(
            ModifyPowerToughness::args(),
            &[ModifyPowerToughness::TARGET, ModifyPowerToughness::CAUSE]
        );
    }
    #[test]
    fn gain_keyword_args_are_bound() {
        let target = Entity::PLACEHOLDER;
        let event = GainKeyword {
            target,
            keyword: logic::Keyword::from_plain(terms::KeywordId("test/keyword"), Vec::new),
            duration: terms::Duration::Instant,
            cause: RESOLUTION_CAUSE,
        };
        assert_eq!(
            event.arg(GainKeyword::TARGET),
            Some(logic::ArgValue::Entity(target))
        );
        assert_eq!(
            event.arg(GainKeyword::CAUSE),
            Some(logic::ArgValue::Event(RESOLUTION_CAUSE))
        );
        assert_eq!(GainKeyword::ID, terms::EventId("613.1f/gain-keyword"));
        assert_eq!(GainKeyword::HOLDER, terms::ArgRef::Arg(GainKeyword::TARGET));
        assert_eq!(
            GainKeyword::args(),
            &[GainKeyword::TARGET, GainKeyword::CAUSE]
        );
    }
    #[test]
    fn gain_control_args_are_bound() {
        let object = Entity::PLACEHOLDER;
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = GainControl {
            object,
            player,
            duration: terms::Duration::UntilEndOfTurn,
        };
        assert_eq!(
            event.arg(GainControl::OBJECT),
            Some(logic::ArgValue::Entity(object))
        );
        assert_eq!(
            event.arg(GainControl::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(GainControl::ID, terms::EventId("613.1b/gain-control"));
        assert_eq!(GainControl::HOLDER, terms::ArgRef::Arg(GainControl::OBJECT));
        assert_eq!(
            GainControl::args(),
            &[GainControl::OBJECT, GainControl::PLAYER]
        );
    }
    #[test]
    fn become_color_args_are_bound() {
        let target = Entity::PLACEHOLDER;
        let event = BecomeColor {
            target,
            colors: vec![terms::Color::Blue],
            cause: RESOLUTION_CAUSE,
        };
        assert_eq!(
            event.arg(BecomeColor::TARGET),
            Some(logic::ArgValue::Entity(target))
        );
        assert_eq!(
            event.arg(BecomeColor::CAUSE),
            Some(logic::ArgValue::Event(RESOLUTION_CAUSE))
        );
        assert_eq!(BecomeColor::ID, terms::EventId("613.1e/become-color"));
        assert_eq!(BecomeColor::HOLDER, terms::ArgRef::Arg(BecomeColor::TARGET));
        assert_eq!(
            BecomeColor::args(),
            &[BecomeColor::TARGET, BecomeColor::CAUSE]
        );
    }
    #[test]
    fn set_life_total_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = SetLifeTotal {
            player,
            total: 20,
            cause: RESOLUTION_CAUSE,
        };
        assert_eq!(
            event.arg(SetLifeTotal::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(SetLifeTotal::CAUSE),
            Some(logic::ArgValue::Event(RESOLUTION_CAUSE))
        );
        assert_eq!(SetLifeTotal::ID, terms::EventId("119.5/set-life-total"));
        assert_eq!(
            SetLifeTotal::HOLDER,
            terms::ArgRef::Arg(SetLifeTotal::PLAYER)
        );
        assert_eq!(
            SetLifeTotal::args(),
            &[SetLifeTotal::PLAYER, SetLifeTotal::CAUSE]
        );
    }
}
