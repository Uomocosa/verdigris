#[cfg(test)]
use std::path::Path;

#[cfg(test)]
const FRAME_RATE: u32 = 25;

#[cfg(test)]
pub fn encode(dir: &Path, script: &str, target: &Path) -> Result<(), String> {
    let mut crf: u32 = 23;
    loop {
        let mut command = std::process::Command::new("ffmpeg");
        command
            .args(["-y", "-f", "concat", "-i"])
            .arg(dir.join("seat0/frames.txt"))
            .args(["-f", "concat", "-i"])
            .arg(dir.join("seat1/frames.txt"))
            .args(["-filter_complex"])
            .arg(script)
            .args([
                "-map",
                "[v]",
                "-r",
                &FRAME_RATE.to_string(),
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-crf",
            ])
            .arg(crf.to_string())
            .arg(target);
        let output = command.output().map_err(|error| error.to_string())?;
        if !output.status.success() {
            return Err(format!(
                "ffmpeg failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        let size = std::fs::metadata(target).map_or(0, |meta| meta.len());
        if size <= 45_000_000 || crf >= 34 {
            break;
        }
        crf = crf.saturating_add(5);
    }
    Ok(())
}

// no test_usage necessary
