//! One ordered disk writer for all progress files. Pending snapshots for the
//! same path are replaced together, including their completion notifications.
use serde::Serialize;
use std::{
    collections::BTreeMap,
    io,
    path::PathBuf,
    sync::{mpsc, LazyLock},
};

pub(crate) type Completion = Box<dyn FnOnce(Result<(), String>) + Send>;
type WriteSnapshot = Box<dyn FnOnce(&std::path::Path) -> io::Result<()> + Send>;
struct Save {
    path: PathBuf,
    write: WriteSnapshot,
    completions: Vec<Completion>,
}
enum Command {
    Save(Save),
    Flush(mpsc::Sender<()>),
}

fn write_pending(pending: &mut BTreeMap<PathBuf, Save>) {
    for (_, save) in std::mem::take(pending) {
        let result = (save.write)(&save.path).map_err(|error| error.to_string());
        if let Err(error) = &result {
            eprintln!("Could not save {}: {error}", save.path.display());
        }
        for completion in save.completions {
            completion(result.clone());
        }
    }
}

static WRITER: LazyLock<mpsc::Sender<Command>> = LazyLock::new(|| {
    let (send, receive) = mpsc::channel::<Command>();
    std::thread::Builder::new()
        .name("learner-storage".into())
        .spawn(move || {
            while let Ok(first) = receive.recv() {
                let mut pending = BTreeMap::new();
                // Bound each batch so continuous input cannot starve disk writes.
                for command in std::iter::once(first).chain(receive.try_iter().take(63)) {
                    match command {
                        Command::Save(next) => {
                            if let Some(mut previous) = pending.insert(next.path.clone(), next) {
                                pending
                                    .get_mut(&previous.path)
                                    .unwrap()
                                    .completions
                                    .append(&mut previous.completions);
                            }
                        }
                        Command::Flush(done) => {
                            write_pending(&mut pending);
                            let _ = done.send(());
                        }
                    }
                }
                write_pending(&mut pending);
            }
        })
        .expect("start learner storage worker");
    send
});

pub(crate) fn enqueue<T: Serialize + Send + 'static>(
    path: PathBuf,
    value: T,
    completion: Completion,
) {
    let save = Save {
        path,
        write: Box::new(move |path| crate::infrastructure::storage::write_local(path, &value)),
        completions: vec![completion],
    };
    if let Err(mpsc::SendError(Command::Save(save))) = WRITER.send(Command::Save(save)) {
        for completion in save.completions {
            completion(Err("Storage worker stopped".into()));
        }
    }
}

pub fn flush() -> io::Result<()> {
    let (send, receive) = mpsc::channel();
    WRITER
        .send(Command::Flush(send))
        .map_err(|error| io::Error::other(error.to_string()))?;
    receive.recv().map_err(io::Error::other)
}

pub fn save<T: Serialize + Send + 'static>(path: PathBuf, value: T) -> io::Result<()> {
    let (send, receive) = mpsc::channel();
    enqueue(
        path,
        value,
        Box::new(move |result| {
            let _ = send.send(result);
        }),
    );
    receive
        .recv()
        .map_err(io::Error::other)?
        .map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synchronous_save_waits_for_pending_snapshots() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("progress.json");
        for value in 0..100 {
            enqueue(
                path.clone(),
                vec![value],
                Box::new(|result| assert!(result.is_ok())),
            );
        }
        save(path.clone(), vec![100]).unwrap();
        assert_eq!(
            crate::infrastructure::storage::load_local::<Vec<i32>>(&path).unwrap(),
            vec![100]
        );
    }

    #[test]
    fn reopening_waits_for_queued_progress() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("new-progress.json");
        enqueue(
            path.clone(),
            vec![17],
            Box::new(|result| assert!(result.is_ok())),
        );
        assert_eq!(
            crate::infrastructure::storage::load_local::<Vec<i32>>(&path).unwrap(),
            vec![17]
        );
    }

    #[test]
    fn failed_save_reports_error_and_preserves_previous_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("progress.json");
        save(path.clone(), vec![42]).unwrap();
        assert!(save(path.join("child.json"), vec![7]).is_err());
        assert_eq!(
            crate::infrastructure::storage::load_local::<Vec<i32>>(&path).unwrap(),
            vec![42]
        );
    }
}
