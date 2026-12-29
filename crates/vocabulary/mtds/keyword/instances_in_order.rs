use crate::logic;
use crate::terms;

pub fn instances_in_order(keywords: Vec<logic::Keyword>) -> Vec<(logic::Keyword, u32)> {
    let mut instances: std::collections::HashMap<terms::KeywordId, u32> =
        std::collections::HashMap::new();
    let mut numbered: Vec<(logic::Keyword, u32)> = Vec::new();
    for keyword in keywords {
        let instance = instances.entry(keyword.id).or_insert(0);
        let current = *instance;
        *instance = current.saturating_add(1);
        numbered.push((keyword, current));
    }
    numbered
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::instances_in_order;

    #[test]
    fn test_usage() {
        let squad = logic::Keyword::from_plain(terms::KeywordId("test/squad"), Vec::new);
        let flying = logic::Keyword::from_plain(terms::KeywordId("test/flying"), Vec::new);
        assert_eq!(
            instances_in_order(vec![squad.clone(), flying.clone(), squad.clone()]),
            vec![(squad.clone(), 0), (flying, 0), (squad, 1)],
            "702.157b: instances are numbered per keyword id, in list order"
        );
        assert_eq!(
            instances_in_order(Vec::new()),
            Vec::<(logic::Keyword, u32)>::new()
        );
    }
}
