use std::collections::BTreeMap;

use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::query::QueryData;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::{App, Component, Entity, Query};

use crate::GameToBeDeleted;
use crate::actions;
use crate::cards;
use crate::damage;
use crate::datalog;
use crate::declarations;
use crate::events;
use crate::history;
use crate::players;
use crate::plugins;
use crate::rules;
use crate::rust;
use crate::testing;
use crate::turns;
use crate::zones;

pub struct MockGame {
    pub(crate) plugin_error: Option<plugins::ApplyError>,
    pub(crate) players: Vec<players::PlayerId>,
    pub(crate) zones: Vec<BTreeMap<zones::ZoneName, Entity>>,
    pub(crate) stack: Entity,
    pub(crate) exile: Entity,
    pub(crate) app: App,
    pub(crate) recorded_actions: Vec<testing::RecordedAction>,
}

#[rustfmt::skip]
impl testing::traits::battle::Battle for MockGame {
    fn new(players: [testing::PlayerSetup; 2]) -> (Self, [testing::TestPlayer; 2]) {
        Self::new(players)
    }

    fn new_on_turn(
        turn_number: u32,
        step: turns::Step,
        players: [testing::PlayerSetup; 2],
    ) -> (Self, [testing::TestPlayer; 2]) {
        Self::builder().turn(turn_number, step).players(players)
    }

    fn play(
        &mut self,
        steps: impl IntoIterator<Item = testing::TestPlayerActions>,
    ) -> Result<(), testing::PlayError> {
        Self::play(self, steps)
    }

    fn as_mock_game(&self) -> &MockGame {
        self
    }

    fn as_mock_game_mut(&mut self) -> &mut MockGame {
        self
    }
}

#[rustfmt::skip]
impl MockGame {
    #[must_use] pub fn take_recorded_actions(&mut self) -> Vec<testing::RecordedAction> { std::mem::take(&mut self.recorded_actions) }
}

impl MockGame {
    #[must_use]
    pub fn new<const N: usize>(
        players: [testing::PlayerSetup; N],
    ) -> (Self, [testing::TestPlayer; N]) {
        let (game, entities) = Self::builder().players(players);
        (game, entities)
    }
}

#[rustfmt::skip]
impl MockGame {
    #[must_use]
    pub fn builder() -> testing::GameBuilder { testing::GameBuilder::default() }

    #[must_use]
    pub fn plugin_error(&self) -> Option<String> { self.plugin_error.as_ref().map(ToString::to_string) }

    #[must_use]
    pub const fn player(&self, player: testing::TestPlayer) -> testing::PlayerView<'_> { testing::PlayerView::from_game_and_player(self, player) }

    #[must_use]
    pub const fn card(&self, card: testing::TestCard) -> testing::CardCheck<'_> { testing::CardCheck::from_game_and_card(self, card) }

    #[must_use]
    pub const fn moved(&self, card: testing::TestCard) -> testing::MoveCheck<'_> { testing::MoveCheck::from_game_and_card(self, card) }

    #[must_use]
    pub fn life(&self, player: impl Into<Entity>) -> i32 { self.app.world().get::<players::Life>(player.into()).map_or(0, |life| **life) }

    #[must_use]
    pub fn mana_pool(&self, player: impl Into<Entity>) -> cards::ManaPool { self.app.world().get::<cards::ManaPool>(player.into()).copied().unwrap_or_default() }

    #[must_use]
    pub fn has<C: Component>(&self, entity: impl Into<Entity>) -> bool { self.app.world().get::<C>(entity.into()).is_some() }

    #[must_use]
    pub fn get<C: Component + Clone>(&self, entity: impl Into<Entity>) -> Option<C> { self.app.world().get::<C>(entity.into()).cloned() }

    #[must_use]
    pub fn is_attacking(&self, card: impl Into<Entity>) -> bool { self.app.world().get::<cards::Attacking>(card.into()).is_some() }

    #[must_use]
    pub fn is_blocking(&self, card: impl Into<Entity>) -> bool { self.app.world().get::<cards::Blocking>(card.into()).is_some() }

    #[must_use]
    pub fn is_tapped(&self, card: impl Into<Entity>) -> bool { self.app.world().get::<cards::Tapped>(card.into()).is_some() }

    #[must_use]
    pub fn has_won(&self, player: impl Into<Entity>) -> bool { self.app.world().get::<players::Won>(player.into()).is_some() }

    #[must_use]
    pub fn has_lost(&self, player: impl Into<Entity>) -> bool { self.app.world().get::<players::Lost>(player.into()).is_some() }

    #[must_use]
    pub fn damage(&self, card: impl Into<Entity>) -> u32 { self.app.world().get::<damage::Damage>(card.into()).map_or(0, |damage| **damage) }

    #[must_use]
    pub fn characteristics_now(&mut self, card: Entity) -> Option<cards::Characteristics> { self.read_rules(|answers, _legal| answers.rules.characteristics(card, false)) }

    #[must_use]
    pub fn pt(&self, card: impl Into<Entity>) -> Option<cards::PowerToughness> { self.app.world().get::<cards::EffectivePT>(card.into()).map(|effective| **effective) }

    #[must_use]
    pub fn turn(&self) -> &turns::Turn { &self.app.world().resource::<turns::TurnState>().turn }

    #[must_use]
    pub fn day_night(&self) -> turns::DayNight { *self.app.world().resource::<turns::DayNight>() }

    #[must_use]
    pub fn priority(&self) -> turns::Priority {
        self.app.world().resource::<turns::TurnState>().priority.clone()
    }

    #[must_use]
    pub fn priority_player(&self) -> Option<players::PlayerId> { self.priority().holder }

    pub fn tick(&mut self) { self.app.update(); }
}

impl MockGame {
    #[must_use]
    pub fn zone_entity(
        &self,
        player: testing::TestPlayer,
        zone: impl Into<zones::ZoneName>,
    ) -> Option<Entity> {
        let zone = zone.into();
        if zone == zones::ZoneName::Stack {
            Some(self.stack)
        } else if zone == zones::ZoneName::Exile {
            Some(self.exile)
        } else {
            self.zones.get((*player.seat).saturating_sub(1))?.get(&zone).copied()
        }
    }

    pub fn pass_priority(&mut self) -> testing::TestResult {
        let player = self.priority().holder.unwrap_or_else(|| self.turn().active);
        self.act(*player, actions::Action::PassPriority)
    }

    pub fn advance_to_next_turn_of(
        &mut self,
        player: testing::TestPlayer,
        after: u32,
    ) -> testing::TestResult {
        for _ in 0..400 {
            if self.turn().active == player.id && self.turn().number > after {
                return Ok(());
            }
            self.pass_priority()?;
        }
        Err(testing::TestError::ActionNotSent(format!(
            "did not reach {player:?}'s next turn after turn {after}, got {:?}",
            self.turn()
        )))
    }

    pub fn pass_until_life_drops(
        &mut self,
        player: testing::TestPlayer,
        expected: i32,
    ) -> testing::TestResult {
        for _ in 0..200 {
            if self.life(player) == expected {
                return Ok(());
            }
            self.pass_priority()?;
        }
        Err(testing::TestError::ActionNotSent(format!(
            "life of {player:?} never reached {expected}, got {}",
            self.life(player)
        )))
    }

    pub fn pass_priority_all(&mut self) -> testing::TestResult {
        let remaining = self
            .players
            .iter()
            .filter(|player| {
                let id: players::PlayerId = **player;
                !self.priority().has_passed(id) && !self.has_lost(*id)
            })
            .count();
        for _ in 0..remaining {
            self.pass_priority()?;
        }
        Ok(())
    }
}

#[atomic_delegates]
impl MockGame {
    #[must_use]
    pub fn p(&self, seat: usize) -> testing::TestPlayer {}

    pub fn act(
        &mut self,
        player: impl Into<Entity>,
        action: actions::Action,
    ) -> testing::TestResult {
    }

    #[must_use]
    pub fn did_rows<E: magic_vocabulary::logic::event::Event>(&self) -> Vec<history::HappenedRow> {}

    pub fn expect(
        &self,
        expected: impl IntoIterator<Item = testing::PlayerSetup>,
    ) -> testing::TestResult {
    }

    #[must_use]
    pub fn revealed_companion(&self) -> Option<Entity> {}

    #[must_use]
    pub fn stack(&self) -> testing::CardsInZone {}

    #[must_use]
    pub fn target_choice(&mut self) -> Option<testing::ExpectedTargets> {}

    #[must_use]
    pub fn trigger_sources(&self) -> Vec<Entity> {}

    #[must_use]
    pub fn last_rejection(&self) -> Option<&actions::Rejected> {}

    #[must_use]
    pub fn rejection_count(&self) -> usize {}

    #[must_use]
    pub fn pending_choice(&self) -> Option<actions::Choice> {}

    pub fn play(
        &mut self,
        actions: impl IntoIterator<Item = testing::TestPlayerActions>,
    ) -> Result<(), testing::PlayError> {
    }

    #[must_use]
    pub fn with_query<D: QueryData, R>(
        &mut self,
        with: impl FnOnce(Query<'_, '_, D::ReadOnly>) -> R,
    ) -> R {
    }

    #[must_use]
    pub fn with_queries<D: QueryData, E: QueryData, R>(
        &mut self,
        with: impl FnOnce(Query<'_, '_, D::ReadOnly>, Query<'_, '_, E::ReadOnly>) -> R,
    ) -> R {
    }

    #[must_use]
    pub fn read_rules<R>(
        &mut self,
        with: impl FnOnce(&datalog::Answers, &actions::LegalActions) -> R,
    ) -> Option<R> {
    }

    #[must_use]
    pub fn cost_now(&mut self, card: Entity) -> Option<cards::Mana> {}

    #[must_use]
    pub fn hand_costs_now(
        &mut self,
        player: testing::TestPlayer,
    ) -> std::collections::BTreeMap<Entity, Option<cards::Mana>> {
    }

    pub fn assert_legal_actions_agree(&mut self) -> testing::TestResult {}
}

#[atomic_delegates]
impl MockGame {
    pub(crate) fn act_checked(
        &mut self,
        index: usize,
        step: &testing::PlayStep,
        player: bevy::prelude::Entity,
        action: actions::Action,
    ) -> Result<(), testing::PlayError> {
    }

    pub(crate) fn cards_in_zone(
        &self,
        player: players::PlayerId,
        zone: zones::ZoneName,
    ) -> Vec<testing::ZoneObject> {
    }

    pub(crate) fn stack_objects(&self) -> Vec<testing::ZoneObject> {}

    pub(crate) fn zone_difference(
        &self,
        player: players::PlayerId,
        zone: zones::ZoneName,
        expected: &[cards::CardDefinition],
    ) -> Option<String> {
    }

    pub(crate) fn check_pick_previews(&mut self, disagreements: &mut Vec<String>) {}

    pub(crate) fn collect_candidates(
        legal: &actions::LegalActions,
    ) -> Vec<(actions::Action, Vec<Entity>, bool)> {
    }

    pub(crate) fn legal_by_card(
        &mut self,
        holder: players::PlayerId,
        card: Entity,
        legality: fn(&rules::Rules, Entity, players::PlayerId) -> rules::Legality,
    ) -> bool {
    }

    pub(crate) fn cast_accepted(
        &mut self,
        holder: players::PlayerId,
        spell: Entity,
        form: magic_vocabulary::terms::CastForm,
    ) -> bool {
    }

    #[must_use]
    pub(crate) fn current_entity(&self, entity: Entity) -> Entity {}

    pub(crate) fn hand_cost_changes(
        &self,
        answers: &datalog::Answers,
        caster: players::PlayerId,
        cards: &[Entity],
    ) -> Result<Vec<(Entity, Entity, usize, u32)>, datalog::TranslationError> {
    }

    pub(crate) fn costs_now(
        &self,
        answers: &datalog::Answers,
        caster: players::PlayerId,
        cards: &[Entity],
    ) -> std::collections::BTreeMap<Entity, Option<cards::Mana>> {
    }
}

impl MockGame {
    pub(crate) fn oracle_verdict(
        &mut self,
        holder: players::PlayerId,
        action: &actions::Action,
    ) -> bool {
        match action.clone() {
            actions::Action::Play(card) => self
                .app
                .world_mut()
                .run_system_once(move |answers: rules::Rules| {
                    rust::Evaluator::legal(
                        &answers,
                        &events::Play {
                            card,
                            player: holder,
                        },
                    )
                })
                .is_ok_and(|outcome| outcome),
            actions::Action::Cast { spell, form } => self.cast_accepted(holder, spell, form),
            actions::Action::DeclareAttackersInBands { attackers, bands } => self
                .app
                .world_mut()
                .run_system_once(move |turn: GameToBeDeleted, answers: datalog::Answers| {
                    declarations::Declarations::validate_attackers_in_bands(
                        &answers, &turn, holder, &attackers, &bands,
                    )
                    .is_ok()
                })
                .is_ok_and(|outcome| outcome),
            actions::Action::DeclareAttackers(attackers) => self
                .app
                .world_mut()
                .run_system_once(move |turn: GameToBeDeleted, answers: datalog::Answers| {
                    declarations::Declarations::validate_attackers(
                        &answers, &turn, holder, &attackers,
                    )
                    .is_ok()
                })
                .is_ok_and(|outcome| outcome),
            actions::Action::DeclareBlockers(assignments) => self
                .app
                .world_mut()
                .run_system_once(move |turn: GameToBeDeleted, answers: datalog::Answers| {
                    declarations::Declarations::validate_blockers(
                        &answers,
                        &turn,
                        holder,
                        &assignments,
                    )
                    .is_ok()
                })
                .is_ok_and(|outcome| outcome),
            actions::Action::Foretell(card) => {
                self.legal_by_card(holder, card, datalog::Solver::foretell_legality)
            }
            actions::Action::Companion(card) => {
                self.legal_by_card(holder, card, datalog::Solver::companion_legality)
            }
            actions::Action::TurnConspiracyFaceUp(card) => self.legal_by_card(
                holder,
                card,
                datalog::Solver::turn_conspiracy_face_up_legality,
            ),
            actions::Action::Suspend(card) => {
                self.legal_by_card(holder, card, datalog::Solver::suspend_legality)
            }
            actions::Action::Plot(card) => {
                self.legal_by_card(holder, card, datalog::Solver::plot_legality)
            }
            actions::Action::TurnFaceUp(permanent) => {
                self.legal_by_card(holder, permanent, datalog::Solver::turn_face_up_legality)
            }
            actions::Action::ActivateAbility { .. }
            | actions::Action::ActivateManaAbility { .. }
            | actions::Action::PassPriority
            | actions::Action::Concede
            | actions::Action::Choose(_)
            | actions::Action::ChooseModes(_)
            | actions::Action::ChooseNumber(_)
            | actions::Action::ChooseReplacement(_)
            | actions::Action::AssignCombatDamage(_) => true,
        }
    }

    pub(crate) fn current_action(&self, action: actions::Action) -> actions::Action {
        match action {
            actions::Action::Play(card) => actions::Action::Play(self.current_entity(card)),
            actions::Action::Cast { spell, form } => actions::Action::Cast {
                spell: self.current_entity(spell),
                form,
            },
            actions::Action::Foretell(card) => actions::Action::Foretell(self.current_entity(card)),
            actions::Action::Plot(card) => actions::Action::Plot(self.current_entity(card)),
            actions::Action::Suspend(card) => actions::Action::Suspend(self.current_entity(card)),
            actions::Action::Companion(card) => {
                actions::Action::Companion(self.current_entity(card))
            }
            actions::Action::TurnConspiracyFaceUp(card) => {
                actions::Action::TurnConspiracyFaceUp(self.current_entity(card))
            }
            actions::Action::TurnFaceUp(card) => {
                actions::Action::TurnFaceUp(self.current_entity(card))
            }
            actions::Action::DeclareAttackers(attackers) => actions::Action::DeclareAttackers(
                attackers.into_iter().map(|attacker| self.current_entity(attacker)).collect(),
            ),
            other => other,
        }
    }

    pub(crate) fn pick_preview_accepts(
        &mut self,
        choice: &actions::PickChoice,
        picked: &[Entity],
    ) -> bool {
        let choice = choice.clone();
        let picked = picked.to_vec();
        self.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| choice.check(&answers, &picked))
            .is_ok_and(|outcome| outcome.is_ok())
    }
}

#[rustfmt::skip]
impl MockGame {

    #[must_use]    pub(crate) fn oracle_engine_accepts(
        &mut self,
        holder: players::PlayerId,
        action: &actions::Action,
    ) -> bool {
        self.oracle_verdict(holder, action)
    }


}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::actions;
    use crate::mana;
    use crate::players;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, HAND, LIBRARY};

    use super::MockGame;

    #[test]
    fn oracle_engine_accepts_checks_play_and_cast() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.app.update();

        assert!(game.oracle_engine_accepts(p1.id, &actions::Action::Play(forest.into())));
        assert!(!game.oracle_engine_accepts(p1.id, &actions::Action::cast(forest.into())));
        Ok(())
    }

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1, P2.battlefield([GRIZZLY_BEARS])]);
        assert_eq!(game.life(p1), 20);
        assert!(game.has::<players::Life>(p1));
        assert_eq!(game.get::<players::Life>(p1), Some(players::Life(20)));
        assert!(!game.is_tapped(p1));
        assert!(!game.has_won(p1));
        assert!(!game.has_lost(p1));
        assert_eq!(game.damage(p1), 0);
        assert_eq!(game.turn().number, 1);
        assert_eq!(game.priority_player(), None);
        assert_eq!(game.priority().holder, None);
        assert!(game.priority().passed.is_empty());
        assert_eq!(game.player(p2).cards_in(BATTLEFIELD).count(), 1);
        assert_eq!(game.stack().count(), 0);

        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(!game.is_attacking(bears));
        assert!(!game.is_blocking(bears));
        assert!(!game.is_tapped(bears));
        assert_eq!(game.damage(bears), 0);
        game.app.update();
        assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
        Ok(())
    }

    #[test]
    fn default_game_has_two_players_twenty_life_and_full_libraries() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1, P2]);
        game.app.update();
        assert_eq!(game.life(p1), 20);
        assert_eq!(game.life(p2), 20);

        for player in [p1, p2] {
            let library = game.player(player).cards_in(LIBRARY);
            assert_eq!(library.count(), 12);
            library.exactly::<12>(GRIZZLY_BEARS)?;
        }
        assert!(game.player(p1).cards_in(HAND).has_no(GRIZZLY_BEARS));
        assert!(game.player(p2).cards_in(HAND).has_no(GRIZZLY_BEARS));

        let turn = game.turn();
        assert_eq!(turn.number, 1);
        assert_eq!(turn.active, p1.id);
        assert_eq!(turn.step, turns::Step::PrecombatMain);
        assert_eq!(game.priority_player(), Some(p1.id));
        Ok(())
    }

    #[test]
    fn overrides_place_cards_and_support_four_players() {
        let (mut game, [p1, p2, ..]) =
            MockGame::builder().turn(3, turns::Step::PostcombatMain).players([
                P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
                P2.active().battlefield([GRIZZLY_BEARS]).library([MURDER]),
                P3,
                P4,
            ]);
        game.app.update();

        assert_ne!(game.p(3), game.p(4));
        assert!(game.app.world().get_entity(Entity::from(game.p(3))).is_ok());
        assert!(game.app.world().get_entity(Entity::from(game.p(4))).is_ok());
        assert!(game.player(p1).cards_in(HAND).has(LIGHTNING_BOLT));
        assert!(game.player(p2).cards_in(BATTLEFIELD).has(GRIZZLY_BEARS));
        assert!(game.player(p2).cards_in(LIBRARY).has(MURDER));
        assert!(game.player(p2).cards_in(LIBRARY).has_no(GRIZZLY_BEARS));
        assert_eq!(game.mana_pool(p1), mana![R]);

        let turn = game.turn();
        assert_eq!(turn.number, 3);
        assert_eq!(turn.active, game.p(2).id);
        assert_eq!(turn.step, turns::Step::PostcombatMain);
        assert_eq!(game.priority_player(), Some(game.p(2).id));
    }

    #[test]
    fn new_builds_the_described_players() {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([DIVINATION]).mana_pool(mana![2, U]), P2]);
        game.app.update();

        assert!(game.player(p1).cards_in(HAND).has(DIVINATION));
        assert!(game.player(p1).cards_in(HAND).has_no(GRIZZLY_BEARS));
        assert_eq!(game.life(p1), 20);
        assert_eq!(game.life(p2), 20);
        assert_eq!(game.mana_pool(p1), mana![2, U]);
        assert_eq!(game.mana_pool(p2), mana![]);

        let turn = game.turn();
        assert_eq!(turn.number, 1);
        assert_eq!(turn.step, turns::Step::PrecombatMain);
        assert_eq!(turn.active, p1.id);
        assert_eq!(game.priority_player(), Some(p1.id));
    }

    #[test]
    fn builder_players_marks_the_active_setup_and_its_turn() {
        let (mut game, [_, p2, ..]) = MockGame::builder()
            .turn(3, turns::Step::PostcombatMain)
            .players([P1, P2.active().battlefield([GRIZZLY_BEARS]), P3, P4]);
        game.app.update();

        assert!(game.player(p2).cards_in(BATTLEFIELD).has(GRIZZLY_BEARS));

        let turn = game.turn();
        assert_eq!(turn.number, 3);
        assert_eq!(turn.step, turns::Step::PostcombatMain);
        assert_eq!(turn.active, p2.id);
        assert_eq!(game.priority_player(), Some(p2.id));
    }

    #[test]
    #[should_panic(expected = "MockGame: P2 listed in position 1")]
    fn players_rejects_a_setup_out_of_seat_order() {
        let _ = MockGame::new([P2, P1]);
    }

    #[test]
    #[should_panic(expected = "MockGame: P1 and P2 are both marked .active()")]
    fn players_rejects_two_active_setups() {
        let _ = MockGame::new([P1.active(), P2.active()]);
    }

    #[test]
    fn characteristics_now_reads_current_keywords() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([WIND_DRAKE, GRAVITY_SPHERE]), P2]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        game.play([p1.pass_priority()])?;
        let current = game.characteristics_now(*drake).expect("Wind Drake characteristics now");
        assert_eq!(current.types, vec![crate::cards::CardType::Creature]);
        assert!(
            current.keywords.iter().all(|keyword| *keyword.id != "702.9/flying"),
            "Gravity Sphere removes flying now: {current:?}",
        );
        Ok(())
    }

    #[test]
    fn fresh_game_has_no_target_or_rejection() {
        let (mut game, [p1, ..]) = MockGame::new([P1, P2]);
        assert!(game.player(p1).cards_in(HAND).has_no(LIGHTNING_BOLT));
        assert!(game.target_choice().is_none());
        assert!(game.last_rejection().is_none());
    }

    #[test]
    fn take_recorded_actions_returns_what_act_and_play_recorded() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        game.pass_priority()?;
        let recorded = game.take_recorded_actions();
        assert_eq!(
            recorded[0].action,
            actions::Action::Cast {
                spell: *bolt,
                form: magic_vocabulary::terms::CastForm::Normal,
            }
        );
        assert_eq!(recorded[1].action, actions::Action::Choose(vec![*p2]));
        assert_eq!(recorded[2].action, actions::Action::PassPriority);
        assert_eq!(game.take_recorded_actions(), Vec::new());
        Ok(())
    }
}
