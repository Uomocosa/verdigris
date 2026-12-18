use frogmyr::Atom;
use frogmyr::Rule;

use crate::rules;

pub type CompiledRestrictions = Vec<(rules::Restriction, Vec<Rule>, Atom)>;
