use std::path::PathBuf;

use lele_preview_core::preview::Config;

#[must_use]
pub fn preview_config(width: u32, height: u32) -> Config {
    Config {
        out_dir: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui_preview"),
        width,
        height,
        warmup_frames: 8,
        lead_in_frames: 4,
        ..Config::default()
    }
}

#[cfg(test)]
mod tests {
    use super::preview_config;

    #[test]
    fn test_usage() {
        let config = preview_config(320, 200);
        assert_eq!(config.width, 320);
        assert_eq!(config.height, 200);
        assert!(config.out_dir.ends_with("ui_preview"));
    }
}
