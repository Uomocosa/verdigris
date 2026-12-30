use crate::logic;
use crate::terms;

pub fn exile_materials(cost: &logic::Cost) -> Option<terms::ExileMaterials> {
    cost.parts.iter().find_map(|part| match part {
        terms::CostPart::ExileMaterials(materials) => Some(materials.clone()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::logic;

    use super::exile_materials;

    #[test]
    fn test_usage() {
        assert_eq!(exile_materials(&logic::Cost::from(crate::cost![1])), None);
    }
}
