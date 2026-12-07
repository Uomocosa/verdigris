use crate::terms;

pub fn under(name: terms::BattlefieldName, controller: impl Into<terms::ArgRef>) -> terms::Zone {
    terms::Zone::Battlefield {
        name,
        under: controller.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;
    use crate::terms::arg_ref::OWNER;

    use super::under;

    #[test]
    fn test_usage() {
        let battlefield = terms::BattlefieldName::new(terms::ZoneName::Battlefield);
        assert_eq!(
            under(battlefield, OWNER),
            terms::Zone::Battlefield {
                name: battlefield,
                under: OWNER,
            }
        );
    }
}
