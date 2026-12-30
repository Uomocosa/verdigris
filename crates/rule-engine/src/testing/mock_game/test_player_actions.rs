use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;

use crate::actions;
use crate::testing;
use crate::turns;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestPlayerActions {
    pub(crate) player: testing::TestPlayer,
    pub(crate) steps: Vec<testing::PlayStep>,
}

#[atomic_delegates]
impl TestPlayerActions {
    #[must_use]
    pub const fn of(player: testing::TestPlayer) -> Self {}

    #[must_use]
    pub fn from_cast(player: testing::TestPlayer, spell: Entity) -> Self {}
}

#[atomic_delegates]
impl TestPlayerActions {
    #[must_use]
    pub fn declare_attackers<const N: usize>(self, attackers: [testing::TestCard; N]) -> Self {}

    #[must_use]
    pub fn declare_attackers_in_bands<const A: usize, const B: usize>(
        self,
        bands: [[testing::TestCard; A]; B],
    ) -> Self {
    }

    #[must_use]
    pub fn declare_blockers<const N: usize>(
        self,
        blocks: [(testing::TestCard, testing::TestCard); N],
    ) -> Self {
    }

    #[must_use]
    pub fn discard<const N: usize>(self, cards: [testing::TestCard; N]) -> Self {}

    #[must_use]
    pub fn choose<const N: usize>(self, cards: [testing::TestCard; N]) -> Self {}

    pub fn exile<const N: usize>(self, cards: [testing::TestCard; N]) -> Self {}

    #[must_use]
    pub fn sacrifice<const N: usize>(self, cards: [testing::TestCard; N]) -> Self {}

    #[must_use]
    pub fn tap<const N: usize>(self, cards: [testing::TestCard; N]) -> Self {}

    #[must_use]
    pub fn reveal<const N: usize>(self, cards: [testing::TestCard; N]) -> Self {}

    #[must_use]
    pub fn order_triggers<const N: usize>(self, triggers: [impl Into<Entity>; N]) -> Self {}

    #[must_use]
    pub fn arrange_graveyard<const N: usize>(self, cards: [testing::TestCard; N]) -> Self {}

    #[must_use]
    pub fn assign_combat_damage<const N: usize>(
        self,
        assignments: [(testing::Targets, u32); N],
    ) -> Self {
    }
}

#[rustfmt::skip]
impl TestPlayerActions {
    #[must_use]
    pub fn targeting(self, targets: impl Into<testing::Targets>) -> Self { self.act(actions::Action::Choose(targets.into().into_entities())) }

    #[must_use]
    pub fn choose_replacement(self, index: usize) -> Self { self.act(actions::Action::ChooseReplacement(index)) }

    #[must_use]
    pub fn choose_modes(self, modes: &[usize]) -> Self { self.act(actions::Action::ChooseModes(modes.to_vec())) }

    #[must_use]
    pub fn choose_number(self, value: u32) -> Self { self.act(actions::Action::ChooseNumber(value)) }

    #[must_use]
    pub fn pass_priority(self) -> Self { self.act(actions::Action::PassPriority) }

    #[must_use]
    pub fn concede(self) -> Self { self.act(actions::Action::Concede) }

    #[must_use]
    pub fn play_land(self, land: testing::TestCard) -> Self { self.act(actions::Action::Play(land.into())) }

    #[must_use]
    pub fn turn_face_up(self, permanent: testing::TestCard) -> Self { self.act(actions::Action::TurnFaceUp(permanent.into())) }

    #[must_use]
    pub fn turn_conspiracy_face_up(self, card: testing::TestCard) -> Self { self.act(actions::Action::TurnConspiracyFaceUp(card.into())) }

    #[must_use]
    pub fn plot(self, card: testing::TestCard) -> Self { self.act(actions::Action::Plot(card.into())) }

    #[must_use]
    pub fn foretell(self, card: testing::TestCard) -> Self { self.act(actions::Action::Foretell(card.into())) }

    #[must_use]
    pub fn companion(self, card: testing::TestCard) -> Self { self.act(actions::Action::Companion(card.into())) }

    #[must_use]
    pub fn suspend(self, card: testing::TestCard) -> Self { self.act(actions::Action::Suspend(card.into())) }

    #[must_use]
    pub fn choose_defending_player(self, defender: testing::TestPlayer) -> Self { self.act(actions::Action::Choose(vec![defender.into()])) }

    #[must_use]
    pub fn keep_legendary(self, card: testing::TestCard) -> Self { self.act(actions::Action::Choose(vec![card.into()])) }
}

impl TestPlayerActions {
    #[must_use]
    pub fn accept(self) -> Self {
        let player = *self.player;
        self.with_step(testing::PlayStep::AnswerMay {
            player,
            is_accepted: true,
        })
    }

    #[must_use]
    pub fn decline(self) -> Self {
        let player = *self.player;
        self.with_step(testing::PlayStep::AnswerMay {
            player,
            is_accepted: false,
        })
    }

    #[must_use]
    pub fn activate_ability(self, ability: testing::TestAbility) -> Self {
        let player = *self.player;
        self.with_step(testing::PlayStep::Activate(player, ability))
    }

    #[must_use]
    pub fn cast(self, spell: impl Into<Entity>) -> Self {
        let player = *self.player;
        let spell = spell.into();
        self.with_step(testing::PlayStep::Act(player, actions::Action::cast(spell)))
    }

    #[must_use]
    pub fn cast_in_form(
        self,
        spell: impl Into<Entity>,
        form: magic_vocabulary::terms::CastForm,
    ) -> Self {
        let player = *self.player;
        let spell = spell.into();
        self.with_step(testing::PlayStep::Act(
            player,
            actions::Action::from_cast_in_form(spell, form),
        ))
    }

    #[must_use]
    pub fn pass_to(self, step: turns::Step) -> Self {
        let player = *self.player;
        self.with_step(testing::PlayStep::AutoPass {
            player,
            until: testing::AutoPassUntil::StepStarts(step),
        })
    }

    #[must_use]
    pub fn end_current_step(self) -> Self {
        let player = *self.player;
        self.with_step(testing::PlayStep::AutoPass {
            player,
            until: testing::AutoPassUntil::NextStep,
        })
    }

    #[must_use]
    pub fn end_phase(self) -> Self {
        let player = *self.player;
        self.with_step(testing::PlayStep::AutoPass {
            player,
            until: testing::AutoPassUntil::NextPhase,
        })
    }

    #[must_use]
    pub fn end_turn(self) -> Self {
        let player = *self.player;
        self.with_step(testing::PlayStep::AutoPass {
            player,
            until: testing::AutoPassUntil::OwnNextTurn,
        })
    }
}

impl TestPlayerActions {
    pub(crate) fn with_step(mut self, step: testing::PlayStep) -> Self {
        self.steps.push(step);
        self
    }

    pub(crate) fn act(self, action: actions::Action) -> Self {
        let player = *self.player;
        self.with_step(testing::PlayStep::Act(player, action))
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::World;

    use crate::actions;
    use crate::testing;
    use crate::turns;

    use super::TestPlayerActions;

    #[test]
    fn test_usage() {
        let mut world = World::new();
        let caster = world.spawn_empty().id();
        let player = testing::TestPlayer::from_entity_and_seat(caster, testing::PlayerSeat(1));

        assert_eq!(TestPlayerActions::of(player).steps, Vec::new());
        assert_eq!(
            player.accept().steps,
            vec![testing::PlayStep::AnswerMay {
                player: caster,
                is_accepted: true
            }]
        );
        assert_eq!(
            player.decline().steps,
            vec![testing::PlayStep::AnswerMay {
                player: caster,
                is_accepted: false
            }]
        );
        assert_eq!(
            player.pass_to(turns::Step::PostcombatMain).steps,
            vec![testing::PlayStep::AutoPass {
                player: caster,
                until: testing::AutoPassUntil::StepStarts(turns::Step::PostcombatMain),
            }]
        );
    }

    #[test]
    fn targeting_answers_with_the_chosen_targets() {
        let mut world = World::new();
        let caster = world.spawn_empty().id();
        let target = world.spawn_empty().id();

        assert_eq!(
            testing::TestPlayerActions::of(testing::TestPlayer::from_entity_and_seat(
                caster,
                testing::PlayerSeat(1)
            ))
            .targeting(target)
            .steps,
            vec![testing::PlayStep::Act(
                caster,
                actions::Action::Choose(vec![target])
            )]
        );
    }

    #[test]
    fn choosing_a_replacement_answers_with_its_option_index() {
        let mut world = World::new();
        let chooser = world.spawn_empty().id();

        assert_eq!(
            testing::TestPlayerActions::of(testing::TestPlayer::from_entity_and_seat(
                chooser,
                testing::PlayerSeat(1)
            ))
            .choose_replacement(1)
            .steps,
            vec![testing::PlayStep::Act(
                chooser,
                actions::Action::ChooseReplacement(1)
            )]
        );
    }
}
