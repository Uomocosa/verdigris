#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shape {
    Battlefield,
    Full,
}

impl Shape {
    #[must_use]
    pub const fn units(&self) -> (f32, f32) {
        match self {
            Self::Battlefield => (140.0, 110.0),
            Self::Full => (744.0, 1040.0),
        }
    }

    #[must_use]
    pub const fn units_px(&self) -> (u32, u32) {
        match self {
            Self::Battlefield => (140, 110),
            Self::Full => (744, 1040),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Shape;

    #[test]
    fn test_usage() {
        assert_eq!(Shape::Battlefield.units(), (140.0, 110.0));
        assert_eq!(Shape::Full.units(), (744.0, 1040.0));
        assert_eq!(Shape::Battlefield.units_px(), (140, 110));
        assert_eq!(Shape::Full.units_px(), (744, 1040));
    }
}
