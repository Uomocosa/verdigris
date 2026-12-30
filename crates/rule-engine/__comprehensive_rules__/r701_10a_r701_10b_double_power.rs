use bevy::prelude::{Entity, MessageReader, MessageWriter, Query};

use crate::Attempt;
use crate::BATTLEFIELD;
use crate::RESOLUTION_CAUSE;
use crate::cards;
use crate::effects;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;
use magic_vocabulary::terms;

/// 701.10a Doubling a creature’s power and/or toughness creates a continuous effect. This effect
/// modifies that creature’s power and/or toughness but doesn’t set those characteristics to a
/// specific value. See rule 613.4c.
///
/// 701.10b To double a creature’s power, that creature gets +X/+0, where X is that creature’s
/// power as the spell or ability that doubles its power resolves. Similarly, an effect that
/// doubles a creature’s toughness gives it +0/+X, where X is that creature’s toughness. Doubling
/// a creature’s power and toughness gives it +X/+Y, where X is its power and Y is its toughness.
///
/// # See also
///
/// 613.4c Layer 7c: Effects and counters that modify power and/or toughness (but don’t set power
/// and/or toughness to a specific number or value) are applied.
///
/// # Notes
///
/// Only the power sentence of 701.10b has card syntax today. The toughness and both-characteristic
/// sentences quoted above are not implemented. 701.10c needs no special handling: the modifier
/// added is the creature’s current power, so a negative power yields the -X/-0 modifier it
/// describes.
pub fn r701_10a_r701_10b_double_power(
    mut resolutions: MessageReader<stack::Resolution>,
    mut modifications: MessageWriter<Attempt<events::ModifyPowerToughness>>,
    current: Query<&cards::EffectivePT>,
    lookups: stack::ResolutionLookups<'_, '_>,
    zones: zones::ZoneLookup,
    answers: rules::Rules,
) {
    for resolution in resolutions.read() {
        let Some(doubled) = doubled_creature(&lookups, &zones, &answers, **resolution) else {
            continue;
        };
        let Ok(pt) = current.get(doubled) else {
            continue;
        };
        let doubled_power = Attempt(events::ModifyPowerToughness {
            target: doubled,
            power: pt.power,
            toughness: 0,
            duration: terms::Duration::UntilEndOfTurn,
            cause: RESOLUTION_CAUSE,
        });
        modifications.write(doubled_power);
    }
}

fn doubled_creature(
    lookups: &stack::ResolutionLookups<'_, '_>,
    zones: &zones::ZoneLookup,
    answers: &rules::Rules,
    spell: Entity,
) -> Option<Entity> {
    let effect = effect_of(lookups, answers, spell)?;
    if effect.kind != effects::EffectKind::DoublePower {
        return None;
    }
    let target = **lookups.chosen_targets.get(spell).ok()?;
    let in_zone = *lookups.in_zone.get(target).ok()?;
    zones.contains(BATTLEFIELD, *in_zone).then_some(target)
}

fn effect_of(
    lookups: &stack::ResolutionLookups<'_, '_>,
    answers: &rules::Rules,
    spell: Entity,
) -> Option<effects::Effect> {
    answers
        .characteristics(spell, false)
        .spell_ability
        .or_else(|| lookups.abilities.get(spell).ok().map(|ability| ability.effect.clone()))
}

#[cfg(test)]
mod tests {
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, HAND};

    #[test]
    fn unleash_fury_doubles_power_once_at_resolution() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([UNLEASH_FURY, GIANT_GROWTH])
                .battlefield([GRIZZLY_BEARS])
                .mana_pool(mana![1, R, G]),
            P2,
        ]);
        let [unleash_fury] = game.player(p1).cards_in(HAND).exactly::<1>(UNLEASH_FURY)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(unleash_fury).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.pt(bears), Some(crate::pt!(4, 2)));

        game.play([
            p1.cast(growth).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.pt(bears), Some(crate::pt!(7, 5)));
        Ok(())
    }
}
