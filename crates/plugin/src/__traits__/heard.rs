use magic_vocabulary::events::{DealDamage, GainLife, LoseGame, LoseLife, Mill, Tap, Untap};
use magic_vocabulary::logic::ArgValue;
use magic_vocabulary::logic::EventById;
use magic_vocabulary::logic::event::Event as _;

pub trait Heard: Sized {
    fn heard(event: &EventById) -> Option<Self>;
}

impl Heard for Mill {
    fn heard(event: &EventById) -> Option<Self> {
        if event.id != Self::ID {
            return None;
        }
        Some(Self {
            player: event.player()?,
            amount: event.amount()?,
            cause: Self::ID,
        })
    }
}

impl Heard for LoseLife {
    fn heard(event: &EventById) -> Option<Self> {
        if event.id != Self::ID {
            return None;
        }
        Some(Self::by(event.player()?, event.amount()?))
    }
}

impl Heard for GainLife {
    fn heard(event: &EventById) -> Option<Self> {
        if event.id != Self::ID {
            return None;
        }
        Some(Self {
            player: event.player()?,
            amount: event.amount()?,
        })
    }
}

impl Heard for Untap {
    fn heard(event: &EventById) -> Option<Self> {
        if event.id != Self::ID {
            return None;
        }
        let permanent = event.arg(Self::PERMANENT).and_then(ArgValue::entity)?;
        let cause = match event.arg(Self::CAUSE) {
            Some(ArgValue::Event(cause)) => *cause,
            _ => Self::ID,
        };
        Some(Self { permanent, cause })
    }
}

impl Heard for Tap {
    fn heard(event: &EventById) -> Option<Self> {
        if event.id != Self::ID {
            return None;
        }
        let permanent = event.arg(Self::PERMANENT).and_then(ArgValue::entity)?;
        let cause = match event.arg(Self::CAUSE) {
            Some(ArgValue::Event(cause)) => *cause,
            _ => Self::ID,
        };
        Some(Self { permanent, cause })
    }
}

impl Heard for DealDamage {
    fn heard(event: &EventById) -> Option<Self> {
        if event.id != Self::ID {
            return None;
        }
        let source = event.arg(Self::SOURCE).and_then(ArgValue::entity)?;
        let recipient = event.arg(Self::RECIPIENT).and_then(ArgValue::entity)?;
        let cause = match event.arg(Self::CAUSE) {
            Some(ArgValue::Event(cause)) => *cause,
            _ => Self::ID,
        };
        Some(Self {
            source,
            recipient,
            amount: event.amount()?,
            cause,
        })
    }
}

impl Heard for LoseGame {
    fn heard(event: &EventById) -> Option<Self> {
        if event.id != Self::ID {
            return None;
        }
        Some(Self {
            player: event.player()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use magic_vocabulary::events::{LoseLife, Mill};
    use magic_vocabulary::logic::EventById;
    use magic_vocabulary::terms;

    use super::Heard;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::from_bits(1));
        let loss = EventById::lose_life(player, 3);
        assert_eq!(LoseLife::heard(&loss), Some(LoseLife::by(player, 3)));
        assert_eq!(Mill::heard(&loss), None);
        let mill = EventById {
            id: <Mill as magic_vocabulary::logic::event::Event>::ID,
            args: vec![
                (
                    Mill::PLAYER,
                    magic_vocabulary::logic::ArgValue::Player(player),
                ),
                (Mill::AMOUNT, magic_vocabulary::logic::ArgValue::Amount(5)),
            ],
        };
        assert_eq!(Mill::heard(&mill).map(|heard| heard.amount), Some(5));
    }
}
