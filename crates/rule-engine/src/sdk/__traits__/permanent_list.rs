use crate::sdk;

pub trait PermanentList {
    #[must_use]
    fn legendary(self) -> Self;

    #[must_use]
    fn same_name(self) -> Vec<Vec<sdk::CardId>>;
}

impl PermanentList for Vec<sdk::PermanentInfo> {
    fn legendary(self) -> Self {
        self.into_iter().filter(|permanent| permanent.legendary).collect()
    }

    fn same_name(self) -> Vec<Vec<sdk::CardId>> {
        let mut by_name: std::collections::BTreeMap<String, Vec<sdk::CardId>> =
            std::collections::BTreeMap::new();
        let mut order: Vec<String> = Vec::new();
        for permanent in &self {
            if !by_name.contains_key(&permanent.name) {
                order.push(permanent.name.clone());
            }
            by_name.entry(permanent.name.clone()).or_default().push(permanent.card);
        }
        order
            .into_iter()
            .filter_map(|name| by_name.remove(&name))
            .filter(|group| group.len() >= 2)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::sdk::traits::permanent_list::PermanentList;
    use crate::sdk::{CardId, PermanentInfo, PlayerId};

    #[test]
    fn test_usage() {
        let one = PermanentInfo {
            card: CardId(1),
            controller: PlayerId(1),
            name: String::from("Isamaru, Hound of Konda"),
            legendary: true,
        };
        let mut two = one.clone();
        two.card = CardId(2);
        let mut plain = one.clone();
        plain.card = CardId(3);
        plain.legendary = false;
        let groups = vec![one, two, plain].legendary().same_name();
        assert_eq!(groups, vec![vec![CardId(1), CardId(2)]]);
    }
}
