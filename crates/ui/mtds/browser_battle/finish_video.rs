#[cfg(test)]
use crate::testing;
#[cfg(test)]
use std::time::Duration;

#[cfg(test)]
pub fn finish_video(browser_battle: &mut testing::browser_battle::BrowserBattle) {
    if let Some(video) = browser_battle.video.take() {
        std::thread::sleep(Duration::from_secs(3));
        match video.save() {
            Ok(path) => eprintln!("browser-battle video: {}", path.display()),
            Err(error) if std::thread::panicking() => {
                eprintln!("browser-battle video failed: {error}");
            }
            Err(error) => panic!("browser-battle video failed: {error}"),
        }
    }
}

// no test_usage necessary
