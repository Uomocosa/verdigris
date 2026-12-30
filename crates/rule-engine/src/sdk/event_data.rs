use crate::sdk;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventData {
    pub id: String,
    pub args: Vec<sdk::NamedArg>,
}

#[rustfmt::skip]
impl EventData {
    #[must_use]
    pub fn arg(&self, name: &str) -> Option<&sdk::ArgValue> { self.args.iter().find(|named| named.name == name).map(|named| &named.value) }
}

#[cfg(test)]
mod tests {
    use crate::sdk::{ArgValue, EventData, NamedArg, PlayerId};

    #[test]
    fn test_usage() {
        let data = EventData {
            id: String::from("999.1/some-event"),
            args: vec![
                NamedArg {
                    name: String::from("who"),
                    value: ArgValue::Player(PlayerId(4)),
                },
                NamedArg {
                    name: String::from("how_many"),
                    value: ArgValue::Amount(2),
                },
            ],
        };
        assert_eq!(data.arg("who"), Some(&ArgValue::Player(PlayerId(4))));
        assert_eq!(data.arg("how_many"), Some(&ArgValue::Amount(2)));
        assert_eq!(data.arg("missing"), None);
    }
}
