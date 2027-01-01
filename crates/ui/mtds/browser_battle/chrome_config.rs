#[cfg(test)]
use chromiumoxide::BrowserConfig;
#[cfg(test)]
use chromiumoxide::handler::viewport::Viewport;

#[cfg(test)]
pub fn chrome_config(seat: usize, boot_number: u64) -> BrowserConfig {
    BrowserConfig::builder()
        .new_headless_mode()
        .launch_timeout(std::time::Duration::from_secs(60))
        .user_data_dir(std::env::temp_dir().join(format!(
            "verdigris-bb-chrome-{}-{boot_number}-{seat}",
            std::process::id()
        )))
        .window_size(1280, 800)
        .viewport(Viewport {
            width: 1280,
            height: 800,
            ..Viewport::default()
        })
        .args([
            "use-angle=swiftshader",
            "enable-unsafe-swiftshader",
            "ignore-gpu-blocklist",
        ])
        .build()
        .expect("a browser config")
}

// no test_usage necessary
