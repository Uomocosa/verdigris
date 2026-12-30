use atomic_delegate_macros::atomic_delegates;

use crate::Badge;

pub struct BadgeIcon;

#[atomic_delegates]
impl BadgeIcon {
    pub fn svg(badge: Badge, x: f32, y: f32, size: f32) -> String {}
}

#[cfg(test)]
mod tests {
    use crate::Badge;

    use super::BadgeIcon;

    #[test]
    fn test_usage() {
        let flying = BadgeIcon::svg(Badge::Flying, 4.0, 87.0, 19.0);
        assert!(flying.contains("translate(4 87)"));
        assert!(flying.contains("scale(0.7916667)"));
        let other = BadgeIcon::svg(Badge::Trample, 25.0, 87.0, 19.0);
        assert_ne!(flying, other);
        for badge in [
            Badge::Flying,
            Badge::FirstStrike,
            Badge::DoubleStrike,
            Badge::Deathtouch,
            Badge::Haste,
            Badge::Hexproof,
            Badge::Indestructible,
            Badge::Lifelink,
            Badge::Menace,
            Badge::Protection,
            Badge::Reach,
            Badge::Trample,
            Badge::Vigilance,
        ] {
            assert!(BadgeIcon::svg(badge, 0.0, 0.0, 19.0).contains("<g"));
        }
    }
}
