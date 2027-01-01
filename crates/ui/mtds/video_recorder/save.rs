#[cfg(test)]
use std::fmt::Write as _;
#[cfg(test)]
use std::path::PathBuf;
#[cfg(test)]
use std::time::Duration;
#[cfg(test)]
use std::time::Instant;

#[cfg(test)]
use crate::testing;

#[cfg(test)]
const SHOWN_AFTER_LAST_ACTION: Duration = Duration::from_secs(10);

#[cfg(test)]
pub fn save(video_recorder: &testing::browser_battle::VideoRecorder) -> Result<PathBuf, String> {
    video_recorder.finish();
    {
        let deadline =
            Instant::now().checked_add(Duration::from_secs(5)).unwrap_or_else(Instant::now);
        let (mut last_counts, mut stable) = ([usize::MAX, usize::MAX], 0_u32);
        while stable < 2 && Instant::now() < deadline {
            let counts =
                [0, 1].map(|seat| video_recorder.frames[seat].lock().map_or(0, |held| held.len()));
            stable = if counts == last_counts {
                stable.saturating_add(1)
            } else {
                0
            };
            last_counts = counts;
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    let mut snapshots: [Vec<(Instant, Vec<u8>)>; 2] = [Vec::new(), Vec::new()];
    let last_action = video_recorder
        .actions
        .lock()
        .ok()
        .and_then(|held| held.last().map(|(seconds, _)| Duration::from_secs_f64(*seconds)));
    let cutoff = last_action.and_then(|seconds| {
        video_recorder.started.checked_add(seconds)?.checked_add(SHOWN_AFTER_LAST_ACTION)
    });
    for seat in 0..2 {
        if let Ok(held) = video_recorder.frames[seat].lock() {
            snapshots[seat].clone_from(&held);
        }
        snapshots[seat].retain(|(at, _)| cutoff.is_none_or(|cutoff| *at <= cutoff));
    }
    if snapshots.iter().any(Vec::is_empty) {
        return Err("screencast produced no frames for a page".to_owned());
    }
    let first =
        snapshots.iter().flatten().map(|(at, _)| *at).min().unwrap_or(video_recorder.started);
    let last = snapshots.iter().flatten().map(|(at, _)| *at).max().unwrap_or(first);
    let end = last.checked_add(Duration::from_secs(3)).unwrap_or(last);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let dir =
        std::env::temp_dir().join(format!("verdigris-bb-video-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    for (seat, seat_frames) in snapshots.iter().enumerate() {
        let seat_dir = dir.join(format!("seat{seat}"));
        std::fs::create_dir_all(&seat_dir).map_err(|error| error.to_string())?;
        let mut frames = String::new();
        for (index, (at, bytes)) in seat_frames.iter().enumerate() {
            let shown_from = if index == 0 { first } else { *at };
            let shown_until =
                seat_frames.get(index.saturating_add(1)).map_or(end, |(next_at, _)| *next_at);
            let seconds = shown_until.saturating_duration_since(shown_from).as_secs_f64();
            std::fs::write(seat_dir.join(format!("f{index:05}.jpg")), bytes)
                .map_err(|error| error.to_string())?;
            let _ = write!(frames, "file 'f{index:05}.jpg'\nduration {seconds:.3}\n");
        }
        std::fs::write(seat_dir.join("frames.txt"), frames).map_err(|error| error.to_string())?;
    }
    let actions: Vec<(f64, String)> =
        video_recorder.actions.lock().map_or_else(|_| Vec::new(), |held| held.clone());
    let script =
        testing::browser_battle::VideoRecorder::filter_script(&video_recorder.name, &actions);
    let out_dir = dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("verdigris/browser-battle-videos");
    std::fs::create_dir_all(&out_dir).map_err(|error| error.to_string())?;
    let target = out_dir.join(format!("{}.mp4", video_recorder.name.replace(' ', "-")));
    testing::browser_battle::VideoRecorder::encode(&dir, &script, &target)?;
    let _ = std::fs::remove_dir_all(&dir);
    Ok(target)
}

// no test_usage necessary
