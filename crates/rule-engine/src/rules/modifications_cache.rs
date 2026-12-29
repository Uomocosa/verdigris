use std::cell::OnceCell;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;

use crate::effects;
use crate::rules;

pub struct ModificationsCache<'a, 'w, 's> {
    pub(crate) rules: &'a rules::Rules<'w, 's>,
    pub(crate) functioning: OnceCell<Vec<rules::FunctioningStaticChange>>,
    pub(crate) lists: RefCell<HashMap<Entity, Rc<[effects::Modification]>>>,
}

impl<'a, 'w, 's> ModificationsCache<'a, 'w, 's> {
    #[must_use]
    pub fn new(rules: &'a rules::Rules<'w, 's>) -> Self {
        Self {
            rules,
            functioning: OnceCell::new(),
            lists: RefCell::new(HashMap::new()),
        }
    }
}

#[atomic_delegates]
impl ModificationsCache<'_, '_, '_> {
    #[must_use]
    pub fn of(&self, entity: Entity) -> Rc<[effects::Modification]> {}
}

// no test_usage necessary
