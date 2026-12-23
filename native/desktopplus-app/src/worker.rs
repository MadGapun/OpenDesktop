use crate::{
    desktop_items::{self, Desktop, Moved},
    index::Index,
    model::Tab,
    shell,
    watcher::{self, Watcher},
};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::os::windows::{ffi::OsStrExt, fs::MetadataExt};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
    mpsc::{self, Receiver, Sender},
};
use std::time::{Duration, Instant};
use windows_sys::Win32::System::Threading::{
    GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN, THREAD_MODE_BACKGROUND_END,
};
use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;

mod image_loader;
pub use image_loader::{ImageLoader, ImageRequest};

pub const WAKE: u32 = 0x8000 + 20;

#[derive(Clone, Debug)]
pub struct Row {
    pub path: PathBuf,
    pub name: Vec<u16>,
    pub kind: Vec<u16>,
    pub directory: bool,
    pub size: u64,
    pub modified: u64,
    pub created: u64,
    pub hidden: bool,
    pub parent_navigation: bool,
}
impl Row {
    pub fn read(path: PathBuf, extensions: bool) -> Option<Self> {
        let metadata = path.symlink_metadata().ok()?;
        Some(Self::new(path, &metadata, extensions))
    }
    fn new(path: PathBuf, metadata: &fs::Metadata, extensions: bool) -> Self {
        let shown = extensions && hidden_extension(&path).is_none();
        let name = if shown || metadata.is_dir() {
            path.file_name().unwrap_or(path.as_os_str())
        } else {
            path.file_stem()
                .filter(|name| !name.is_empty())
                .unwrap_or(path.as_os_str())
        };
        let kind = if metadata.is_dir() {
            "Folder".into()
        } else {
            path.extension()
                .map(|value| value.to_string_lossy().to_uppercase())
                .filter(|ext| !ext.is_empty())
                .unwrap_or_else(|| "File".into())
        };
        Self {
            name: name.encode_wide().collect(),
            kind: kind.encode_utf16().collect(),
            directory: metadata.is_dir(),
            size: metadata.len(),
            modified: metadata.last_write_time(),
            created: metadata.creation_time(),
            hidden: metadata.file_attributes() & 2 != 0,
            parent_navigation: false,
            path,
        }
    }
    pub fn photo(&self) -> bool {
        self.path.extension().is_some_and(|extension| {
            matches!(
                extension.to_string_lossy().to_ascii_lowercase().as_str(),
                "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "tif" | "tiff" | "heic"
            )
        })
    }
}

/// The extension of a shortcut. Windows never shows it, not even when file
/// extensions are switched on.
pub fn hidden_extension(path: &Path) -> Option<&str> {
    path.extension()?.to_str().filter(|extension| {
        extension.eq_ignore_ascii_case("lnk") || extension.eq_ignore_ascii_case("url")
    })
}

pub enum Job {
    Configure(Vec<PathBuf>),
    List {
        window: usize,
        generation: u64,
        gate: Arc<AtomicU64>,
        tab: Box<Tab>,
        query: String,
        sort: usize,
        descending: bool,
    },
    Transfer {
        owner: usize,
        action: shell::FileAction,
        sources: Vec<PathBuf>,
        destination: Option<PathBuf>,
    },
    /// Items that go from the desktop into pinned lists, by the id of their tab.
    Collect {
        owner: usize,
        lists: Vec<(String, Vec<(PathBuf, Desktop)>)>,
        folder: PathBuf,
    },
    /// Items that no list shows any more.
    GiveBack(Vec<PathBuf>),
    Sort {
        settings: Box<crate::model::Settings>,
        roots: Vec<PathBuf>,
        backups: PathBuf,
        /// Names of desktop items to leave alone.
        waiting: HashSet<std::ffi::OsString>,
    },
    Metadata {
        generation: u64,
        gate: Arc<AtomicU64>,
        path: PathBuf,
        modified: u64,
        column: usize,
    },

    /// A drive was connected or removed: look again which folders exist.
    CheckFolders,
    Fs(watcher::Event),
    Stop,
}
pub enum Output {
    Rows {
        window: usize,
        generation: u64,
        rows: Arc<Vec<Row>>,
        preparing: bool,
        error: Option<String>,
    },
    Changed(Vec<(PathBuf, bool)>),
    Indexed(PathBuf),
    /// A watched folder appeared, disappeared or has to be read again.
    Available(PathBuf),
    SearchStatus {
        count: u64,
        preparing: bool,
        error: Option<String>,
    },
    Done(Result<(), String>),
    Collected(Vec<(String, Vec<Moved>)>),
    GaveBack(Vec<Moved>),
    Sorted(Result<crate::sort::Report, String>),
    Image {
        path: PathBuf,
        modified: u64,
        spec: shell::ImageSpec,
        bitmap: Option<shell::Bitmap>,
        cancelled: bool,
    },
    Error(String),

    Metadata {
        path: PathBuf,
        modified: u64,
        column: usize,
        value: Option<Vec<u16>>,
    },
}

pub struct Worker {
    pub sender: Sender<Job>,
    pub receiver: Receiver<Output>,
    pub images: ImageLoader,
    pub watcher: Watcher,
    thread: Option<std::thread::JoinHandle<()>>,
    transfers: Option<std::thread::JoinHandle<()>>,
    stopping: Arc<AtomicBool>,
}
impl Worker {
    pub fn start(main: usize, directory: PathBuf) -> Self {
        Self::start_with(main, directory, Box::new(shell::transfer))
    }
    fn start_with(main: usize, directory: PathBuf, transfer: Box<TransferFn>) -> Self {
        let (sender, receiver) = mpsc::channel();
        let (outputs, results) = mpsc::channel();
        let images = ImageLoader::new(main, outputs.clone());
        let watcher = Watcher::new(main, sender.clone());
        let folders = watcher.clone();
        let stopping = Arc::new(AtomicBool::new(false));
        let stop = stopping.clone();
        let (transfers, transfer_jobs) = mpsc::channel();
        let transfer_thread = transfer_thread(
            main,
            transfer_jobs,
            outputs.clone(),
            stopping.clone(),
            transfer,
        );
        let thread = std::thread::Builder::new()
            .name("DesktopPlus I/O".into())
            .spawn(move || {
                let watcher = folders;
                unsafe {
                    windows_sys::Win32::System::Com::CoInitializeEx(
                        std::ptr::null(),
                        windows_sys::Win32::System::Com::COINIT_APARTMENTTHREADED as u32,
                    );
                }
                let mut worker = Engine {
                    main,
                    outputs,
                    directory,
                    indexes: HashMap::new(),
                    order: Vec::new(),
                    cursor: 0,
                    last_status: None,
                    missing: Missing::default(),
                };
                let mut lost = Lost::default();
                let mut pending = HashMap::<PathBuf, bool>::new();
                let mut pending_since = Instant::now();
                let mut next_step = Instant::now();
                let mut metadata = VecDeque::new();
                while !stop.load(Ordering::Relaxed) {
                    let active = worker.indexes.values().any(Index::has_work);
                    let now = Instant::now();
                    let mut timeout = if !metadata.is_empty() {
                        Duration::ZERO
                    } else if active {
                        next_step.saturating_duration_since(now)
                    } else {
                        worker
                            .indexes
                            .values()
                            .map(|index| {
                                index
                                    .wake_at()
                                    .max(next_step)
                                    .saturating_duration_since(now)
                            })
                            .min()
                            .unwrap_or(Duration::from_secs(3600))
                    };
                    if !pending.is_empty() {
                        timeout = timeout.min(
                            (pending_since + Duration::from_millis(200))
                                .saturating_duration_since(now),
                        );
                    }
                    if let Some(retry) = worker.missing.retry {
                        timeout = timeout.min(retry.saturating_duration_since(now));
                    }
                    if let Some(due) = lost.due() {
                        timeout = timeout.min(due.saturating_duration_since(now));
                    }
                    match receiver.recv_timeout(timeout) {
                        Ok(Job::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Ok(Job::Configure(paths)) => {
                            let keep: HashSet<_> = paths.iter().cloned().collect();
                            for root in worker.order.iter().filter(|root| !keep.contains(*root)) {
                                watcher.unwatch(root);
                                worker.indexes.remove(root);
                                worker.missing.folders.remove(root);
                            }
                            worker.order = paths;
                            worker.order.dedup();
                            for root in &worker.order {
                                if !worker.indexes.contains_key(root) {
                                    let started = Instant::now();
                                    if let Err(error) = watcher.watch(root) {
                                        worker.missing.insert(root);
                                        worker.missing.checked(started);
                                        worker.send(Output::Error(format!(
                                            "Cannot watch {}: {error}",
                                            root.display()
                                        )));
                                    }
                                    worker.indexes.insert(
                                        root.clone(),
                                        Index::open(root.clone(), &worker.directory),
                                    );
                                }
                            }
                            worker.publish_status();
                        }
                        Ok(Job::List {
                            window,
                            generation,
                            gate,
                            tab,
                            query,
                            sort,
                            descending,
                        }) => {
                            if gate.load(Ordering::Relaxed) != generation {
                                continue;
                            }
                            let cancelled = || gate.load(Ordering::Relaxed) != generation;
                            let (mut rows, preparing, error) =
                                worker.list(&tab, &query, sort, descending, cancelled);
                            if query.is_empty()
                                && tab.panel_type == "Folder"
                                && tab
                                    .extra
                                    .get("IconViewParentNavigationMode")
                                    .and_then(serde_json::Value::as_str)
                                    == Some("item")
                            {
                                if let Some(parent) = Path::new(&tab.folder_path).parent() {
                                    rows.insert(
                                        0,
                                        Row {
                                            path: parent.into(),
                                            name: "..".encode_utf16().collect(),
                                            kind: Vec::new(),
                                            directory: true,
                                            size: 0,
                                            modified: 0,
                                            created: 0,
                                            hidden: false,
                                            parent_navigation: true,
                                        },
                                    );
                                }
                            }
                            if !cancelled() {
                                worker.send(Output::Rows {
                                    window,
                                    generation,
                                    rows: Arc::new(rows),
                                    preparing,
                                    error,
                                });
                            }
                        }
                        Ok(
                            job @ (Job::Transfer { .. } | Job::Collect { .. } | Job::GiveBack(_)),
                        ) => {
                            let _ = transfers.send(job);
                        }
                        Ok(Job::Sort {
                            settings,
                            roots,
                            backups,
                            waiting,
                        }) => {
                            worker.send(Output::Sorted(crate::sort::run(
                                &settings, &roots, &backups, &waiting,
                            )));
                        }
                        Ok(Job::Metadata {
                            generation,
                            gate,
                            path,
                            modified,
                            column,
                        }) => {
                            metadata.push_back((generation, gate, path, modified, column));
                        }
                        Ok(Job::CheckFolders) => {
                            for root in worker.order.clone() {
                                if !root.is_dir() {
                                    worker.missing.insert(&root);
                                    worker.send(Output::Available(root));
                                }
                            }
                            worker.missing.retry = Some(Instant::now());
                        }
                        Ok(Job::Fs(watcher::Event::Changed(paths))) => {
                            if pending.is_empty() {
                                pending_since = Instant::now();
                            }
                            for (path, structural) in paths {
                                pending
                                    .entry(path)
                                    .and_modify(|value| *value |= structural)
                                    .or_insert(structural);
                            }
                            // Reading everything again is cheaper from here on.
                            if pending.len() > 4096 {
                                pending.clear();
                                for root in &worker.order {
                                    lost.insert(root.clone());
                                }
                            }
                        }
                        Ok(Job::Fs(watcher::Event::Lost(root))) => lost.insert(root),
                        Ok(Job::Fs(
                            event @ (watcher::Event::Gone(_) | watcher::Event::Released(_)),
                        )) => {
                            let (root, released) = match event {
                                watcher::Event::Released(root) => (root, true),
                                watcher::Event::Gone(root) => (root, false),
                                _ => unreachable!(),
                            };
                            if worker.indexes.contains_key(&root) {
                                watcher.unwatch(&root);
                                worker.missing.gone(&root);
                                // Also closes the folders of a scan in progress.
                                worker.indexes.remove(&root);
                                worker.indexes.insert(
                                    root.clone(),
                                    Index::open(root.clone(), &worker.directory),
                                );
                                if !released && !root.is_dir() {
                                    worker.send(Output::Available(root));
                                }
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            if let Some((generation, gate, path, modified, column)) =
                                metadata.pop_front()
                            {
                                let cancelled = gate.load(Ordering::Relaxed) != generation;
                                let value =
                                    (!cancelled).then(|| crate::metadata::read(&path, column));
                                worker.send(Output::Metadata {
                                    path,
                                    modified,
                                    column,
                                    value,
                                });
                            }
                        }
                    }
                    if !pending.is_empty() && pending_since.elapsed() >= Duration::from_millis(200)
                    {
                        let changes: Vec<_> = pending.drain().collect();
                        for index in worker.indexes.values_mut() {
                            index.change_all(
                                changes
                                    .iter()
                                    .filter(|(_, structural)| *structural)
                                    .map(|(path, _)| path.as_path()),
                            );
                        }
                        worker.send(Output::Changed(changes));
                        worker.publish_status();
                    }
                    for root in lost.take() {
                        if let Some(index) = worker.indexes.get_mut(&root) {
                            index.refresh();
                            worker.send(Output::Available(root));
                        }
                    }
                    if worker
                        .missing
                        .retry
                        .is_some_and(|retry| Instant::now() >= retry)
                    {
                        let started = Instant::now();
                        for root in worker.missing.folders.clone() {
                            if watcher.watch(&root).is_err() {
                                continue;
                            }
                            worker.missing.folders.remove(&root);
                            if let Some(index) = worker.indexes.get_mut(&root) {
                                index.refresh();
                            }
                            worker.send(Output::Available(root));
                        }
                        worker.missing.checked(started);
                    }
                    if Instant::now() >= next_step {
                        let started = Instant::now();
                        worker.step();
                        // Target about 5% of one CPU core; foreground jobs can interrupt the wait.
                        next_step = Instant::now()
                            + (started.elapsed() * 19)
                                .clamp(Duration::from_millis(40), Duration::from_millis(500));
                    }
                }
                for root in &worker.order {
                    watcher.unwatch(root);
                }
                unsafe {
                    windows_sys::Win32::System::Com::CoUninitialize();
                }
            })
            .expect("Cannot create I/O worker");
        Self {
            sender,
            receiver: results,
            images,
            watcher,
            thread: Some(thread),
            transfers: Some(transfer_thread),
            stopping,
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.stopping.store(true, Ordering::Relaxed);
        let _ = self.sender.send(Job::Stop);
        // Requests are bounded/cooperative. Do not leave background writers
        // running after the application has released its single-instance lock.
        // The I/O worker owns the queue of the transfer thread, so it ends first.
        for thread in [self.thread.take(), self.transfers.take()]
            .into_iter()
            .flatten()
        {
            let _ = thread.join();
        }
    }
}

type TransferFn = dyn Fn(
        windows_sys::Win32::Foundation::HWND,
        shell::FileAction,
        &[PathBuf],
        Option<&Path>,
    ) -> Result<(), String>
    + Send;
/// Copying can take minutes or wait for an answer in a Windows dialog. Panels
/// have to stay usable meanwhile. Transfers still run one after another.
fn transfer_thread(
    main: usize,
    jobs: Receiver<Job>,
    outputs: Sender<Output>,
    stopping: Arc<AtomicBool>,
    transfer: Box<TransferFn>,
) -> std::thread::JoinHandle<()> {
    use windows_sys::Win32::System::Com::*;
    std::thread::Builder::new()
        .name("DesktopPlus transfers".into())
        .spawn(move || {
            let initialized =
                unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) >= 0 };
            for job in jobs {
                if stopping.load(Ordering::Relaxed) {
                    break;
                }
                let output = match job {
                    Job::Transfer {
                        owner,
                        action,
                        sources,
                        destination,
                    } => Output::Done(transfer(
                        owner as _,
                        action,
                        &sources,
                        destination.as_deref(),
                    )),
                    Job::Collect {
                        owner,
                        lists,
                        folder,
                    } => {
                        let counts: Vec<_> = lists
                            .iter()
                            .map(|(tab, items)| (tab.clone(), items.len()))
                            .collect();
                        let items = lists.into_iter().flat_map(|(_, items)| items).collect();
                        let mut moved = desktop_items::collect(items, &folder, &|paths| {
                            transfer(owner as _, shell::FileAction::Recycle, paths, None)
                        })
                        .into_iter();
                        Output::Collected(
                            counts
                                .into_iter()
                                .map(|(tab, count)| (tab, moved.by_ref().take(count).collect()))
                                .collect(),
                        )
                    }
                    Job::GiveBack(items) => {
                        Output::GaveBack(desktop_items::give_back(items, &shell::desktop()))
                    }
                    _ => continue,
                };
                if outputs.send(output).is_ok() {
                    unsafe {
                        PostMessageW(main as _, WAKE, 0, 0);
                    }
                }
            }
            if initialized {
                unsafe {
                    CoUninitialize();
                }
            }
        })
        .expect("Cannot create transfer worker")
}

/// Folders that cannot be watched at the moment, for example on a drive that is
/// connected later.
#[derive(Default)]
struct Missing {
    folders: HashSet<PathBuf>,
    retry: Option<Instant>,
}
impl Missing {
    const RETRY: Duration = Duration::from_secs(15);
    /// The first attempt follows at once. It also closes the old watch, which
    /// would otherwise keep the name of a deleted folder occupied.
    fn insert(&mut self, folder: &Path) -> bool {
        let new = self.folders.insert(folder.to_owned());
        if new {
            self.retry = Some(Instant::now());
        }
        new
    }
    /// Deleted or released for removal: do not reopen it at once.
    fn gone(&mut self, folder: &Path) {
        self.folders.insert(folder.to_owned());
        self.retry = Some(Instant::now() + Self::RETRY);
    }
    /// An unreachable server can take long to answer. Wait longer after that.
    fn checked(&mut self, started: Instant) {
        self.retry = (!self.folders.is_empty()).then(|| {
            Instant::now() + (started.elapsed() * 20).clamp(Self::RETRY, Duration::from_secs(600))
        });
    }
}
/// Folders with more changes than Windows could report. They are read again once
/// it is quiet, but during a long copy at least every ten seconds.
#[derive(Default)]
struct Lost {
    folders: HashSet<PathBuf>,
    first: Option<Instant>,
    last: Option<Instant>,
}
impl Lost {
    fn insert(&mut self, folder: PathBuf) {
        let now = Instant::now();
        self.folders.insert(folder);
        self.first.get_or_insert(now);
        self.last = Some(now);
    }
    fn due(&self) -> Option<Instant> {
        Some((self.last? + Duration::from_secs(1)).min(self.first? + Duration::from_secs(10)))
    }
    fn take(&mut self) -> HashSet<PathBuf> {
        if self.due().is_some_and(|due| Instant::now() >= due) {
            std::mem::take(self).folders
        } else {
            HashSet::new()
        }
    }
}
struct Engine {
    main: usize,
    outputs: Sender<Output>,
    directory: PathBuf,
    indexes: HashMap<PathBuf, Index>,
    order: Vec<PathBuf>,
    cursor: usize,
    last_status: Option<(u64, bool, Option<String>)>,
    missing: Missing,
}
struct Background(bool);
impl Background {
    fn enter() -> Self {
        Self(unsafe { SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) } != 0)
    }
}
impl Drop for Background {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_END);
            }
        }
    }
}
impl Engine {
    fn publish_status(&mut self) {
        let status = (
            self.indexes.values().map(Index::published_count).sum(),
            self.indexes.values().any(Index::preparing),
            self.order
                .iter()
                .filter_map(|root| self.indexes.get(root))
                .find_map(|index| {
                    index
                        .error
                        .as_ref()
                        .map(|error| format!("{}: {error}", index.root.display()))
                }),
        );
        if self.last_status.as_ref() != Some(&status) {
            self.send(Output::SearchStatus {
                count: status.0,
                preparing: status.1,
                error: status.2.clone(),
            });
            self.last_status = Some(status);
        }
    }
    fn send(&self, output: Output) {
        if self.outputs.send(output).is_ok() {
            unsafe {
                PostMessageW(self.main as _, WAKE, 0, 0);
            }
        }
    }
    fn list(
        &mut self,
        tab: &Tab,
        query: &str,
        sort: usize,
        descending: bool,
        cancelled: impl Fn() -> bool,
    ) -> (Vec<Row>, bool, Option<String>) {
        if tab.panel_type.eq_ignore_ascii_case("RecycleBin") {
            return match shell::recycle_rows(tab.show_file_extensions) {
                Ok(mut rows) => {
                    if !query.is_empty() {
                        rows.retain(|row| {
                            String::from_utf16_lossy(&row.name)
                                .to_lowercase()
                                .contains(&query.to_lowercase())
                        });
                    }
                    rows.sort_by(|a, b| ordinal(&a.name, &b.name));
                    (rows, false, None)
                }
                Err(error) => (Vec::new(), false, Some(error)),
            };
        }
        let root = Path::new(&tab.folder_path);
        let mut preparing = false;
        let mut entries = Vec::new();
        let paths: Result<Vec<PathBuf>, String> = if tab.pinned() {
            Ok(tab.pinned_items.iter().map(PathBuf::from).collect())
        } else if query.chars().count() >= 2 {
            if let Some(index) = self.indexes.get_mut(root) {
                preparing = index.preparing();
                index
                    .prepare_search()
                    .and_then(|()| index.search(query, tab.show_file_extensions, &cancelled))
            } else {
                preparing = true;
                Ok(Vec::new())
            }
        } else {
            fs::read_dir(root)
                .map_err(|e| {
                    if self.indexes.contains_key(root) {
                        self.missing.insert(root);
                    }
                    format!("Cannot open {}: {e}", root.display())
                })
                .map(|found| {
                    entries = found.filter_map(Result::ok).collect();
                    Vec::new()
                })
        };
        let paths = match paths {
            Ok(paths) => paths,
            Err(error) => return (Vec::new(), preparing, Some(error)),
        };
        let needle = query.to_lowercase();
        let mut rows = Vec::with_capacity(paths.len() + entries.len());
        let extensions = tab.show_file_extensions;
        // Windows already delivers the details with the folder. Asking for every
        // file again takes most of the time in large folders.
        let read = paths
            .into_iter()
            .map(|path| Row::read(path, extensions))
            .chain(entries.into_iter().map(|entry| {
                let metadata = entry.metadata().ok()?;
                Some(Row::new(entry.path(), &metadata, extensions))
            }));
        for row in read {
            if cancelled() {
                return (Vec::new(), preparing, None);
            }
            if let Some(row) = row {
                if !tab.show_hidden && row.hidden {
                    continue;
                }
                if (tab.pinned() || query.chars().count() < 2)
                    && !needle.is_empty()
                    && !String::from_utf16_lossy(&row.name)
                        .to_lowercase()
                        .contains(&needle)
                {
                    continue;
                }
                if tab.view_mode == "photos" && !row.photo() {
                    continue;
                }
                rows.push(row);
            }
        }
        if query.chars().count() < 2 || tab.pinned() {
            if sort >= 5 {
                let mut keyed = Vec::with_capacity(rows.len());
                for row in rows {
                    if cancelled() {
                        return (Vec::new(), preparing, None);
                    }
                    keyed.push((crate::metadata::read(&row.path, sort), row));
                }
                keyed.sort_by(|(a_key, a), (b_key, b)| {
                    b.directory
                        .cmp(&a.directory)
                        .then_with(|| {
                            let order = ordinal(a_key, b_key);
                            if descending { order.reverse() } else { order }
                        })
                        .then_with(|| ordinal(&a.name, &b.name))
                });
                return (
                    keyed.into_iter().map(|(_, row)| row).collect(),
                    preparing,
                    None,
                );
            }
            rows.sort_by(|a, b| {
                b.directory
                    .cmp(&a.directory)
                    .then_with(|| {
                        let order = match sort {
                            1 => a.kind.cmp(&b.kind),
                            2 => a.size.cmp(&b.size),
                            3 => a.modified.cmp(&b.modified),
                            4 => a.created.cmp(&b.created),
                            _ => ordinal(&a.name, &b.name),
                        };
                        if descending { order.reverse() } else { order }
                    })
                    .then_with(|| ordinal(&a.name, &b.name))
            });
        }
        (rows, preparing, None)
    }
    fn step(&mut self) {
        let _background = Background::enter();
        let mut publish = false;
        let length = self.order.len();
        for _ in 0..length {
            self.cursor %= length;
            let root = self.order[self.cursor].clone();
            self.cursor += 1;
            let Some(index) = self.indexes.get_mut(&root) else {
                continue;
            };
            if !index.has_work() {
                if let Err(error) = index.persist_if_due() {
                    self.send(Output::Error(format!("Search index: {error}")));
                }
                continue;
            }
            let started = Instant::now();
            let mut result = Ok(false);
            for _ in 0..16 {
                result = index.step();
                if result != Ok(false) || started.elapsed() >= Duration::from_millis(4) {
                    break;
                }
            }
            let notify = index.last_notification.elapsed() >= Duration::from_millis(800);
            if notify {
                index.last_notification = Instant::now();
            }
            publish = notify || result != Ok(false);
            if let Err(error) = &result {
                index.failed(error.clone());
            }
            match result {
                Ok(true) => self.send(Output::Indexed(root)),
                Ok(false) if notify && !index.complete => self.send(Output::Indexed(root)),
                Err(error) => self.send(Output::Error(format!("Search index: {error}"))),
                _ => {}
            }
            break;
        }
        let mut total: usize = self.indexes.values().map(Index::memory_bytes).sum();
        if total > 64 * 1024 * 1024 {
            for root in self.order.iter().rev() {
                if let Some(index) = self.indexes.get_mut(root) {
                    total -= index.memory_bytes();
                    index.trim_memory();
                    total += index.memory_bytes();
                }
                if total <= 64 * 1024 * 1024 {
                    break;
                }
            }
        }
        if publish {
            self.publish_status();
        }
    }
}
pub fn ordinal(left: &[u16], right: &[u16]) -> std::cmp::Ordering {
    unsafe {
        windows_sys::Win32::Globalization::CompareStringOrdinal(
            left.as_ptr(),
            left.len() as i32,
            right.as_ptr(),
            right.len() as i32,
            1,
        )
    }
    .cmp(&2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_long_series_of_lost_changes_is_read_again_in_between() {
        let start = Instant::now();
        let mut lost = Lost::default();
        assert!(lost.due().is_none() && lost.take().is_empty());
        lost.insert("C:\\a".into());
        assert!(lost.take().is_empty(), "wait until it is quiet");
        assert!(lost.due().unwrap() >= start + Duration::from_secs(1));
        // Still changing after ten seconds.
        lost.first = Instant::now().checked_sub(Duration::from_secs(10));
        lost.insert("C:\\b".into());
        assert_eq!(lost.take().len(), 2);
        assert!(lost.due().is_none());
    }
    #[test]
    fn status_aggregates_roots_and_does_not_repeat_unchanged_ready_notifications() {
        struct Fixture(PathBuf);
        impl Drop for Fixture {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let fixture = Fixture(
            std::env::temp_dir().join(format!("desktopplus-worker-{}", crate::model::new_id())),
        );
        let roots = vec![fixture.0.join("one"), fixture.0.join("two")];
        let (outputs, results) = mpsc::channel();
        let mut engine = Engine {
            main: 0,
            outputs,
            directory: fixture.0.join("cache"),
            indexes: HashMap::new(),
            order: roots.clone(),
            cursor: 0,
            last_status: None,
            missing: Missing::default(),
        };
        for root in &roots {
            fs::create_dir_all(root).unwrap();
            fs::write(root.join("report.txt"), "test").unwrap();
            engine
                .indexes
                .insert(root.clone(), Index::open(root.clone(), &engine.directory));
        }
        assert!(engine.indexes.get_mut(&roots[0]).unwrap().step().unwrap());
        engine.publish_status();
        assert!(matches!(
            results.try_recv().unwrap(),
            Output::SearchStatus {
                count: 1,
                preparing: true,
                error: None
            }
        ));
        assert!(engine.indexes.get_mut(&roots[1]).unwrap().step().unwrap());
        engine.publish_status();
        assert!(matches!(
            results.try_recv().unwrap(),
            Output::SearchStatus {
                count: 2,
                preparing: false,
                error: None
            }
        ));
        engine.indexes.get_mut(&roots[0]).unwrap().refresh();
        engine.publish_status();
        assert!(results.try_recv().is_err());
        engine
            .indexes
            .get_mut(&roots[1])
            .unwrap()
            .failed("test failure".into());
        engine.publish_status();
        assert!(matches!(
            results.try_recv().unwrap(),
            Output::SearchStatus {
                preparing: false,
                error: Some(_),
                ..
            }
        ));
        // Drop open files before removing the fixture on Windows.
        drop(engine);
    }
    fn list_job(folder: &Path, generation: u64) -> Job {
        Job::List {
            window: 1,
            generation,
            gate: Arc::new(AtomicU64::new(generation)),
            tab: Box::new(Tab::folder(folder)),
            query: String::new(),
            sort: 0,
            descending: false,
        }
    }
    fn wait_for(worker: &Worker, seconds: u64, accept: impl Fn(&Output) -> bool) -> Option<Output> {
        let end = Instant::now() + Duration::from_secs(seconds);
        while let Ok(output) = worker
            .receiver
            .recv_timeout(end.saturating_duration_since(Instant::now()))
        {
            if accept(&output) {
                return Some(output);
            }
        }
        None
    }
    #[test]
    fn panels_keep_loading_while_files_are_copied_and_quitting_waits_for_the_copy() {
        let root = std::env::temp_dir().join(crate::model::new_id());
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("report.txt"), "test").unwrap();
        let (release, blocked) = mpsc::channel::<()>();
        let copied = Arc::new(AtomicU64::new(0));
        let count = copied.clone();
        let worker = Worker::start_with(
            0,
            root.join("cache"),
            Box::new(move |_, _, _, _| {
                let _ = blocked.recv_timeout(Duration::from_secs(5));
                count.fetch_add(1, Ordering::Relaxed);
                Ok(())
            }),
        );
        worker
            .sender
            .send(Job::Transfer {
                owner: 0,
                action: shell::FileAction::Copy,
                sources: Vec::new(),
                destination: None,
            })
            .unwrap();
        worker.sender.send(list_job(&root, 1)).unwrap();
        let rows = wait_for(&worker, 2, |output| matches!(output, Output::Rows { .. }));
        release.send(()).unwrap();
        let done = wait_for(&worker, 5, |output| matches!(output, Output::Done(Ok(()))));
        // A copy in progress is finished, not cut off, when the program quits.
        worker
            .sender
            .send(Job::Transfer {
                owner: 0,
                action: shell::FileAction::Copy,
                sources: Vec::new(),
                destination: None,
            })
            .unwrap();
        std::thread::sleep(Duration::from_millis(300));
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            let _ = release.send(());
        });
        drop(worker);
        fs::remove_dir_all(root).unwrap();
        assert!(rows.is_some(), "the panel waited for the copy");
        assert!(done.is_some());
        assert_eq!(copied.load(Ordering::Relaxed), 2);
    }
    #[test]
    fn rows_of_a_folder_match_the_files() {
        let root = std::env::temp_dir().join(crate::model::new_id());
        fs::create_dir_all(root.join("Folder.with dot")).unwrap();
        fs::write(root.join("report.final.txt"), "12345").unwrap();
        fs::write(root.join("README"), "").unwrap();
        let (outputs, _results) = mpsc::channel();
        let mut engine = Engine {
            main: 0,
            outputs,
            directory: root.join("cache"),
            indexes: HashMap::new(),
            order: Vec::new(),
            cursor: 0,
            last_status: None,
            missing: Missing::default(),
        };
        for extensions in [true, false] {
            let tab = Tab {
                show_file_extensions: extensions,
                ..Tab::folder(&root)
            };
            let (rows, _, error) = engine.list(&tab, "", 0, false, || false);
            assert!(error.is_none());
            assert_eq!(rows.len(), 3);
            for row in rows {
                let expected = Row::read(row.path.clone(), extensions).unwrap();
                assert_eq!(format!("{row:?}"), format!("{expected:?}"));
            }
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn shortcuts_are_shown_like_on_the_desktop() {
        let root = std::env::temp_dir().join(crate::model::new_id());
        fs::create_dir_all(root.join("Folder.lnk")).unwrap();
        for name in ["Editor 2.0.lnk", "Web.URL", "report.txt"] {
            fs::write(root.join(name), "").unwrap();
        }
        let shown = |name: &str, extensions| {
            String::from_utf16_lossy(&Row::read(root.join(name), extensions).unwrap().name)
        };
        let names = [true, false].map(|extensions| {
            ["Editor 2.0.lnk", "Web.URL", "report.txt", "Folder.lnk"]
                .map(|name| shown(name, extensions))
        });
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(names[0], ["Editor 2.0", "Web", "report.txt", "Folder.lnk"]);
        assert_eq!(names[1], ["Editor 2.0", "Web", "report", "Folder.lnk"]);
    }
    #[test]
    #[ignore = "measurement: cargo test --release listing_speed -- --ignored --nocapture"]
    fn listing_speed() {
        let root = std::env::temp_dir().join(crate::model::new_id());
        fs::create_dir_all(&root).unwrap();
        let count = 10_000;
        for number in 0..count {
            fs::write(root.join(format!("file {number}.txt")), "").unwrap();
        }
        let paths = || fs::read_dir(&root).unwrap().filter_map(Result::ok);
        for _ in 0..3 {
            let start = Instant::now();
            let single = paths().filter_map(|e| Row::read(e.path(), true)).count();
            let before = start.elapsed();
            let start = Instant::now();
            let together = paths()
                .filter_map(|e| Some(Row::new(e.path(), &e.metadata().ok()?, true)))
                .count();
            println!(
                "{count} files: one by one {before:?}, with the folder {:?}",
                start.elapsed()
            );
            assert_eq!((single, together), (count, count));
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn a_folder_that_appears_later_is_shown_and_watched() {
        let root = std::env::temp_dir().join(crate::model::new_id());
        let folder = root.join("drive");
        fs::create_dir_all(&root).unwrap();
        let worker = Worker::start(0, root.join("cache"));
        let changed = |name: &str| {
            let path = folder.join(name);
            move |output: &Output| matches!(output, Output::Changed(paths) if paths.iter().any(|(changed, _)| *changed == path))
        };
        // Not connected yet when the program starts.
        worker
            .sender
            .send(Job::Configure(vec![folder.clone()]))
            .unwrap();
        worker.sender.send(list_job(&folder, 1)).unwrap();
        let first = wait_for(&worker, 5, |output| {
            matches!(output, Output::Rows { error: Some(_), .. })
        });
        fs::create_dir(&folder).unwrap();
        worker.sender.send(Job::CheckFolders).unwrap();
        let shown = wait_for(
            &worker,
            5,
            |output| matches!(output, Output::Available(path) if *path == folder),
        );
        fs::write(folder.join("one.txt"), "test").unwrap();
        let one = wait_for(&worker, 5, changed("one.txt"));
        // Disconnected and connected again while the program is running.
        let away = root.join("away");
        fs::rename(&folder, &away).unwrap();
        worker.sender.send(Job::CheckFolders).unwrap();
        let gone = wait_for(
            &worker,
            5,
            |output| matches!(output, Output::Available(path) if *path == folder),
        );
        fs::rename(&away, &folder).unwrap();
        worker.sender.send(Job::CheckFolders).unwrap();
        let back = wait_for(
            &worker,
            5,
            |output| matches!(output, Output::Available(path) if *path == folder),
        );
        fs::write(folder.join("two.txt"), "test").unwrap();
        let two = wait_for(&worker, 5, changed("two.txt"));
        drop(worker);
        fs::remove_dir_all(root).unwrap();
        assert!(first.is_some());
        assert!(shown.is_some() && one.is_some(), "first connection");
        assert!(gone.is_some(), "disconnection");
        assert!(back.is_some() && two.is_some(), "second connection");
    }
}
