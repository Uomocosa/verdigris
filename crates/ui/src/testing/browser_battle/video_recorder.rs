use atomic_delegate_macros::atomic_delegates;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;
use std::time::Instant;

use chromiumoxide::page::Page;

type FrameSink = Arc<Mutex<Vec<(Instant, Vec<u8>)>>>;
use futures::StreamExt;

#[derive(Clone, Debug)]
pub struct VideoRecorder {
    pub(crate) frames: [FrameSink; 2],
    pub(crate) actions: Arc<Mutex<Vec<(f64, String)>>>,
    pub(crate) started: Instant,
    pub(crate) name: String,
    pub(crate) task_handles: Arc<Mutex<Vec<tokio::task::JoinHandle<()>>>>,
    pub(crate) is_finished: Arc<std::sync::atomic::AtomicBool>,
}

impl VideoRecorder {
    pub(crate) fn from_two_pages(
        runtime: &tokio::runtime::Runtime,
        pages: &[Page],
        name: String,
    ) -> Self {
        let frames: [FrameSink; 2] = [
            Arc::new(Mutex::new(Vec::new())),
            Arc::new(Mutex::new(Vec::new())),
        ];
        let actions = Arc::new(Mutex::new(Vec::new()));
        let handles = Arc::new(Mutex::new(Vec::new()));
        let finished = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let recorder = Self {
            frames: frames.clone(),
            actions,
            started: Instant::now(),
            name,
            task_handles: handles.clone(),
            is_finished: finished.clone(),
        };
        for (seat, page) in pages.iter().enumerate() {
            let sink = frames[seat].clone();
            let page_clone = page.clone();
            let is_finished = finished.clone();
            let handle = runtime.spawn(async move {
                let Ok(mut events) = page_clone
                    .event_listener::<chromiumoxide::cdp::browser_protocol::page::EventScreencastFrame>()
                    .await
                else {
                    return;
                };
                let start = chromiumoxide::cdp::browser_protocol::page::StartScreencastParams::builder()
                    .format(chromiumoxide::cdp::browser_protocol::page::StartScreencastFormat::Jpeg)
                    .quality(72_i64)
                    .max_width(1280_i64)
                    .max_height(800_i64)
                    .every_nth_frame(1_i64)
                    .build();
                if page_clone.execute(start).await.is_err() {
                    return;
                }
                loop {
                    if is_finished.load(std::sync::atomic::Ordering::SeqCst) {
                        break;
                    }
                    let next = futures::FutureExt::fuse(events.next());
                    tokio::pin!(next);
                    let received = tokio::select! {
                        event = &mut next => event,
                        () = tokio::time::sleep(Duration::from_millis(200)) => None,
                    };
                    let Some(event) = received else {
                        continue;
                    };
                    let session_id = event.session_id;
                    if let Ok(mut held) = sink.lock() {
                        held.push((Instant::now(), Self::decode_base64(event.data.as_ref())));
                    }
                    let ack = chromiumoxide::cdp::browser_protocol::page::ScreencastFrameAckParams::builder()
                        .session_id(session_id)
                        .build();
                    if let Ok(ack) = ack
                        && page_clone.execute(ack).await.is_err()
                    {
                        break;
                    }
                }
            });
            if let Ok(mut held) = handles.lock() {
                held.push(handle);
            }
        }
        recorder
    }

    pub(crate) fn note(&self, text: String) {
        let elapsed = self.started.elapsed().as_secs_f64();
        if let Ok(mut held) = self.actions.lock() {
            held.push((elapsed, text));
        }
    }

    pub(crate) fn finish(&self) {
        self.is_finished.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut held) = self.task_handles.lock() {
            for handle in held.drain(..) {
                handle.abort();
            }
        }
    }

    pub(crate) fn escape_filter_text(text: &str) -> String {
        let mut out = String::new();
        for ch in text.replace('\'', "\u{2019}").chars() {
            if matches!(ch, '\'' | ':' | ',' | ';' | '[' | ']' | '\\' | '%') {
                out.push('\\');
            }
            out.push(ch);
        }
        out
    }
}
#[atomic_delegates]
impl VideoRecorder {
    pub(crate) fn save(&self) -> Result<PathBuf, String> {}
    pub(crate) fn decode_base64(text: &str) -> Vec<u8> {}
    pub(crate) fn encode(dir: &Path, script: &str, target: &Path) -> Result<(), String> {}
    pub(crate) fn filter_script(name: &str, actions: &[(f64, String)]) -> String {}
}

#[cfg(test)]
mod tests {
    use super::VideoRecorder;

    #[test]
    fn test_usage() {
        assert_eq!(VideoRecorder::decode_base64("aGVsbG8="), b"hello");
        let script = VideoRecorder::filter_script("duel", &[(1.5, "Alice passes".to_owned())]);
        assert!(script.contains("drawtext"));
        assert!(script.contains("Alice passes"));
        assert!(script.contains("hstack"));
    }
}
