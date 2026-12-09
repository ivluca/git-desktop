use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::{
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};
use tokio::sync::mpsc;

/// Watches a repository directory and sends coalesced notifications when
/// non-object files change.
pub struct RepoWatcher {
    _watcher: RecommendedWatcher,
    _stop: Arc<AtomicBool>,
}

impl RepoWatcher {
    pub fn start(repo: &Path, on_change: impl Fn() + Send + 'static) -> Option<Self> {
        let (tx, mut rx) = mpsc::unbounded_channel::<()>();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = stop.clone();

        let mut watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
            if let Ok(ev) = res {
                let ignore = ev.paths.iter().all(|p| {
                    let s = p.to_string_lossy();
                    s.contains("/.git/objects") || s.contains("/.git/logs") || s.ends_with(".lock")
                });
                if !ignore {
                    let _ = tx.send(());
                }
            }
        })
        .ok()?;

        watcher.watch(repo, RecursiveMode::Recursive).ok()?;

        tokio::spawn(async move {
            while rx.recv().await.is_some() {
                // Debounce burst of filesystem events (400ms).
                tokio::time::sleep(Duration::from_millis(400)).await;
                while rx.try_recv().is_ok() {}
                if stop_bg.load(Ordering::Relaxed) {
                    break;
                }
                on_change();
            }
        });

        Some(Self { _watcher: watcher, _stop: stop })
    }
}
