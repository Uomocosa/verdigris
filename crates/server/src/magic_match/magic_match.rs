use std::collections::BTreeMap;

use atomic_delegate_macros::atomic_delegates;
use verdigris_rule_engine::turns;

use crate::magic_match::{ChoiceOffer, ManaOffer, OfferedMove, PreparedMove};
use crate::{BoardSnapshot, EngineHost, GameFormat, MatchError, MoveKind, NumberedMove, View};

pub struct MagicMatch {
    pub(crate) format: GameFormat,
    pub(crate) deck_names: Vec<String>,
    pub(crate) host: EngineHost,
    pub(crate) revision: u64,
    pub(crate) auto_pass: [bool; 2],
    pub(crate) starting_seat: u32,
    pub(crate) offered: [Vec<OfferedMove>; 2],
    pub(crate) hidden_ids: BTreeMap<u64, u64>,
    pub(crate) hidden_rng: u64,
    pub(crate) declared_step: Option<turns::Step>,
}

#[atomic_delegates]
impl MagicMatch {
    pub(crate) fn from_prepared(
        turn_number: u32,
        step: verdigris_rule_engine::turns::Step,
        setups: [verdigris_rule_engine::testing::PlayerSetup; 2],
    ) -> Self {
    }
}

impl MagicMatch {
    pub fn new(format: GameFormat, deck_names: &[String], seed: u64) -> Result<Self, MatchError> {
        if deck_names.len() != 2 {
            return Err(MatchError::WrongNumberOfDecks);
        }
        let (host, starting_seat) = Self::build_host(format, deck_names, seed)?;
        let mut game = Self {
            format,
            deck_names: deck_names.to_vec(),
            host,
            revision: 0,
            auto_pass: [true, true],
            starting_seat,
            offered: [Vec::new(), Vec::new()],
            hidden_ids: std::collections::BTreeMap::new(),
            hidden_rng: seed ^ 0xE703_7ED1_A0B4_28DB,
            declared_step: None,
        };
        game.settle();
        Ok(game)
    }

    #[must_use]
    pub fn from_engine_host(mut host: EngineHost, starting_seat: u32) -> Self {
        host.game.tick();
        Self {
            format: GameFormat::OneVsOne,
            deck_names: Self::ready_deck_names(GameFormat::OneVsOne),
            host,
            revision: 0,
            auto_pass: [false, false],
            starting_seat: starting_seat.min(1),
            offered: [Vec::new(), Vec::new()],
            hidden_ids: std::collections::BTreeMap::new(),
            hidden_rng: 0xE703_7ED1_A0B4_28DB,
            declared_step: None,
        }
    }

    #[must_use]
    pub fn ready_deck_names(format: GameFormat) -> Vec<String> {
        match format {
            GameFormat::OneVsOne => vec!["Green-Red".to_owned(), "Blue-Black".to_owned()],
            GameFormat::CommanderOneVsOne => Self::commander_names(),
        }
    }
}

#[rustfmt::skip]
impl MagicMatch {
    pub const fn host_mut(&mut self) -> &mut EngineHost { &mut self.host }
}

#[atomic_delegates]
impl MagicMatch {
    #[must_use]
    pub fn view(&mut self, seat: u32) -> View {}

    pub fn take(
        &mut self,
        seat: u32,
        revision: u64,
        moves: &[u32],
        amounts: &[u32],
    ) -> Result<(), MatchError> {
    }

    pub fn set_auto_pass(&mut self, seat: u32, enabled: bool) {}

    pub fn restart(&mut self, seed: u64) {}
}

#[atomic_delegates]
impl MagicMatch {
    pub(crate) const fn plain_offer(
        prepared: PreparedMove,
        text: String,
        card: Option<u64>,
        kind: MoveKind,
    ) -> ChoiceOffer {
    }

    pub(crate) fn push_numbered(
        seat: u32,
        offer: ChoiceOffer,
        numbered: &mut Vec<NumberedMove>,
        offered: &mut Vec<OfferedMove>,
    ) {
    }

    pub(crate) fn mode_text(
        definition: &verdigris_rule_engine::cards::CardDefinition,
        source_name: &str,
        mode: usize,
    ) -> Option<String> {
    }

    pub(crate) fn mode_filter_words(
        condition: &verdigris_rule_engine::prelude::Condition,
    ) -> Option<String> {
    }

    pub(crate) fn build_host(
        format: GameFormat,
        deck_names: &[String],
        seed: u64,
    ) -> Result<(EngineHost, u32), MatchError> {
    }

    pub(crate) fn settle(&mut self) {}

    pub(crate) fn offered_moves(
        &mut self,
        seat: u32,
        board: &BoardSnapshot,
    ) -> (Vec<NumberedMove>, Vec<OfferedMove>) {
    }

    pub(crate) fn pseudonym_for(&mut self, real_id: u64) -> u64 {}

    #[must_use]
    pub(crate) fn mana_moves(&self, board: &BoardSnapshot, seat: u32) -> Vec<ManaOffer> {}

    pub(crate) fn display_name(
        &self,
        board: &BoardSnapshot,
        entity: bevy::prelude::Entity,
    ) -> String {
    }

    pub(crate) fn choice_moves(
        &mut self,
        seat: u32,
        board: &BoardSnapshot,
    ) -> (Vec<NumberedMove>, Vec<OfferedMove>) {
    }

    pub(crate) fn tap_for_cast(
        &mut self,
        seat: u32,
        spell: bevy::prelude::Entity,
        form: verdigris_rule_engine::actions::CastForm,
    ) -> Result<(), MatchError> {
    }

    pub(crate) fn color_identity(
        definition: &verdigris_rule_engine::cards::CardDefinition,
    ) -> Vec<verdigris_rule_engine::cards::Color> {
    }

    pub(crate) fn commander_pool(
        identity: &[verdigris_rule_engine::cards::Color],
        excluded: &str,
    ) -> Vec<verdigris_rule_engine::cards::CardDefinition> {
    }

    pub(crate) fn commander_names() -> Vec<String> {}

    pub(crate) fn commander_deck(
        name: &str,
        seed: u64,
        seat: usize,
    ) -> Result<
        (
            verdigris_rule_engine::cards::CardDefinition,
            Vec<verdigris_rule_engine::cards::CardDefinition>,
        ),
        MatchError,
    > {
    }

    pub(crate) fn pick_offers(
        &self,
        board: &BoardSnapshot,
        pick: &verdigris_rule_engine::actions::PickChoice,
        legal: &verdigris_rule_engine::actions::LegalActions,
    ) -> Vec<ChoiceOffer> {
    }

    pub(crate) fn damage_offers(
        &self,
        board: &BoardSnapshot,
        damage: &verdigris_rule_engine::actions::CombatDamageChoice,
    ) -> Vec<ChoiceOffer> {
    }

    pub(crate) fn mode_offers(
        &self,
        board: &BoardSnapshot,
        modes: &verdigris_rule_engine::actions::ModeChoice,
        legal: &verdigris_rule_engine::actions::LegalActions,
    ) -> Vec<ChoiceOffer> {
    }

    pub(crate) fn number_offers(
        &self,
        board: &BoardSnapshot,
        number: &verdigris_rule_engine::actions::NumberChoice,
        legal: &verdigris_rule_engine::actions::LegalActions,
    ) -> Vec<ChoiceOffer> {
    }

    pub(crate) fn legal_offers(
        &mut self,
        board: &BoardSnapshot,
        seat: u32,
        legal: &verdigris_rule_engine::actions::LegalActions,
    ) -> (Vec<ChoiceOffer>, bool, bool) {
    }

    pub(crate) fn combat_offers(
        &self,
        board: &BoardSnapshot,
        legal: &verdigris_rule_engine::actions::LegalActions,
    ) -> Vec<ChoiceOffer> {
    }

    pub(crate) fn thing_name(
        &self,
        board: &BoardSnapshot,
        entity: bevy::prelude::Entity,
    ) -> String {
    }

    pub(crate) fn submit(
        &mut self,
        seat: u32,
        action: verdigris_rule_engine::actions::Action,
    ) -> Result<(), MatchError> {
    }

    pub(crate) fn perform_selected(
        &mut self,
        seat: u32,
        amounts: &[u32],
        selected: &[OfferedMove],
    ) -> Result<(), MatchError> {
    }

    pub(crate) fn assign_mana_source(
        slot: usize,
        fits: &[Vec<usize>],
        seen: &mut Vec<usize>,
        paid_by: &mut Vec<Option<usize>>,
    ) -> bool {
    }

    pub(crate) fn mana_plan(
        &self,
        board: &BoardSnapshot,
        seat: u32,
        cost: &[verdigris_rule_engine::cards::ManaSymbol],
    ) -> Result<
        Vec<(
            bevy::prelude::Entity,
            verdigris_rule_engine::cards::ManaType,
        )>,
        MatchError,
    > {
    }

    pub(crate) fn refusal(&self, rejected: verdigris_rule_engine::actions::Rejected) -> MatchError {
    }

    pub(crate) fn choice_action(
        &self,
        kind: &str,
        amounts: &[u32],
        selected: &[OfferedMove],
    ) -> Result<verdigris_rule_engine::actions::Action, MatchError> {
    }

    pub(crate) fn spell_cost(
        &mut self,
        board: &BoardSnapshot,
        seat: u32,
        spell: bevy::prelude::Entity,
        form: verdigris_rule_engine::actions::CastForm,
    ) -> Option<Vec<verdigris_rule_engine::cards::ManaSymbol>> {
    }

    pub(crate) fn commander_pool_from(
        definitions: &[verdigris_rule_engine::cards::CardDefinition],
        identity: &[verdigris_rule_engine::cards::Color],
        excluded: &str,
    ) -> Vec<verdigris_rule_engine::cards::CardDefinition> {
    }

    pub(crate) const fn next_random(state: &mut u64) -> u64 {}
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::actions;
    use verdigris_rule_engine::turns;

    use crate::magic_match::PreparedMove;
    use crate::{GameFormat, MagicMatch, MoveKind, View};

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let starting = game.host.snapshot(0).players.iter().position(|_| true).expect("a seat");
        let _ = starting;
        let seat = game.starting_seat;
        let view = game.view(seat);
        assert_eq!(view.players.len(), 2);
        assert_eq!(
            view.players[usize::try_from(seat).expect("a seat")].life,
            20
        );
        assert_eq!(
            view.players[usize::try_from(seat).expect("a seat")].hand.len(),
            7,
            "seven cards are dealt"
        );
        assert!(
            view.moves.iter().any(|candidate| candidate.kind == MoveKind::Pass),
            "the starting seat can pass: {:?}",
            view.moves
        );
        assert!(
            view.moves.iter().any(|candidate| candidate.kind == MoveKind::Concede),
            "the starting seat can concede: {:?}",
            view.moves
        );
        let revision = view.revision;
        let land_move = view
            .moves
            .iter()
            .find(|candidate| candidate.kind == MoveKind::Play)
            .map(|candidate| candidate.number);
        assert_eq!(
            MagicMatch::ready_deck_names(GameFormat::OneVsOne),
            vec!["Green-Red".to_owned(), "Blue-Black".to_owned()]
        );
        assert!(matches!(
            MagicMatch::new(GameFormat::OneVsOne, &["Green-Red".to_owned()], 7),
            Err(crate::MatchError::WrongNumberOfDecks)
        ));
        assert!(matches!(
            MagicMatch::new(GameFormat::CommanderOneVsOne, &decks, 7),
            Err(crate::MatchError::UnknownDeck)
        ));
        if let Some(number) = land_move {
            game.take(seat, revision, &[number], &[]).expect("playing the land is accepted");
            let after = game.view(seat);
            assert!(
                after.revision > revision,
                "a taken move raises the revision"
            );
        }
    }

    #[test]
    fn a_seeded_random_player_reaches_the_end_or_the_turn_limit_in_each_format() {
        for (format, most) in [
            (GameFormat::OneVsOne, 12),
            (GameFormat::CommanderOneVsOne, 6),
        ] {
            let decks = MagicMatch::ready_deck_names(format);
            let mut game = MagicMatch::new(format, &decks, 42).expect("a ready game");
            let mut state = 99_u64;
            let mut steps = 0_u32;
            let subset = |numbers: Vec<u32>, minimum: u32, maximum: u32, state: &mut u64| {
                let span = u64::from(maximum.saturating_sub(minimum)).saturating_add(1);
                let wanted = minimum
                    + u32::try_from(MagicMatch::next_random(state).rem_euclid(span)).unwrap_or(0);
                let mut shuffled = numbers;
                shuffled.sort_by_key(|_| MagicMatch::next_random(state));
                shuffled
                    .into_iter()
                    .take(usize::try_from(wanted).unwrap_or(0))
                    .collect::<Vec<u32>>()
            };
            let kind_numbers = |view: &View, kind: MoveKind| {
                view.moves
                    .iter()
                    .filter(|candidate| candidate.kind == kind)
                    .map(|candidate| candidate.number)
                    .collect::<Vec<u32>>()
            };
            let mut stalled = false;
            'outer: for _ in 0..most {
                for seat in [0_u32, 1] {
                    let view = game.view(seat);
                    if view.is_game_over {
                        break 'outer;
                    }
                    let real: Vec<u32> = view
                        .moves
                        .iter()
                        .filter(|candidate| candidate.kind != MoveKind::Concede)
                        .map(|candidate| candidate.number)
                        .collect();
                    if real.is_empty() {
                        continue;
                    }
                    let pending = game.host.game.pending_choice();
                    let may_declare = pending.is_none()
                        && view.priority_seat == Some(seat)
                        && game.declared_step != Some(view.step);
                    let range = match &pending {
                        Some(actions::Choice::Pick(pick)) => Some((pick.count.min, pick.count.max)),
                        Some(actions::Choice::Modes(modes)) => {
                            Some((modes.count.min, modes.count.max))
                        }
                        _ => None,
                    };
                    let (numbers, amounts): (Vec<u32>, Vec<u32>) = if let Some(
                        actions::Choice::CombatDamage(damage),
                    ) = &pending
                    {
                        damage.needed.iter().filter_map(|required| game.offered[usize::try_from(seat).unwrap_or(0)].iter().find(|candidate| matches!(candidate.prepared, PreparedMove::Damage { source, .. } if source == required.source)).map(|found| (found.number, required.amount))).unzip()
                    } else if matches!(&pending, Some(actions::Choice::Replacement(_)))
                        || matches!(&pending, Some(actions::Choice::Pick(pick)) if *pick.id == *verdigris_rule_engine::ORDER_TRIGGERS)
                    {
                        stalled = true;
                        break 'outer;
                    } else if let Some((minimum, maximum)) = range {
                        (subset(real, minimum, maximum, &mut state), Vec::new())
                    } else if may_declare && view.step == turns::Step::DeclareAttackers {
                        let attackers: Vec<u32> = kind_numbers(&view, MoveKind::Attacker);
                        let count = u32::try_from(attackers.len()).unwrap_or(0);
                        (subset(attackers, 0, count, &mut state), Vec::new())
                    } else if may_declare
                        && view.step == turns::Step::DeclareBlockers
                        && view.active_seat != seat
                    {
                        let mut seen_blockers: Vec<bevy::prelude::Entity> = Vec::new();
                        let mut first_per_blocker: Vec<u32> = Vec::new();
                        for candidate in &game.offered[usize::try_from(seat).unwrap_or(0)] {
                            if let PreparedMove::Blocker(assignment) = candidate.prepared
                                && !seen_blockers.contains(&assignment.blocker)
                            {
                                seen_blockers.push(assignment.blocker);
                                first_per_blocker.push(candidate.number);
                            }
                        }
                        let count = u32::try_from(first_per_blocker.len()).unwrap_or(0);
                        (subset(first_per_blocker, 0, count, &mut state), Vec::new())
                    } else {
                        (subset(real, 1, 1, &mut state), Vec::new())
                    };
                    game.take(seat, view.revision, &numbers, &amounts).unwrap_or_else(|error| panic!("{format:?} seat {seat} moves {numbers:?} amounts {amounts:?} refused: {error}; moves: {:?}", view.moves));
                    steps = steps.saturating_add(1);
                    break;
                }
            }
            let ended = game.view(0).is_game_over;
            assert!(
                ended || steps >= most,
                "{format:?} ended={ended} stalled={stalled} steps={steps}"
            );
        }
    }
}
