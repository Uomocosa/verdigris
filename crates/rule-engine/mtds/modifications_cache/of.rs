use std::rc::Rc;

use bevy::prelude::Entity;

use crate::effects;
use crate::rules;

pub fn of(
    cache: &rules::ModificationsCache<'_, '_, '_>,
    entity: Entity,
) -> Rc<[effects::Modification]> {
    if let Some(found) = cache.lists.borrow().get(&entity) {
        return Rc::clone(found);
    }
    let functioning = cache.functioning.get_or_init(|| cache.rules.functioning_static_changes());
    let list: Rc<[effects::Modification]> =
        cache.rules.mods_with_statics(entity, functioning).into();
    cache.lists.borrow_mut().insert(entity, Rc::clone(&list));
    list
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;

    use super::of;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([TEST_RULE_WAIVER]), P2]);
        let [waiver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_RULE_WAIVER)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let cache = rules::ModificationsCache::new(&answers);
                let listed = of(&cache, *waiver);
                assert_eq!(listed, of(&cache, *waiver));
                assert_eq!(&listed[..], &answers.mods(*waiver)[..]);
            })
            .unwrap();
        Ok(())
    }
}
