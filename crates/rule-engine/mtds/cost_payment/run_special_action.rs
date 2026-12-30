use bevy::prelude::Entity;

use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

use crate::Attempt;
use crate::Did;
use crate::actions;
use crate::players;
use crate::rules;
use crate::stack;

pub fn run_special_action<E: Event>(
    run: &mut stack::SpecialActionRun<'_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_, E>,
    card: Entity,
    player: players::PlayerId,
    event: E,
    keyword: terms::KeywordId,
    legality_of: fn(&rules::Rules, Entity, players::PlayerId) -> rules::Legality,
    rejection: fn(Entity) -> actions::Rejected,
    cannot_log: &'static str,
    cannot_pay_log: &'static str,
) {
    let legality = {
        let rules = run.sets.p1();
        legality_of(&rules, card, player)
    };
    if legality != rules::Legality::Legal {
        bevy::log::trace!(
            target: "verdigris::116.2",
            ?card,
            player = ?player,
            ?legality,
            "{cannot_log}"
        );
        run.rejected.write(rejection(card));
        return;
    }
    let planned = {
        let rules = run.sets.p1();
        rules.special_action_move(card, player, E::ID, keyword)
    };
    let Some(planned) = planned else {
        run.rejected.write(rejection(card));
        return;
    };
    let paid = run.sets.p0().pay_total_cost(
        run.commands,
        card,
        &stack::UnpaidCost {
            mana: planned.cost,
            permanent: None,
            self_cost: None,
            tap_others: None,
            exile_materials: None,
        },
        player,
        None,
        None,
        None,
        None,
        None,
    );
    if !paid {
        bevy::log::trace!(
            target: "verdigris::116.2",
            ?card,
            player = ?player,
            "{cannot_pay_log}"
        );
        run.rejected.write(rejection(card));
        return;
    }
    run.did.write(Did(event));
    run.sets.p0().announcer.zone_moves.write(Attempt(planned.movement));
}

// no test_usage necessary
