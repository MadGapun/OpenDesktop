//! Saves the settings beside the interface.
//!
//! A save ends only when Windows has written the data to the disk, and it waits for
//! a program that holds the file. On a busy disk that takes seconds, and until then
//! no window of the program would answer.
use super::*;
use crate::{config::Store, model::Settings};
use std::cell::Cell;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

type Saved = Result<(), String>;
thread_local! {
    /// Changes that are not saved yet. Windows can end the program at once.
    static UNSAVED: RefCell<Option<(Store, Settings)>> = const { RefCell::new(None) };
    static CHANGES: Cell<u64> = const { Cell::new(0) };
    /// The save that is being written and the last change it contains.
    static RUNNING: RefCell<Option<(u64, Receiver<Saved>)>> = const { RefCell::new(None) };
}

pub fn changed(store: &Store, settings: &Settings) {
    CHANGES.set(CHANGES.get() + 1);
    UNSAVED.set(Some((store.clone(), settings.clone())));
}

/// Starts to save. False while an earlier save is still being written: only one runs
/// at a time, so that an older state never replaces a newer one.
pub fn start(main: HWND, store: &Store, settings: &Settings) -> bool {
    if RUNNING.with_borrow(Option::is_some) {
        return false;
    }
    let (sender, receiver) = channel();
    let (target, state) = (store.clone(), settings.clone());
    let main = main as usize;
    let work = move || {
        let _ = sender.send(target.save(&state));
        // The program picks up the result between two messages.
        unsafe { PostMessageW(main as _, crate::worker::WAKE, 0, 0) };
    };
    if let Err(work) = spawn(work) {
        work();
    }
    RUNNING.set(Some((CHANGES.get(), receiver)));
    true
}

/// Without a thread the work is given back.
fn spawn<F: FnOnce() + Send + 'static>(work: F) -> Result<(), F> {
    let shared = Arc::new(std::sync::Mutex::new(Some(work)));
    let taken = shared.clone();
    let started = std::thread::Builder::new()
        .name("save-settings".into())
        .spawn(move || {
            let work = taken.lock().unwrap().take();
            if let Some(work) = work {
                work();
            }
        });
    match started {
        Ok(_) => Ok(()),
        Err(_) => Err(shared.lock().unwrap().take().unwrap()),
    }
}

/// The result of the last save, once.
pub fn finished() -> Option<Saved> {
    let result = RUNNING.with_borrow(|running| match running.as_ref()?.1.try_recv() {
        Ok(result) => Some(result),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => Some(Err("The settings could not be saved.".into())),
    })?;
    finish(&result);
    Some(result)
}

/// Waits for the save that is being written.
pub fn wait() {
    if let Some(result) =
        RUNNING.with_borrow(|running| Some(running.as_ref()?.1.recv().unwrap_or(Ok(()))))
    {
        finish(&result);
    }
}

fn finish(result: &Saved) {
    let saved = RUNNING.take().map(|(change, _)| change);
    if result.is_ok() && saved == Some(CHANGES.get()) {
        UNSAVED.set(None);
    }
}

/// Saves what is not saved yet and returns only when it is done.
pub fn now() {
    wait();
    if let Some((store, settings)) = UNSAVED.take() {
        let _ = store.save(&settings);
    }
}

/// The caller has saved everything itself.
pub fn done() {
    UNSAVED.set(None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;
    use std::time::{Duration, Instant};

    struct Fixture(PathBuf, Store);
    impl Fixture {
        fn new() -> Self {
            let folder = std::env::temp_dir().join(format!("dp-save-{}", crate::model::new_id()));
            std::fs::create_dir(&folder).unwrap();
            let store = Store::new(Some(folder.join("settings.json")));
            Self(folder, store)
        }
        fn settings(language: &str) -> Settings {
            Settings {
                language: language.into(),
                ..Settings::default()
            }
        }
        fn saved(&self) -> String {
            self.1.load(false).unwrap().language
        }
        /// Another program that lets nobody else touch the settings.
        fn lock(&self) -> std::fs::File {
            std::fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(&self.1.path)
                .unwrap()
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            wait();
            done();
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_save_that_has_to_wait_does_not_hold_up_the_program() {
        let fixture = Fixture::new();
        fixture.1.save(&Fixture::settings("en")).unwrap();
        let lock = fixture.lock();
        let settings = Fixture::settings("de");
        changed(&fixture.1, &settings);
        let started = Instant::now();
        assert!(start(null_mut(), &fixture.1, &settings));
        assert!(finished().is_none());
        assert!(started.elapsed() < Duration::from_millis(250));
        drop(lock);
        while finished().is_none() {
            assert!(started.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(fixture.saved(), "de");
        assert!(UNSAVED.with_borrow(Option::is_none));
    }

    #[test]
    fn the_newest_change_is_saved_last() {
        let fixture = Fixture::new();
        fixture.1.save(&Fixture::settings("en")).unwrap();
        let lock = fixture.lock();
        let older = Fixture::settings("de");
        changed(&fixture.1, &older);
        assert!(start(null_mut(), &fixture.1, &older));
        let newer = Fixture::settings("lv");
        changed(&fixture.1, &newer);
        assert!(!start(null_mut(), &fixture.1, &newer), "two saves at once");
        drop(lock);
        // Windows signs the person out.
        now();
        assert_eq!(fixture.saved(), "lv");
        assert!(UNSAVED.with_borrow(Option::is_none));
    }

    #[test]
    fn a_failed_save_is_reported_and_tried_again_at_the_end() {
        let fixture = Fixture::new();
        fixture.1.save(&Fixture::settings("en")).unwrap();
        let lock = fixture.lock();
        let settings = Fixture::settings("de");
        changed(&fixture.1, &settings);
        assert!(start(null_mut(), &fixture.1, &settings));
        let started = Instant::now();
        let result = loop {
            if let Some(result) = finished() {
                break result;
            }
            assert!(started.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(20));
        };
        assert!(result.is_err());
        assert!(finished().is_none(), "the same result twice");
        drop(lock);
        now();
        assert_eq!(fixture.saved(), "de");
    }
}
