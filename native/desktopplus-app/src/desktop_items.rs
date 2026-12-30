//! Items that left the desktop because they were dragged into a pinned list. The
//! list alone would only refer to them. An item that no list shows any more
//! returns to the desktop, so nothing stays hidden.
use crate::{
    model::{Panel, Settings, Tab},
    shell, sort,
};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};
use windows_sys::Win32::{
    Storage::FileSystem::{MOVEFILE_COPY_ALLOWED, MoveFileExW},
    UI::Shell::FOLDERID_PublicDesktop,
};

/// Lies beside the sorted files. Restore points of earlier versions cover it, too.
const FOLDER: &str = ".DesktopItems";

pub struct Moved {
    pub from: PathBuf,
    /// The new place, or why the item stays.
    pub to: Result<PathBuf, String>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Desktop {
    Own,
    /// Shown to all users. Changing it needs the permission of an administrator.
    Shared,
}

/// The desktop that shows this item.
pub fn desktop_of(path: &Path) -> Option<Desktop> {
    let parent = path.parent()?;
    if same(parent, &shell::desktop()) {
        Some(Desktop::Own)
    } else if shell::known_folder(&FOLDERID_PublicDesktop)
        .is_some_and(|shared| same(parent, &shared))
    {
        Some(Desktop::Shared)
    } else {
        None
    }
}
fn key(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}
pub fn same(left: &Path, right: &Path) -> bool {
    key(left) == key(right)
}

fn folders(settings: &Settings) -> Vec<PathBuf> {
    settings
        .storages()
        .iter()
        .map(|storage| storage.join(FOLDER))
        .collect()
}
/// Where the next items go.
pub fn folder(settings: &Settings) -> PathBuf {
    folders(settings).remove(0)
}
pub fn is_kept(settings: &Settings, path: &Path) -> bool {
    path.parent()
        .is_some_and(|parent| folders(settings).iter().any(|folder| same(folder, parent)))
}
fn lists(panels: &[Panel]) -> impl Iterator<Item = &Tab> {
    panels
        .iter()
        .flat_map(|panel| panel.tabs.as_deref().unwrap_or_default())
        .filter(|tab| tab.pinned())
}
/// The kept items that the current panels show.
pub fn listed(settings: &Settings) -> HashSet<PathBuf> {
    kept_in(settings, &settings.windows)
}
/// The kept items of the saved layouts. They stay where they are while another
/// layout is shown, so that switching does not fill the desktop.
pub fn in_layouts(settings: &Settings) -> HashSet<PathBuf> {
    settings
        .layouts
        .iter()
        .flat_map(|layout| kept_in(settings, &layout.panels))
        .collect()
}
fn kept_in(settings: &Settings, panels: &[Panel]) -> HashSet<PathBuf> {
    let folders = folders(settings);
    lists(panels)
        .flat_map(|tab| &tab.pinned_items)
        .map(PathBuf::from)
        .filter(|path| {
            path.parent()
                .is_some_and(|parent| folders.iter().any(|folder| same(folder, parent)))
        })
        .collect()
}
/// The items of `before` that no panel shows any more.
pub fn dropped(before: &HashSet<PathBuf>, now: &HashSet<PathBuf>) -> Vec<PathBuf> {
    let now: HashSet<_> = now.iter().map(|path| key(path)).collect();
    let mut dropped: Vec<_> = before
        .iter()
        .filter(|path| !now.contains(&key(path)))
        .cloned()
        .collect();
    dropped.sort();
    dropped
}
fn stored(settings: &Settings) -> HashSet<PathBuf> {
    folders(settings)
        .iter()
        .filter_map(|folder| fs::read_dir(folder).ok())
        .flatten()
        .flatten()
        .filter(|entry| {
            !matches!(
                entry.file_name().to_string_lossy().to_lowercase().as_str(),
                "desktop.ini" | "thumbs.db"
            )
        })
        .map(|entry| entry.path())
        .collect()
}
/// Kept items without a list, for example because the program ended before the
/// settings were saved or an earlier version removed the entry.
pub fn unlisted(settings: &Settings) -> Vec<PathBuf> {
    let mut used = listed(settings);
    used.extend(in_layouts(settings));
    dropped(&stored(settings), &used)
}

/// Lets every list and layout follow moved items, without adding entries twice.
pub fn relink(settings: &mut Settings, moves: &[(PathBuf, PathBuf)]) {
    if moves.is_empty() {
        return;
    }
    let layouts = settings
        .layouts
        .iter_mut()
        .flat_map(|layout| &mut layout.panels);
    for panel in settings.windows.iter_mut().chain(layouts) {
        for tab in panel.tabs.iter_mut().flatten().filter(|tab| tab.pinned()) {
            let mut changed = false;
            for item in &mut tab.pinned_items {
                if let Some((_, to)) = moves.iter().find(|(from, _)| same(from, Path::new(item))) {
                    *item = to.to_string_lossy().into_owned();
                    changed = true;
                }
            }
            if changed {
                let mut seen = HashSet::new();
                tab.pinned_items
                    .retain(|item| seen.insert(item.to_lowercase()));
            }
        }
        panel.synchronize();
    }
}

fn move_to(from: &Path, folder: &Path) -> Result<PathBuf, String> {
    let name = from.file_name().ok_or("Enter a valid filename.")?;
    let to = sort::unique(folder, name, &mut HashSet::new());
    // No replacement flag: whatever appears there meanwhile is never overwritten.
    if unsafe {
        MoveFileExW(
            shell::wide(from).as_ptr(),
            shell::wide(&to).as_ptr(),
            MOVEFILE_COPY_ALLOWED,
        )
    } == 0
    {
        Err(shell::error_text())
    } else {
        Ok(to)
    }
}
/// Copies belong to the user, unlike moved shortcuts of an administrator. An
/// original goes only after its copy exists, and a copy if its original stays.
/// `remove` gets all of them at once, so that Windows asks only once.
fn take_shared(
    items: &[PathBuf],
    folder: &Path,
    remove: &dyn Fn(&[PathBuf]) -> Result<(), String>,
) -> Vec<Result<PathBuf, String>> {
    let copies: Vec<_> = items
        .iter()
        .map(|from| {
            let name = from.file_name().ok_or("Enter a valid filename.")?;
            let to = sort::unique(folder, name, &mut HashSet::new());
            fs::copy(from, &to).map_err(|error| error.to_string())?;
            Ok(to)
        })
        .collect();
    let ready: Vec<_> = items
        .iter()
        .zip(&copies)
        .filter(|(_, copy)| copy.is_ok())
        .map(|(from, _)| from.clone())
        .collect();
    if ready.is_empty() {
        return copies;
    }
    let removed = remove(&ready);
    items
        .iter()
        .zip(copies)
        .map(|(from, copy)| {
            let to = copy?;
            if from.symlink_metadata().is_err() {
                return Ok(to);
            }
            let _ = fs::remove_file(&to);
            Err(removed
                .clone()
                .err()
                .unwrap_or_else(|| crate::locale::text("Windows did not allow it.")))
        })
        .collect()
}
/// Moves items from the desktop to `folder` and keeps their order. `remove` deletes
/// files and asks for the permission that the desktop of all users needs.
pub fn collect(
    items: Vec<(PathBuf, Desktop)>,
    folder: &Path,
    remove: &dyn Fn(&[PathBuf]) -> Result<(), String>,
) -> Vec<Moved> {
    if let Err(error) = fs::create_dir_all(folder) {
        return items
            .into_iter()
            .map(|(from, _)| Moved {
                from,
                to: Err(error.to_string()),
            })
            .collect();
    }
    let shared: Vec<_> = items
        .iter()
        .filter(|(_, desktop)| *desktop == Desktop::Shared)
        .map(|(path, _)| path.clone())
        .collect();
    let mut taken = take_shared(&shared, folder, remove).into_iter();
    items
        .into_iter()
        .map(|(from, desktop)| Moved {
            to: match desktop {
                Desktop::Own => move_to(&from, folder),
                Desktop::Shared => taken.next().expect("one result for every shared item"),
            },
            from,
        })
        .collect()
}
/// Items that are gone already, for example dragged away, are left out.
pub fn give_back(items: Vec<PathBuf>, desktop: &Path) -> Vec<Moved> {
    items
        .into_iter()
        .filter(|from| from.symlink_metadata().is_ok())
        .map(|from| Moved {
            to: move_to(&from, desktop),
            from,
        })
        .collect()
}
pub fn succeeded(moved: &[Moved]) -> Vec<(PathBuf, PathBuf)> {
    moved
        .iter()
        .filter_map(|item| Some((item.from.clone(), item.to.as_ref().ok()?.clone())))
        .collect()
}
/// One line for every item that stays where it is.
pub fn failures(moved: &[Moved]) -> String {
    moved
        .iter()
        .filter_map(|item| {
            let error = item.to.as_ref().err()?;
            Some(format!("{}: {error}", item.from.display()))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Returns everything before the program is removed. False if something stays.
pub fn give_back_all(settings: &mut Settings, desktop: &Path) -> (usize, bool) {
    let moved = give_back(stored(settings).into_iter().collect(), desktop);
    let done = succeeded(&moved);
    relink(settings, &done);
    for folder in folders(settings) {
        // Only succeeds if it is empty.
        let _ = fs::remove_dir(folder);
    }
    (done.len(), done.len() == moved.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Layout;

    struct Fixture {
        root: PathBuf,
        settings: Settings,
    }
    impl Fixture {
        fn new() -> Self {
            let root = std::env::temp_dir().join(crate::model::new_id());
            fs::create_dir_all(root.join("Desktop")).unwrap();
            let mut settings = Settings::default();
            settings.use_storage(&root.join("Storage"));
            Self { root, settings }
        }
        fn desktop(&self) -> PathBuf {
            self.root.join("Desktop")
        }
        fn file(&self, name: &str, contents: &str) -> PathBuf {
            let path = self.desktop().join(name);
            fs::write(&path, contents).unwrap();
            path
        }
        fn collect(&self, items: &[(&Path, Desktop)], remove: bool) -> Vec<Moved> {
            collect(
                items
                    .iter()
                    .map(|(path, d)| (path.to_path_buf(), *d))
                    .collect(),
                &folder(&self.settings),
                &|paths| {
                    if remove {
                        paths
                            .iter()
                            .try_for_each(fs::remove_file)
                            .map_err(|error| error.to_string())
                    } else {
                        Err("cancelled".into())
                    }
                },
            )
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
    fn list(items: &[&Path]) -> Panel {
        let mut panel = Panel {
            panel_type: "List".into(),
            pinned_items: items
                .iter()
                .map(|path| path.to_string_lossy().into_owned())
                .collect(),
            ..Panel::default()
        };
        panel.normalize();
        panel
    }
    fn items(panel: &Panel) -> Vec<PathBuf> {
        panel
            .active()
            .pinned_items
            .iter()
            .map(PathBuf::from)
            .collect()
    }

    #[test]
    fn items_leave_the_desktop_and_return_without_overwriting_anything() {
        let mut fixture = Fixture::new();
        let shortcut = fixture.file("App.lnk", "one");
        let directory = fixture.desktop().join("Ordner");
        fs::create_dir(&directory).unwrap();
        fs::write(directory.join("in.txt"), "inside").unwrap();
        let moved = fixture.collect(
            &[(&shortcut, Desktop::Own), (&directory, Desktop::Own)],
            true,
        );
        assert_eq!(failures(&moved), "");
        assert_eq!(fs::read_dir(fixture.desktop()).unwrap().count(), 0);
        let kept = succeeded(&moved);
        // The same name again gets a number.
        let second = fixture.file("App.lnk", "two");
        let again = succeeded(&fixture.collect(&[(&second, Desktop::Own)], true));
        assert!(again[0].1.ends_with("App (1).lnk"));
        assert!(is_kept(&fixture.settings, &again[0].1));
        assert!(!is_kept(&fixture.settings, &shortcut));

        fixture.settings.windows = vec![list(&[&kept[0].1])];
        let mut unlisted = unlisted(&fixture.settings);
        unlisted.sort();
        let mut expected = vec![kept[1].1.clone(), again[0].1.clone()];
        expected.sort();
        assert_eq!(unlisted, expected);

        fixture.file("App (1).lnk", "new occupant");
        let returned = give_back(unlisted, &fixture.desktop());
        assert_eq!(failures(&returned), "");
        let read = |name: &str| fs::read_to_string(fixture.desktop().join(name)).unwrap();
        assert_eq!(read("App (1).lnk"), "new occupant");
        assert_eq!(read("App (1) (1).lnk"), "two");
        assert_eq!(read("Ordner/in.txt"), "inside");
        assert_eq!(fs::read_to_string(&kept[0].1).unwrap(), "one");
        // Gone already: nothing to do and no error.
        assert!(give_back(vec![kept[1].1.clone()], &fixture.desktop()).is_empty());
    }
    #[test]
    fn a_shared_item_stays_without_permission_and_leaves_no_copy() {
        let fixture = Fixture::new();
        let shared = fixture.file("Browser.lnk", "shared");
        let moved = fixture.collect(&[(&shared, Desktop::Shared)], false);
        assert_eq!(moved[0].to, Err("cancelled".into()));
        assert_eq!(fs::read_to_string(&shared).unwrap(), "shared");
        assert_eq!(fs::read_dir(folder(&fixture.settings)).unwrap().count(), 0);
        let moved = fixture.collect(&[(&shared, Desktop::Shared)], true);
        assert!(!shared.exists());
        assert_eq!(
            fs::read_to_string(moved[0].to.as_ref().unwrap()).unwrap(),
            "shared"
        );
    }
    #[test]
    fn windows_is_asked_once_for_all_shared_items() {
        let fixture = Fixture::new();
        let items: Vec<_> = ["A.lnk", "B.lnk", "C.lnk"]
            .map(|name| fixture.file(name, name))
            .into();
        let calls = std::cell::Cell::new(0);
        let desktops = [Desktop::Shared, Desktop::Own, Desktop::Shared];
        // Windows deletes the first one and refuses the other one.
        let moved = collect(
            items.iter().cloned().zip(desktops).collect(),
            &folder(&fixture.settings),
            &|paths| {
                calls.set(calls.get() + 1);
                assert_eq!(paths, [items[0].clone(), items[2].clone()]);
                fs::remove_file(&paths[0]).unwrap();
                Err("cancelled".into())
            },
        );
        assert_eq!(calls.get(), 1);
        for (item, name) in moved.iter().zip(["A.lnk", "B.lnk"]) {
            assert_eq!(fs::read_to_string(item.to.as_ref().unwrap()).unwrap(), name);
        }
        assert_eq!(moved[2].to, Err("cancelled".into()));
        assert!(items[2].exists() && !items[0].exists() && !items[1].exists());
        assert_eq!(fs::read_dir(folder(&fixture.settings)).unwrap().count(), 2);
    }
    #[test]
    fn an_item_in_use_stays_and_is_reported() {
        use std::os::windows::fs::OpenOptionsExt;
        let fixture = Fixture::new();
        let path = fixture.file("offen.txt", "open");
        let open = fs::File::options()
            .read(true)
            .share_mode(windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ)
            .open(&path)
            .unwrap();
        let moved = fixture.collect(&[(&path, Desktop::Own)], true);
        drop(open);
        assert!(failures(&moved).contains("offen.txt"));
        assert!(path.exists());
    }
    #[test]
    fn lists_and_layouts_follow_without_duplicates() {
        let mut settings = Settings::default();
        let (from, to, other) = (
            Path::new("C:\\Desktop\\App.lnk"),
            Path::new("C:\\Kept\\App.lnk"),
            Path::new("C:\\Other.txt"),
        );
        settings.windows = vec![list(&[Path::new("c:\\desktop\\APP.lnk"), other, to])];
        settings.layouts = vec![Layout {
            panels: vec![list(&[from])],
            ..Layout::default()
        }];
        relink(&mut settings, &[(from.into(), to.into())]);
        assert_eq!(items(&settings.windows[0]), [to, other]);
        assert_eq!(items(&settings.layouts[0].panels[0]), [to]);
        assert_eq!(settings.windows[0].pinned_items.len(), 2);
    }
    #[test]
    fn only_items_that_no_panel_shows_are_dropped() {
        let mut settings = Settings::default();
        let kept = |name: &str| folder(&Settings::default()).join(name);
        let (one, two) = (kept("Eins.lnk"), kept("Zwei.lnk"));
        settings.windows = vec![list(&[&one, &two]), list(&[&two, Path::new("C:\\a.txt")])];
        let before = listed(&settings);
        assert_eq!(before.len(), 2);
        // Another panel still shows the second one.
        settings.windows.remove(0);
        assert_eq!(dropped(&before, &listed(&settings)), [one]);
        // The items stay known after another storage location was chosen.
        settings.use_storage(Path::new("D:\\Cloud\\DesktopPlus"));
        assert!(is_kept(&settings, &two));
    }
    #[test]
    fn removing_the_program_returns_everything_and_lists_refer_to_it() {
        let mut fixture = Fixture::new();
        let path = fixture.file("App.lnk", "one");
        let kept = succeeded(&fixture.collect(&[(&path, Desktop::Own)], true));
        fixture.settings.windows = vec![list(&[&kept[0].1])];
        let desktop = fixture.desktop();
        // The standard folder of this computer may hold items as well.
        fixture.settings.sort_storage.truncate(1);
        let (count, complete) = give_back_all(&mut fixture.settings, &desktop);
        assert!(complete && count >= 1);
        assert_eq!(fs::read_to_string(&path).unwrap(), "one");
        assert_eq!(items(&fixture.settings.windows[0]), [path]);
        assert!(!folder(&fixture.settings).exists());
    }
}
