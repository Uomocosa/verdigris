use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{
    Commands, Entity, MessageReader, MessageWriter, Query, ResMut, With, not, on_message,
};

use crate::Attempt;
use crate::StateBasedActionsPerformed;
use crate::actions;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;

const CAUSE: rules::EventId = rules::EventId("704.5u/sector-designations");

type Creatures<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static cards::Controller),
    (With<cards::Creature>, With<cards::OnBattlefield>),
>;

const SECTORS: [magic_vocabulary::terms::Designation; 3] = [
    magic_vocabulary::keywords::space_sculptor::ALPHA_SECTOR,
    magic_vocabulary::keywords::space_sculptor::BETA_SECTOR,
    magic_vocabulary::keywords::space_sculptor::GAMMA_SECTOR,
];

fn written_sectors(
    permanents: impl Iterator<Item = Entity>,
    answers: &rules::Rules,
) -> Vec<magic_vocabulary::terms::Designation> {
    let mut sectors: Vec<magic_vocabulary::terms::Designation> = Vec::new();
    for permanent in permanents {
        for choice in answers.characteristics(permanent, false).sector_choices {
            for sector in choice.sectors {
                if !sectors.contains(&sector) {
                    sectors.push(sector);
                }
            }
        }
    }
    if sectors.is_empty() {
        sectors.extend(SECTORS);
    }
    sectors
}

/// 704.5u If a permanent with space sculptor and any creatures without a sector designation
/// are on the battlefield, each player who controls one or more of those creatures and
/// doesn’t control a permanent with space sculptor chooses a sector designation for each of
/// those creatures they control. Then, each other player who controls one or more of those
/// creatures chooses a sector designation for each of those creatures they control. See rule
/// 702.158, “Space Sculptor.”
///
/// # See also
///
/// 702.158b A sector designation is a designation a permanent can have. The sector
/// designations are alpha sector, beta sector, and gamma sector. Only permanents can have a
/// sector designation. Once a permanent gets a sector designation, it keeps it until no
/// player controls a permanent with space sculptor or an ability whose source has space
/// sculptor. A sector designation is not part of the permanent’s copiable values.
///
/// 702.158c Any time a permanent with space sculptor and any creatures without a sector
/// designation are on the battlefield at the same time, each player who controls one or more
/// of those creatures and doesn’t control a permanent with space sculptor chooses a sector
/// designation for each of those creatures they control. Then, each other player who controls
/// one or more of those creatures chooses a sector designation for each of those creatures
/// they control. This is a state-based action (see rule 704.5u).
///
/// # Notes
///
/// Writing the asks does not set `StateBasedActionsPerformed` (the legend rule's shape,
/// `r704_5j`): restarting this pass in the same frame would ask the same questions again
/// before the queue shows them.
///
/// The choice for each creature is a `NumberChoice` of 0, 1, or 2 — alpha, beta, gamma — with
/// the creature as its source: the shared choice machinery has no sector-shaped choice, and
/// a sector is one of three numbered options here. Asks already queued are not re-asked
/// while they wait (`AskQueue::ingest` dedupes state-based `Number` asks), and `702.158b`'s end
/// condition is this same pass: with no space-sculptor permanent controlled, every sector
/// designation is removed. A permanent with space sculptor is one whose characteristics
/// carry the written sector choice (`sector_choices`, 702.158c): an ability whose source
/// has space sculptor (702.158b) counts the same way, because `characteristics` already
/// includes granted keywords, so a creature granted space sculptor keeps sectors assigned.
/// The designations offered and removed are the written ones, in written order; the three
/// of 702.158b are named here only for the removal pass, when no sculptor remains to write
/// them. Within one player, creatures are asked in query order;
/// 702.158c fixes only the order between the two groups of players.
///
/// Asks are written one creature at a time, in the CR’s order: while a sector ask is open, no
/// state-based actions run (117.5), so an answer sits unread until the ask is answered — asking
/// for every creature at once would leave earlier answers to expire before
/// `assign_the_chosen_sectors` runs, and those creatures would be asked again. One at a time,
/// each answer is assigned before the next creature is asked (702.158b: once a permanent gets a
/// sector designation, it keeps it). The pass that carries the answer writes no ask either
/// (`not(on_message::<Answered>)` below).
pub fn r704_5u_sector_designations() -> ScheduleConfigs<ScheduleSystem> {
    (
        assign_the_chosen_sectors,
        ask_for_sectors.run_if(not(on_message::<actions::Answered>)),
    )
        .chain()
}

fn assign_the_chosen_sectors(
    mut answered: MessageReader<actions::Answered>,
    mut sectors: MessageWriter<Attempt<events::BecomeDesignation>>,
    mut performed: ResMut<StateBasedActionsPerformed>,
    creatures: Query<Entity, With<cards::OnBattlefield>>,
    permanents: Query<Entity, With<cards::OnBattlefield>>,
    designated: Query<&cards::Designations>,
    answers: rules::Rules,
) {
    let written = written_sectors(permanents.iter(), &answers);
    for answer in answered.read() {
        let actions::Choice::Number(choice) = &answer.choice else {
            continue;
        };
        if choice.maximum != u32::try_from(written.len().saturating_sub(1)).unwrap_or(u32::MAX) {
            continue;
        }
        let actions::Action::ChooseNumber(value) = &answer.answer else {
            continue;
        };
        let Some(designation) = usize::try_from(*value).ok().and_then(|index| written.get(index))
        else {
            continue;
        };
        if creatures.get(choice.source).is_err() {
            continue;
        }
        if designated
            .get(choice.source)
            .is_ok_and(|held| written.iter().any(|sector| held.contains(*sector)))
        {
            continue;
        }
        bevy::log::trace!(
            target: "verdigris::704.5u",
            creature = ?choice.source,
            designation = ?designation,
            "a sector designation is chosen for the creature"
        );
        sectors.write(Attempt(events::BecomeDesignation {
            object: choice.source,
            designation: *designation,
            cause: CAUSE,
        }));
        **performed = true;
    }
}

fn ask_for_sectors(
    mut asks: MessageWriter<actions::Ask>,
    mut performed: ResMut<StateBasedActionsPerformed>,
    mut commands: Commands,
    players: players::Players,
    permanents: Query<(Entity, &cards::Controller), With<cards::OnBattlefield>>,
    creatures: Creatures<'_, '_>,
    designated: Query<(Entity, &cards::Designations)>,
    answers: rules::Rules,
) {
    let sculptors: Vec<Entity> = permanents
        .iter()
        .filter(|(permanent, _)| {
            !answers.characteristics(*permanent, false).sector_choices.is_empty()
        })
        .map(|(permanent, _)| permanent)
        .collect();
    let written = written_sectors(permanents.iter().map(|(permanent, _)| permanent), &answers);
    if sculptors.is_empty() {
        remove_sector_designations(&mut commands, &mut performed, &designated, &written);
        return;
    }
    let sculptor_controllers: Vec<players::PlayerId> = permanents
        .iter()
        .filter(|(permanent, _)| sculptors.contains(permanent))
        .map(|(_, controller)| **controller)
        .collect();
    let without_sector: Vec<(Entity, players::PlayerId)> = creatures
        .iter()
        .filter(|(creature, _)| {
            !designated
                .get(*creature)
                .is_ok_and(|(_, held)| written.iter().any(|sector| held.contains(*sector)))
        })
        .map(|(creature, controller)| (creature, **controller))
        .collect();
    if without_sector.is_empty() {
        return;
    }
    let mut asks_in_order: Vec<actions::Ask> = Vec::new();
    for controls_sculptor in [false, true] {
        for player in players.still_in_the_game() {
            if sculptor_controllers.contains(&player.id) == controls_sculptor {
                for (creature, controller) in &without_sector {
                    if *controller == player.id {
                        asks_in_order.push(actions::Ask(actions::Choice::Number(
                            actions::NumberChoice {
                                player: player.id,
                                source: *creature,
                                maximum: u32::try_from(written.len().saturating_sub(1))
                                    .unwrap_or(u32::MAX),
                            },
                        )));
                    }
                }
            }
        }
    }
    bevy::log::trace!(
        target: "verdigris::704.5u",
        asks = asks_in_order.len(),
        creatures = ?without_sector,
        "choose a sector designation for each creature without one"
    );
    if let Some(first_ask) = asks_in_order.first() {
        asks.write(first_ask.clone());
    }
}

fn remove_sector_designations(
    commands: &mut Commands,
    performed: &mut ResMut<StateBasedActionsPerformed>,
    designated: &Query<(Entity, &cards::Designations)>,
    sectors: &[magic_vocabulary::terms::Designation],
) {
    for (holder, held) in designated.iter() {
        let mut remaining = held.clone();
        let mut removed_any = false;
        for sector in sectors {
            removed_any |= remaining.remove(*sector);
        }
        if removed_any {
            bevy::log::trace!(
                target: "verdigris::702.158b",
                holder = ?holder,
                "no permanent with space sculptor is controlled, so the sector designation ends"
            );
            if remaining.is_empty() {
                commands.entity(holder).remove::<cards::Designations>();
            } else {
                commands.entity(holder).insert(remaining);
            }
            ***performed = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use magic_vocabulary::keywords::space_sculptor::{ALPHA_SECTOR, BETA_SECTOR};
    use magic_vocabulary::terms::Designation;

    #[test]
    fn creatures_are_assigned_sectors_opponents_first_and_lose_them_without_a_sculptor()
    -> TestResult {
        fn sector_of(
            game: &MockGame,
            creature: impl Into<bevy::prelude::Entity>,
        ) -> Option<Designation> {
            let held = game.get::<cards::Designations>(creature)?;
            [
                ALPHA_SECTOR,
                BETA_SECTOR,
                magic_vocabulary::keywords::space_sculptor::GAMMA_SECTOR,
            ]
            .iter()
            .copied()
            .find(|sector| held.contains(*sector))
        }

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SPACE_BELEREN, GRIZZLY_BEARS]),
            P2.battlefield([GIANT_SPIDER]).hand([CAPSIZE]).mana_pool(mana![U, U, 1]),
        ]);
        let [beleren] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPACE_BELEREN)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
        let [capsize] = game.player(p2).cards_in(HAND).exactly::<1>(CAPSIZE)?;

        game.pass_priority()?;
        assert_eq!(
            game.pending_choice().map(|choice| choice.player()),
            Some(p2.id),
            "702.158c: the player who doesn't control a permanent with space sculptor chooses first"
        );
        game.play([TestPlayerActions::of(p2).choose_number(1)])?;
        game.play([TestPlayerActions::of(p1).choose_number(0)])?;
        assert_eq!(
            sector_of(&game, spider),
            Some(BETA_SECTOR),
            "702.158b: the spider is in beta sector"
        );
        assert_eq!(
            sector_of(&game, bears),
            Some(ALPHA_SECTOR),
            "702.158b: the bears are in alpha sector"
        );

        game.play([p2.cast(capsize).decline()])?;
        game.play([
            TestPlayerActions::of(p2).targeting(beleren).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.pass_priority_all()?;
        assert!(
            game.moved(beleren).to(HAND).of(p1),
            "Space Beleren was returned to its owner's hand"
        );
        assert_eq!(
            sector_of(&game, bears),
            None,
            "702.158b: no player controls a permanent with space sculptor, so sector designations end"
        );
        assert_eq!(sector_of(&game, spider), None);
        Ok(())
    }
}
