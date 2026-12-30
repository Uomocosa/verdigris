use crate::sdk;

pub const fn choose(count: u32) -> sdk::Question {
    sdk::Question {
        count,
        among: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::choose;

    #[test]
    fn test_usage() {
        assert_eq!(choose(1).count, 1);
        assert_eq!(choose(1).among, Vec::new());
    }
}
