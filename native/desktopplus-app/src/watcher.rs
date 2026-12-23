//! Reports changes in folders. Unlike a general library it also reports when
//! Windows dropped changes, and it lets go of a drive that should be removed.
use crate::{shell, worker::Job};
use std::{
    collections::HashMap,
    ffi::OsString,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::{
        Arc, Mutex, MutexGuard,
        mpsc::{self, Sender},
    },
    thread::JoinHandle,
};
use windows_sys::Win32::{
    Foundation::{
        CloseHandle, ERROR_NOTIFY_ENUM_DIR, GetLastError, HANDLE, INVALID_HANDLE_VALUE,
        WAIT_OBJECT_0,
    },
    Storage::FileSystem::*,
    System::{
        IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED},
        Threading::{CreateEventW, INFINITE, SetEvent, WaitForMultipleObjects},
    },
    UI::WindowsAndMessaging::*,
};

/// Network shares accept no more than 64 KiB.
const BUFFER: usize = 64 * 1024;
const CHANGES: u32 = FILE_NOTIFY_CHANGE_FILE_NAME
    | FILE_NOTIFY_CHANGE_DIR_NAME
    | FILE_NOTIFY_CHANGE_ATTRIBUTES
    | FILE_NOTIFY_CHANGE_SIZE
    | FILE_NOTIFY_CHANGE_LAST_WRITE
    | FILE_NOTIFY_CHANGE_CREATION;

#[derive(Debug, PartialEq)]
pub enum Event {
    /// The value is true if a name was added, removed or changed.
    Changed(Vec<(PathBuf, bool)>),
    /// More changed than Windows could report. The folder has to be read again.
    Lost(PathBuf),
    /// The folder is no longer watched: deleted or disconnected.
    Gone(PathBuf),
    /// Closed because Windows wants to remove the drive. Nothing may touch the
    /// folder for a while, or the drive stays in use.
    Released(PathBuf),
}

struct Handle(HANDLE);
unsafe impl Send for Handle {}
unsafe impl Sync for Handle {}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

struct Watch {
    folder: Arc<Handle>,
    stop: Arc<Handle>,
    notification: usize,
    thread: Option<JoinHandle<()>>,
}
impl Drop for Watch {
    fn drop(&mut self) {
        unsafe {
            SetEvent(self.stop.0);
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
            if self.notification != 0 {
                UnregisterDeviceNotification(self.notification as _);
            }
        }
    }
}

#[derive(Clone)]
pub struct Watcher {
    main: usize,
    jobs: Sender<Job>,
    watches: Arc<Mutex<HashMap<PathBuf, Watch>>>,
}
impl Watcher {
    pub fn new(main: usize, jobs: Sender<Job>) -> Self {
        Self {
            main,
            jobs,
            watches: Arc::default(),
        }
    }
    fn watches(&self) -> MutexGuard<'_, HashMap<PathBuf, Watch>> {
        self.watches
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }
    pub fn watch(&self, folder: &Path) -> Result<(), String> {
        self.unwatch(folder);
        let watch = self.start(folder)?;
        self.watches().insert(folder.to_owned(), watch);
        Ok(())
    }
    pub fn unwatch(&self, folder: &Path) {
        let watch = self.watches().remove(folder);
        drop(watch);
    }
    /// Closes the folder so that Windows can remove its drive. The handle is the
    /// one Windows names in its question before removing the device.
    pub fn release(&self, handle: usize) {
        let folder = self
            .watches()
            .iter()
            .find(|(_, watch)| watch.folder.0 as usize == handle)
            .map(|(folder, _)| folder.clone());
        if let Some(folder) = folder {
            self.unwatch(&folder);
            let _ = self.jobs.send(Job::Fs(Event::Released(folder)));
        }
    }
    fn start(&self, folder: &Path) -> Result<Watch, String> {
        unsafe {
            let handle = CreateFileW(
                shell::wide(folder).as_ptr(),
                FILE_LIST_DIRECTORY,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                null(),
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED,
                null_mut(),
            );
            if handle == INVALID_HANDLE_VALUE {
                return Err(shell::error_text());
            }
            let handle = Arc::new(Handle(handle));
            let stop = CreateEventW(null(), 1, 0, null());
            if stop.is_null() {
                return Err(shell::error_text());
            }
            let stop = Arc::new(Handle(stop));
            let (ready, started) = mpsc::channel();
            let thread = {
                let (folder, handle, stop) = (folder.to_owned(), handle.clone(), stop.clone());
                let jobs = self.jobs.clone();
                std::thread::Builder::new()
                    .name("DesktopPlus watcher".into())
                    .stack_size(256 * 1024)
                    .spawn(move || run(&folder, &handle, &stop, &jobs, &ready))
                    .map_err(|error| error.to_string())?
            };
            let mut watch = Watch {
                folder: handle,
                stop,
                notification: 0,
                thread: Some(thread),
            };
            // Changes count from here on, not from whenever the thread gets its turn.
            started
                .recv()
                .unwrap_or_else(|_| Err("Folder watcher ended.".into()))?;
            if self.main != 0 {
                let filter = DEV_BROADCAST_HANDLE {
                    dbch_size: std::mem::size_of::<DEV_BROADCAST_HANDLE>() as u32,
                    dbch_devicetype: DBT_DEVTYP_HANDLE,
                    dbch_handle: watch.folder.0,
                    ..std::mem::zeroed()
                };
                // Fails for network shares, which cannot be removed like a drive.
                watch.notification = RegisterDeviceNotificationW(
                    self.main as _,
                    (&filter as *const DEV_BROADCAST_HANDLE).cast(),
                    DEVICE_NOTIFY_WINDOW_HANDLE,
                ) as usize;
            }
            Ok(watch)
        }
    }
}

fn run(
    folder: &Path,
    handle: &Handle,
    stop: &Handle,
    jobs: &Sender<Job>,
    ready: &Sender<Result<(), String>>,
) {
    // The records need the alignment of u32.
    let mut buffer = vec![0u32; BUFFER / 4];
    let mut first = true;
    unsafe {
        let signal = CreateEventW(null(), 1, 0, null());
        if signal.is_null() {
            let _ = ready.send(Err(shell::error_text()));
            return;
        }
        let signal = Handle(signal);
        loop {
            let mut overlapped = OVERLAPPED {
                hEvent: signal.0,
                ..std::mem::zeroed()
            };
            let begun = ReadDirectoryChangesW(
                handle.0,
                buffer.as_mut_ptr().cast(),
                BUFFER as u32,
                1,
                CHANGES,
                null_mut(),
                &mut overlapped,
                None,
            ) != 0;
            if first {
                let _ = ready.send(if begun {
                    Ok(())
                } else {
                    Err(shell::error_text())
                });
            }
            if !begun {
                if !first {
                    let _ = jobs.send(Job::Fs(Event::Gone(folder.to_owned())));
                }
                return;
            }
            first = false;
            let events = [stop.0, signal.0];
            let stopped =
                WaitForMultipleObjects(2, events.as_ptr(), 0, INFINITE) != WAIT_OBJECT_0 + 1;
            if stopped {
                CancelIoEx(handle.0, &overlapped);
            }
            // Always wait for the end: Windows writes to the buffer until then.
            let mut length = 0;
            let done = GetOverlappedResult(handle.0, &overlapped, &mut length, 1) != 0;
            let error = GetLastError();
            if stopped {
                return;
            }
            let event = if done && length > 0 {
                Event::Changed(changes(folder, &buffer, length as usize))
            } else if done || error == ERROR_NOTIFY_ENUM_DIR {
                Event::Lost(folder.to_owned())
            } else {
                Event::Gone(folder.to_owned())
            };
            let gone = matches!(event, Event::Gone(_));
            if jobs.send(Job::Fs(event)).is_err() || gone {
                return;
            }
        }
    }
}

/// Reads FILE_NOTIFY_INFORMATION records: offset of the next record, action,
/// length of the name in bytes, name.
fn changes(folder: &Path, buffer: &[u32], length: usize) -> Vec<(PathBuf, bool)> {
    let bytes =
        unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), buffer.len() * 4) };
    let bytes = &bytes[..length.min(bytes.len())];
    let number = |at: usize| {
        bytes
            .get(at..at + 4)
            .map(|value| u32::from_ne_bytes(value.try_into().unwrap()))
    };
    let mut result: Vec<(PathBuf, bool)> = Vec::new();
    let mut at = 0;
    while let (Some(next), Some(action), Some(size)) = (number(at), number(at + 4), number(at + 8))
    {
        let Some(name) = bytes.get(at + 12..at + 12 + size as usize) else {
            break;
        };
        let name: Vec<u16> = name
            .chunks_exact(2)
            .map(|unit| u16::from_ne_bytes([unit[0], unit[1]]))
            .collect();
        // Everything except a write changes a name.
        result.push((
            folder.join(OsString::from_wide(&name)),
            action != FILE_ACTION_MODIFIED,
        ));
        if next == 0 {
            break;
        }
        at += next as usize;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{Duration, Instant},
    };

    fn record(next: u32, action: u32, name: &str) -> Vec<u8> {
        let name: Vec<u8> = name.encode_utf16().flat_map(u16::to_ne_bytes).collect();
        let mut bytes = Vec::new();
        for value in [next, action, name.len() as u32] {
            bytes.extend(value.to_ne_bytes());
        }
        bytes.extend(name);
        bytes.resize(bytes.len().next_multiple_of(4), 0);
        bytes
    }
    #[test]
    fn only_writes_leave_the_names_unchanged() {
        let mut bytes = Vec::new();
        for (action, name) in [
            (FILE_ACTION_ADDED, "neu.txt"),
            (FILE_ACTION_REMOVED, "alt.txt"),
            (FILE_ACTION_MODIFIED, "Büro.txt"),
            (FILE_ACTION_RENAMED_OLD_NAME, "a"),
            (FILE_ACTION_RENAMED_NEW_NAME, "sub\\b 😀"),
        ] {
            let length = record(0, action, name).len() as u32;
            let last = action == FILE_ACTION_RENAMED_NEW_NAME;
            bytes.extend(record(if last { 0 } else { length }, action, name));
        }
        let buffer: Vec<u32> = bytes
            .chunks_exact(4)
            .map(|value| u32::from_ne_bytes(value.try_into().unwrap()))
            .collect();
        let folder = Path::new("C:\\x");
        let expected: Vec<_> = [
            ("neu.txt", true),
            ("alt.txt", true),
            ("Büro.txt", false),
            ("a", true),
            ("sub\\b 😀", true),
        ]
        .map(|(name, names)| (folder.join(name), names))
        .into();
        assert_eq!(changes(folder, &buffer, bytes.len()), expected);
        // A cut off record must not be read beyond its end.
        assert_eq!(changes(folder, &buffer, bytes.len() - 6).len(), 4);
        assert!(changes(folder, &buffer, 0).is_empty());
    }

    fn events(jobs: &mpsc::Receiver<Job>, wait: Duration) -> Vec<Event> {
        let end = Instant::now() + wait;
        let mut events = Vec::new();
        while let Ok(job) = jobs.recv_timeout(end.saturating_duration_since(Instant::now())) {
            if let Job::Fs(event) = job {
                events.push(event);
            }
        }
        events
    }
    #[test]
    fn a_released_folder_is_closed_and_reported() {
        let root = std::env::temp_dir().join(crate::model::new_id());
        fs::create_dir_all(&root).unwrap();
        let (jobs, received) = mpsc::channel();
        let watcher = Watcher::new(0, jobs);
        watcher.watch(&root).unwrap();
        let handle = watcher.watches()[&root].folder.0 as usize;
        watcher.release(handle + 4096);
        assert_eq!(watcher.watches().len(), 1, "another device");
        watcher.release(handle);
        assert!(watcher.watches().is_empty());
        let reported = events(&received, Duration::from_millis(200));
        assert_eq!(reported, [Event::Released(root.clone())]);
        // Nothing is open any more, so exclusive access succeeds.
        let exclusive = unsafe {
            CreateFileW(
                shell::wide(&root).as_ptr(),
                FILE_LIST_DIRECTORY,
                0,
                null(),
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS,
                null_mut(),
            )
        };
        assert_ne!(exclusive, INVALID_HANDLE_VALUE);
        unsafe {
            CloseHandle(exclusive);
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn a_deleted_folder_is_reported() {
        let root = std::env::temp_dir().join(crate::model::new_id());
        fs::create_dir_all(&root).unwrap();
        let (jobs, received) = mpsc::channel();
        let watcher = Watcher::new(0, jobs);
        assert!(watcher.watch(&root.join("missing")).is_err());
        watcher.watch(&root).unwrap();
        fs::remove_dir(&root).unwrap();
        assert!(events(&received, Duration::from_secs(1)).contains(&Event::Gone(root)));
    }
}
