use std::collections::HashMap;
use std::sync::Arc;

use frogmyr::Rule;

use crate::legality;

pub type TriggerRulesMap = HashMap<legality::TriggerRulesKey, Arc<Option<Vec<Rule>>>>;
