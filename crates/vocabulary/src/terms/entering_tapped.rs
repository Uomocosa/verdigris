use bevy::prelude::Component;

/// 614.1d: “Continuous effects that read ‘[This permanent] enters . . .’ or ‘[Objects] enter [the
/// battlefield] . . .’ are replacement effects.”
///
/// Marks a token that a creating effect puts onto the battlefield tapped. The mark is set when the
/// token is created and removed when its move onto the battlefield is attempted, so the entering
/// move carries the tapped state. The token's own definition never says it enters tapped.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnteringTapped;
