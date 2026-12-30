use crate::terms;
use bevy::prelude::Component;
use derive_more::Deref;

/// 702.106a–b
///
/// “Hidden agenda” means “As you put this conspiracy card into the command zone,
/// turn it face down and secretly choose a card name.” To secretly choose a card name, note that
/// name on a piece of paper kept with the face-down conspiracy card. 702.106f: double agenda
/// names two different cards rather than one.
#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct HiddenAgendaNames(pub Vec<terms::CardName>);

// no test_usage necessary
