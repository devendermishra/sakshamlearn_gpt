use crate::content::CustomCatalog;
// Ordered filesystem persistence and atomic replacement.
use crate::state::*;
use serde::Serialize;
use std::{
    fs,
    io::{self, Write},
    path::Path,
};
pub fn load(path: &Path) -> io::Result<State> {
    crate::infrastructure::writer::flush()?;
    match fs::read(path) {
        Ok(bytes) => {
            let state: State = serde_json::from_slice(&bytes)?;
            State::migrate_loaded(state, crate::infrastructure::clock::day())
                .map_err(|message| io::Error::new(io::ErrorKind::InvalidData, message))
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(State {
            history_initialized: true,
            daily_minutes: 15,
            ..State::default()
        }),
        Err(err) => Err(err),
    }
}

pub fn save(path: &Path, state: &State) -> io::Result<()> {
    save_local(path, state)
}

pub fn load_local<T: serde::de::DeserializeOwned + Default>(path: &Path) -> io::Result<T> {
    crate::infrastructure::writer::flush()?;
    match fs::File::open(path) {
        Ok(file) => serde_json::from_reader(io::BufReader::new(file)).map_err(io::Error::other),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(T::default()),
        Err(error) => Err(error),
    }
}

pub fn save_local<T: Serialize + Clone + Send + 'static>(path: &Path, value: &T) -> io::Result<()> {
    crate::infrastructure::writer::save(path.to_owned(), value.clone())
}

pub(crate) fn write_local<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    {
        let mut writer = io::BufWriter::with_capacity(64 * 1024, &mut file);
        serde_json::to_writer(&mut writer, value)?;
        writer.flush()?;
    }
    file.as_file().sync_all()?;
    // Windows readers and antivirus scanners can briefly hold the destination.
    // Retry only replacement contention; malformed paths and other errors stay visible.
    for attempt in 0..5 {
        match file.persist(path) {
            Ok(_) => return Ok(()),
            Err(error)
                if cfg!(windows)
                    && attempt < 4
                    && matches!(
                        error.error.kind(),
                        io::ErrorKind::PermissionDenied | io::ErrorKind::WouldBlock
                    ) =>
            {
                file = error.file;
                std::thread::sleep(std::time::Duration::from_millis(20 << attempt));
            }
            Err(error) => return Err(error.error),
        }
    }
    unreachable!("persist returns on the last attempt")
}

pub fn save_catalog(path: &Path, current: &State, catalog: CustomCatalog) -> io::Result<State> {
    saksham_core::application::state::publish_catalog(current, catalog, &mut LocalStateStore(path))
        .map_err(io::Error::other)
}

pub struct LocalStateStore<'a>(pub &'a Path);
impl saksham_core::application::ports::StateStore for LocalStateStore<'_> {
    fn save(&mut self, value: &State) -> Result<(), String> {
        save(self.0, value).map_err(|e| e.to_string())
    }
}
