use bevy::prelude::Entity;
use derive_more::Deref;

use crate::players;
use crate::testing;
use crate::turns;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deref)]
pub struct TestPlayer {
    #[deref(forward)]
    pub(crate) id: players::PlayerId,
    pub(crate) seat: testing::PlayerSeat,
}

impl TestPlayer {
    #[must_use]
    pub(crate) const fn from_entity_and_seat(entity: Entity, seat: testing::PlayerSeat) -> Self {
        Self {
            id: players::PlayerId(entity),
            seat,
        }
    }
}

#[rustfmt::skip]
impl From<TestPlayer> for Entity {
    fn from(player: TestPlayer) -> Self { *player.id }
}

#[rustfmt::skip]
impl PartialEq<TestPlayer> for Entity {
    fn eq(&self, other: &TestPlayer) -> bool { *self == **other }
}

#[rustfmt::skip]
impl TestPlayer {
    #[must_use]
    pub fn activate_ability(self, ability: testing::TestAbility) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).activate_ability(ability) }

    #[must_use]
    pub fn cast(self, spell: impl Into<Entity>) -> testing::TestPlayerActions { testing::TestPlayerActions::from_cast(self, spell.into()) }

    #[must_use]
    pub fn cast_in_form(self, spell: impl Into<Entity>, form: magic_vocabulary::terms::CastForm) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).cast_in_form(spell, form) }

    #[must_use]
    pub fn pass_priority(self) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).pass_priority() }

    #[must_use]
    pub fn concede(self) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).concede() }

    #[must_use]
    pub fn declare_attackers<const N: usize>(self, attackers: [testing::TestCard; N]) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).declare_attackers(attackers) }

    #[must_use]
    pub fn declare_attackers_in_bands<const A: usize, const B: usize>(self, bands: [[testing::TestCard; A]; B]) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).declare_attackers_in_bands(bands) }

    #[must_use]
    pub fn declare_blockers<const N: usize>(self, blocks: [(testing::TestCard, testing::TestCard); N]) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).declare_blockers(blocks) }

    #[must_use]
    pub fn play_land(self, land: testing::TestCard) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).play_land(land) }

    #[must_use]
    pub fn turn_face_up(self, permanent: testing::TestCard) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).turn_face_up(permanent) }

    #[must_use]
    pub fn turn_conspiracy_face_up(self, card: testing::TestCard) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).turn_conspiracy_face_up(card) }

    #[must_use]
    pub fn plot(self, card: testing::TestCard) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).plot(card) }

    #[must_use]
    pub fn foretell(self, card: testing::TestCard) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).foretell(card) }

    #[must_use]
    pub fn suspend(self, card: testing::TestCard) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).suspend(card) }

    #[must_use]
    pub fn companion(self, card: testing::TestCard) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).companion(card) }

    #[must_use]
    pub fn discard<const N: usize>(self, cards: [testing::TestCard; N]) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).discard(cards) }

    #[must_use]
    pub fn choose<const N: usize>(self, cards: [testing::TestCard; N]) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).choose(cards) }

    #[must_use]
    pub fn exile<const N: usize>(self, cards: [testing::TestCard; N]) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).exile(cards) }

    #[must_use]
    pub fn sacrifice<const N: usize>(self, cards: [testing::TestCard; N]) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).sacrifice(cards) }
    #[must_use]
    pub fn tap<const N: usize>(self, cards: [testing::TestCard; N]) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).tap(cards) }
    #[must_use]
    pub fn reveal<const N: usize>(self, cards: [testing::TestCard; N]) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).reveal(cards) }

    #[must_use]
    pub fn keep_legendary(self, card: testing::TestCard) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).keep_legendary(card) }

    #[must_use]
    pub fn order_triggers<const N: usize>(self, triggers: [impl Into<Entity>; N]) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).order_triggers(triggers) }

    #[must_use]
    pub fn choose_replacement(self, index: usize) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).choose_replacement(index) }

    #[must_use]
    pub fn accept(self) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).accept() }

    #[must_use]
    pub fn decline(self) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).decline() }

    #[must_use]
    pub fn arrange_graveyard<const N: usize>(self, cards: [testing::TestCard; N]) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).arrange_graveyard(cards) }

    #[must_use]
    pub fn assign_combat_damage<const N: usize>(self, assignments: [(testing::Targets, u32); N]) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).assign_combat_damage(assignments) }

    #[must_use]
    pub fn choose_defending_player(self, defender: Self) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).choose_defending_player(defender) }

    #[must_use]
    pub fn pass_to(self, step: turns::Step) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).pass_to(step) }

    #[must_use]
    pub fn end_current_step(self) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).end_current_step() }

    #[must_use]
    pub fn end_phase(self) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).end_phase() }

    #[must_use]
    pub fn end_turn(self) -> testing::TestPlayerActions { testing::TestPlayerActions::of(self).end_turn() }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{Entity, World};

    use crate::actions;
    use crate::players;
    use crate::testing;
    use crate::turns;

    #[test]
    fn test_usage() {
        let mut world = World::new();
        let entity = world.spawn_empty().id();
        let player = testing::TestPlayer::from_entity_and_seat(entity, testing::PlayerSeat(1));

        assert_eq!(Entity::from(player), entity);
        assert_eq!(player.id, players::PlayerId(entity));
        assert_eq!(*player, entity);
        assert_eq!(*player.seat, 1);
        assert_eq!(
            player.pass_to(turns::Step::PostcombatMain).steps,
            vec![testing::PlayStep::AutoPass {
                player: entity,
                until: testing::AutoPassUntil::StepStarts(turns::Step::PostcombatMain),
            }]
        );
        assert_eq!(
            player.end_turn().steps,
            vec![testing::PlayStep::AutoPass {
                player: entity,
                until: testing::AutoPassUntil::OwnNextTurn,
            }]
        );
        assert_eq!(
            player.choose_replacement(0).steps,
            vec![testing::PlayStep::Act(
                entity,
                actions::Action::ChooseReplacement(0)
            )]
        );
        assert_eq!(
            player.accept().steps,
            vec![testing::PlayStep::AnswerMay {
                player: entity,
                is_accepted: true
            }]
        );
        assert_eq!(
            player.decline().steps,
            vec![testing::PlayStep::AnswerMay {
                player: entity,
                is_accepted: false
            }]
        );
    }
}
