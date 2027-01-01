use atomic_delegate_macros::atomic_delegates;

#[derive(Clone, Debug, Default)]
pub struct ElementQuery {
    pub(crate) seat: usize,
    pub(crate) place: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) is_untapped: Option<bool>,
    pub(crate) is_attacking: Option<bool>,
    pub(crate) owner: Option<String>,
    pub(crate) card: Option<u64>,
    pub(crate) occurrence: usize,
}

impl ElementQuery {
    #[must_use]
    pub fn new(seat: usize) -> Self {
        Self {
            seat,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn place(mut self, place: &str) -> Self {
        self.place = Some(place.to_owned());
        self
    }

    #[must_use]
    pub fn named(mut self, name: &str) -> Self {
        self.name = Some(name.to_owned());
        self
    }

    #[must_use]
    pub fn untapped(mut self) -> Self {
        self.is_untapped = Some(false);
        self
    }

    #[must_use]
    pub fn tapped(mut self) -> Self {
        self.is_untapped = Some(true);
        self
    }

    #[must_use]
    pub fn attacking(mut self) -> Self {
        self.is_attacking = Some(true);
        self
    }

    #[must_use]
    pub fn owned_by(mut self, owner: &str) -> Self {
        self.owner = Some(owner.to_owned());
        self
    }

    #[must_use]
    pub fn card_id(mut self, card: u64) -> Self {
        self.card = Some(card);
        self
    }

    #[must_use]
    pub fn occurrence(mut self, occurrence: usize) -> Self {
        self.occurrence = occurrence;
        self
    }
}
#[atomic_delegates]
impl ElementQuery {
    #[must_use]
    pub fn description(&self) -> String {}
    #[must_use]
    pub fn finder_script(&self) -> String {}
}

#[rustfmt::skip]
impl ElementQuery {
    pub(crate) fn escape_js(value: &str) -> String {
        serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::ElementQuery;

    #[test]
    fn test_usage() {
        let query =
            ElementQuery::new(1).place("battlefield").named("Forest").untapped().owned_by("you");
        let script = query.finder_script();
        assert!(script.contains("Forest"));
        assert!(script.contains("battlefield"));
        assert!(script.contains("false"));
        assert!(query.description().contains("untapped"));
        assert!(ElementQuery::new(0).tapped().description().contains("tapped"));
        assert!(ElementQuery::new(0).attacking().description().contains("attacking"));
    }
}
