//! Dioxus loading/saving hooks around the ordered storage adapter.
use crate::infrastructure::writer::enqueue;
pub use crate::infrastructure::writer::flush;
use dioxus::prelude::*;
use serde::Serialize;
use std::path::PathBuf;
/// Move loaded data into its signal once. Keeping a cloned load result in a
/// hook would retain a second complete copy of all saved handwriting.
pub fn use_loaded<T: Default + 'static>(
    load: impl FnOnce() -> Result<T, String>,
) -> (Signal<T>, Result<(), String>) {
    let mut initial = None;
    let status = use_hook(|| {
        load().map(|value| {
            initial = Some(value);
        })
    });
    let value = use_signal(|| initial.take().unwrap_or_default());
    (value, status)
}

/// Enqueue before spawning: navigation may cancel the UI future, but never the
/// save itself. Ignore acknowledgements for superseded edits or disposed scopes.
pub fn use_saver<T: Serialize + Send + 'static>(
    path: PathBuf,
    mut failed: Signal<bool>,
) -> Callback<T> {
    let mut revision = use_signal(|| 0u64);
    use_callback(move |value: T| {
        let current = *revision.peek() + 1;
        revision.set(current);
        let (send, receive) = tokio::sync::oneshot::channel();
        enqueue(
            path.clone(),
            value,
            Box::new(move |result| {
                let _ = send.send(result);
            }),
        );
        spawn(async move {
            let result = receive.await;
            if revision.try_read().is_ok_and(|latest| *latest == current) {
                if let Ok(mut flag) = failed.try_write() {
                    *flag = !matches!(result, Ok(Ok(())));
                }
            }
        });
    })
}
