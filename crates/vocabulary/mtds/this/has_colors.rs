use crate::terms;

pub fn has_colors(
    _: terms::This,
    colors: impl IntoIterator<Item = terms::Color>,
) -> terms::Modification {
    terms::Modification::Characteristic(terms::Layered::BecomeColor(colors.into_iter().collect()))
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::terms;

    use super::has_colors;

    #[test]
    fn test_usage() {
        assert_eq!(
            has_colors(THIS, []),
            terms::Modification::Characteristic(terms::Layered::BecomeColor(Vec::new()))
        );
    }
}
