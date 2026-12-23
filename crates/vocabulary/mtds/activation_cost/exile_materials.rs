use crate::terms;

pub fn exile_materials(cost: &terms::ActivationCost) -> Option<terms::ExileMaterials> {
    cost.actions.iter().find_map(|action| match action {
        terms::CostAction::ExileMaterials(materials) => Some(materials.clone()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::exile_materials;

    #[test]
    fn test_usage() {
        assert_eq!(
            exile_materials(&terms::ActivationCost::from(crate::cost![1])),
            None
        );
    }
}
