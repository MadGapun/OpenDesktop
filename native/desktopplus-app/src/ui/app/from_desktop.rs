//! What is dragged from the desktop into a panel leaves the desktop.
use super::*;
use desktop_items::{Desktop, Moved};

impl App {
    /// Moves the items that come from the desktop and returns the others.
    pub(super) fn take_from_desktop(
        &mut self,
        hwnd: usize,
        index: usize,
        files: Vec<PathBuf>,
        shift: bool,
        folder: Option<&Path>,
    ) -> Vec<PathBuf> {
        let tab = self.settings.windows[index].active();
        let list = folder.is_none() && tab.pinned();
        if !list && (shift || folder.is_none() && !tab.panel_type.eq_ignore_ascii_case("Folder")) {
            // Moved or deleted anyway.
            return files;
        }
        let target = folder.map_or_else(|| PathBuf::from(&tab.folder_path), Path::to_owned);
        let tab = tab.tab_id.clone();
        let shown = crate::sort::shown_folders(&self.settings);
        let mut items = Vec::new();
        let mut others = Vec::new();
        for file in files {
            match desktop_items::desktop_of(&file) {
                Some(_)
                    if !list
                        && file
                            .parent()
                            .is_some_and(|p| desktop_items::same(p, &target)) =>
                {
                    // It is in this folder already.
                }
                // A panel would lose its folder, and folders of all users stay.
                Some(desktop)
                    if !(shown
                        .iter()
                        .any(|shown| crate::sort::contains(&file, shown))
                        || !list && crate::sort::contains(&file, &target)
                        || desktop == Desktop::Shared && file.is_dir()) =>
                {
                    items.push((file, desktop));
                }
                _ => others.push(file),
            }
        }
        others.extend(self.leave_shared(hwnd, &mut items));
        if !items.is_empty() {
            let _ = self.worker.sender.send(if list {
                Job::Collect {
                    owner: hwnd,
                    lists: vec![(tab, items)],
                    folder: desktop_items::folder(&self.settings),
                }
            } else {
                Job::Transfer {
                    owner: hwnd,
                    action: shell::FileAction::Move,
                    sources: items.into_iter().map(|(path, _)| path).collect(),
                    destination: Some(target),
                }
            });
        }
        others
    }
    /// Asks before icons disappear for all users. Returns those that stay.
    fn leave_shared(&self, owner: usize, items: &mut Vec<(PathBuf, Desktop)>) -> Vec<PathBuf> {
        let shared: Vec<_> = items
            .iter()
            .filter(|(_, desktop)| *desktop == Desktop::Shared)
            .map(|(path, _)| path.file_stem().unwrap_or_default().to_string_lossy())
            .collect();
        if shared.is_empty() {
            return Vec::new();
        }
        let question = crate::locale::text(SHARED_DESKTOP).replace("{names}", &names(&shared));
        if confirm(owner as _, &question) {
            return Vec::new();
        }
        let (stay, own): (Vec<_>, Vec<_>) = std::mem::take(items)
            .into_iter()
            .partition(|(_, desktop)| *desktop == Desktop::Shared);
        *items = own;
        stay.into_iter().map(|(path, _)| path).collect()
    }
    /// Moves items into several pinned lists at once, with at most one question.
    /// What has to stay on the desktop is only referred to.
    pub(super) fn sort_into_lists(&mut self, lists: Vec<(String, Vec<PathBuf>)>) {
        let mut items = Vec::new();
        let mut others = Vec::new();
        for path in lists.iter().flat_map(|(_, paths)| paths) {
            match desktop_items::desktop_of(path) {
                Some(desktop) => items.push((path.clone(), desktop)),
                None => others.push(path.clone()),
            }
        }
        others.extend(self.leave_shared(self.main as usize, &mut items));
        let mut jobs = Vec::new();
        for (tab, paths) in lists {
            if let Some(list) = self.list_mut(&tab) {
                for path in paths.iter().filter(|path| others.contains(path)) {
                    pin(list, path);
                }
            }
            let items: Vec<_> = items
                .iter()
                .filter(|(path, _)| paths.contains(path))
                .cloned()
                .collect();
            if !items.is_empty() {
                jobs.push((tab, items));
            }
        }
        if !jobs.is_empty() {
            let _ = self.worker.sender.send(Job::Collect {
                owner: self.main as usize,
                lists: jobs,
                folder: desktop_items::folder(&self.settings),
            });
        }
        self.lists_changed();
    }
    fn list_mut(&mut self, tab: &str) -> Option<&mut Tab> {
        self.settings
            .windows
            .iter_mut()
            .flat_map(|panel| panel.tabs.iter_mut().flatten())
            .find(|entry| entry.tab_id == tab)
    }
    pub(super) fn collected(&mut self, lists: Vec<(String, Vec<Moved>)>) {
        let done: Vec<_> = lists
            .iter()
            .flat_map(|(_, moved)| desktop_items::succeeded(moved))
            .collect();
        // Entries that referred to the item on the desktop follow it.
        desktop_items::relink(&mut self.settings, &done);
        for (tab, moved) in &lists {
            if let Some(list) = self.list_mut(tab) {
                for item in moved {
                    pin(list, item.to.as_ref().unwrap_or(&item.from));
                }
            }
        }
        // The list may have been removed meanwhile. Then the items return at once.
        self.kept_items.extend(done.into_iter().map(|(_, to)| to));
        self.lists_changed();
        let moved: Vec<_> = lists.into_iter().flat_map(|(_, moved)| moved).collect();
        self.report(STAYS, &moved);
    }
    fn lists_changed(&mut self) {
        self.configure();
        self.changed();
        for hwnd in self.windows.keys().copied().collect::<Vec<_>>() {
            self.refresh(hwnd);
        }
    }
    fn report(&self, title: &str, moved: &[Moved]) {
        let failures = desktop_items::failures(moved);
        if !failures.is_empty() {
            message(
                self.main,
                &format!("{}\n\n{failures}", crate::locale::text(title)),
            );
        }
    }
    /// Runs after every event. Closing a tab, removing a panel or applying a layout
    /// can take an item out of the last list that shows it.
    pub(super) fn return_dropped_items(&mut self) {
        let listed = desktop_items::listed(&self.settings);
        if listed == self.kept_items {
            return;
        }
        let dropped = desktop_items::dropped(&self.kept_items, &listed);
        self.kept_items = listed;
        if !dropped.is_empty() {
            let _ = self.worker.sender.send(Job::GiveBack(dropped));
        }
    }
    /// Items of the saved layouts stay when another layout takes over.
    pub(super) fn keep_layout_items(&mut self) {
        let held = desktop_items::in_layouts(&self.settings);
        self.kept_items = desktop_items::dropped(&self.kept_items, &held)
            .into_iter()
            .collect();
    }
    /// After a layout was replaced or deleted: `before` are the items it held.
    pub(super) fn return_layout_items(&mut self, before: HashSet<PathBuf>) {
        let mut now = desktop_items::listed(&self.settings);
        now.extend(desktop_items::in_layouts(&self.settings));
        let dropped = desktop_items::dropped(&before, &now);
        if !dropped.is_empty() {
            let _ = self.worker.sender.send(Job::GiveBack(dropped));
        }
    }
    pub(super) fn return_forgotten_items(&mut self) {
        self.kept_items = desktop_items::listed(&self.settings);
        // Other settings do not know what the usual ones show.
        if self.smoke.is_some() || self.store.path != Store::new(None).path {
            return;
        }
        let items = desktop_items::unlisted(&self.settings);
        if !items.is_empty() {
            let _ = self.worker.sender.send(Job::GiveBack(items));
        }
    }
    pub(super) fn gave_back(&mut self, moved: Vec<Moved>) {
        let done = desktop_items::succeeded(&moved);
        if !done.is_empty() {
            // Saved layouts refer to the items on the desktop from now on.
            desktop_items::relink(&mut self.settings, &done);
            self.lists_changed();
            self.status(&crate::locale::text(RETURNED).replace("{count}", &done.len().to_string()));
        }
        self.report(NOT_RETURNED, &moved);
    }
    /// Removes entries whose item was dragged out or deleted elsewhere.
    pub(super) fn forget_moved_items(&mut self, paths: &[(PathBuf, bool)]) {
        let gone: Vec<_> = paths
            .iter()
            .map(|(path, _)| path)
            .filter(|path| {
                self.kept_items
                    .iter()
                    .any(|item| desktop_items::same(item, path))
                    && path.parent().is_some_and(Path::is_dir)
                    && path.symlink_metadata().is_err()
            })
            .collect();
        if gone.is_empty() {
            return;
        }
        for tab in self
            .settings
            .windows
            .iter_mut()
            .flat_map(|panel| panel.tabs.iter_mut().flatten())
            .filter(|tab| tab.pinned())
        {
            tab.pinned_items.retain(|item| {
                !gone
                    .iter()
                    .any(|gone| desktop_items::same(gone, Path::new(item)))
            });
        }
        self.lists_changed();
    }
    pub(super) fn selected_kept_items(&self, hwnd: usize) -> Vec<PathBuf> {
        if !self
            .panel_index(hwnd)
            .is_some_and(|index| self.settings.windows[index].active().pinned())
        {
            return Vec::new();
        }
        let mut paths = self.selected_paths(hwnd);
        paths.retain(|path| desktop_items::is_kept(&self.settings, path));
        paths
    }
    /// Takes the selected items out of every list, so that they return.
    pub(super) fn put_back(&mut self, hwnd: usize) {
        let items = self.selected_kept_items(hwnd);
        if items.is_empty() {
            return;
        }
        for tab in self
            .settings
            .windows
            .iter_mut()
            .flat_map(|panel| panel.tabs.iter_mut().flatten())
            .filter(|tab| tab.pinned())
        {
            tab.pinned_items.retain(|path| {
                !items
                    .iter()
                    .any(|item| desktop_items::same(item, Path::new(path)))
            });
        }
        self.lists_changed();
    }
}

/// Adds an existing item to a list, once.
fn pin(list: &mut Tab, path: &Path) {
    let known = |known: &String| desktop_items::same(Path::new(known), path);
    if path.symlink_metadata().is_ok() && !list.pinned_items.iter().any(known) {
        list.pinned_items.push(path.to_string_lossy().into_owned());
    }
}
/// A question with too many lines would not fit on the screen.
fn names(all: &[std::borrow::Cow<str>]) -> String {
    let mut text = all[..all.len().min(8)].join("\n");
    if all.len() > 8 {
        text.push_str("\n…");
    }
    text
}

/// Before the program is removed. 0: nothing is left, 3: still running, 4: something stays.
pub fn return_desktop_items(store: &Store, settings: &mut Settings) -> Result<i32, String> {
    unsafe {
        let running = OpenMutexW(
            SYNCHRONIZATION_SYNCHRONIZE,
            0,
            wide("Local\\DesktopPlus.Native").as_ptr(),
        );
        if !running.is_null() {
            CloseHandle(running);
            return Ok(3);
        }
    }
    let (count, complete) = desktop_items::give_back_all(settings, &shell::desktop());
    if count > 0 {
        store.save(settings)?;
    }
    Ok(if complete { 0 } else { 4 })
}

const SHARED_DESKTOP: &str = "These icons are on the desktop of all users of this computer:\n{names}\n\nIf they move into the panel, they disappear for everyone. Windows may ask for permission. If you remove them from the panel later, they return to your own desktop.\n\nMove them? With No they stay there, and you can still open them from the panel.";
const STAYS: &str = "These items stay on the desktop. The panel only refers to them:";
const NOT_RETURNED: &str =
    "These items could not return to the desktop. The program tries again at the next start:";
const RETURNED: &str = "Items back on the desktop: {count}";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn texts_are_translated() {
        let directory = std::env::temp_dir().join(crate::model::new_id());
        for code in ["de", "lv"] {
            crate::locale::configure(code, &directory);
            for source in [
                SHARED_DESKTOP,
                STAYS,
                NOT_RETURNED,
                RETURNED,
                "Put back on the desktop",
                "Windows did not allow it.",
            ] {
                assert_ne!(crate::locale::text(source), source, "{code}");
            }
            assert!(crate::locale::text(SHARED_DESKTOP).contains("{names}"));
        }
        crate::locale::configure("en", &directory);
    }
    #[test]
    fn long_selections_are_shortened() {
        let all: Vec<_> = (0..20).map(|n| n.to_string().into()).collect();
        assert_eq!(names(&all).lines().count(), 9);
        assert_eq!(names(&all[..2]), "0\n1");
    }
}
