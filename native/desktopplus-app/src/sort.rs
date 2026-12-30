use crate::{
    backup,
    model::{Settings, SortRule},
    shell,
};
use std::{
    collections::{HashMap, HashSet},
    ffi::OsString,
    fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};

pub struct Report {
    pub moved: usize,
    pub duplicates: usize,
    pub errors: Vec<String>,
    pub targets: HashMap<String, PathBuf>,
    pub remaps: Vec<(PathBuf, PathBuf)>,
}
struct Planned {
    movement: backup::Move,
    target: String,
    canonical: Option<PathBuf>,
}

pub fn run(
    settings: &Settings,
    roots: &[PathBuf],
    backups: &Path,
    waiting: &HashSet<OsString>,
) -> Result<Report, String> {
    let storages = settings.storages();
    let storage = &storages[0];
    let mut report = Report {
        moved: 0,
        duplicates: 0,
        errors: Vec::new(),
        targets: HashMap::new(),
        remaps: Vec::new(),
    };
    let rules: Vec<_> = settings
        .desktop_auto_sort
        .rules
        .iter()
        .filter(|rule| rule.enabled)
        .collect();
    let mut destinations = HashMap::new();
    for panel in &settings.windows {
        for tab in panel.tabs.as_deref().unwrap_or_default() {
            if !tab.pinned() && !tab.folder_path.is_empty() {
                destinations.insert(tab.tab_name.to_lowercase(), PathBuf::from(&tab.folder_path));
            }
        }
        // A tab named like the panel is meant even if another one is open.
        let named = panel
            .tabs
            .as_deref()
            .unwrap_or_default()
            .iter()
            .any(|tab| !tab.pinned() && tab.tab_name.eq_ignore_ascii_case(&panel.panel_title));
        if let Some(tab) = panel
            .tabs
            .as_ref()
            .filter(|_| !named)
            .and_then(|tabs| tabs.get(panel.active_tab_index))
        {
            if !tab.pinned() && !tab.folder_path.is_empty() {
                destinations.insert(
                    panel.panel_title.to_lowercase(),
                    PathBuf::from(&tab.folder_path),
                );
            }
        }
    }
    let shown = shown_folders(settings);
    let mut plan = Vec::new();
    let mut reserved = HashSet::new();
    let mut links: HashMap<PathBuf, HashMap<String, PathBuf>> = HashMap::new();
    for rule in &rules {
        let name = rule.target_panel_name.trim();
        if name.is_empty() {
            continue;
        }
        let folder = destinations
            .get(&name.to_lowercase())
            .cloned()
            .unwrap_or_else(|| storage.join(sanitize(name)));
        if roots
            .iter()
            .any(|root| folder == *root || root.starts_with(&folder))
        {
            return Err("A sort target cannot contain the source desktop.".into());
        }
        report.targets.insert(name.to_owned(), folder.clone());
        if links.contains_key(&folder) {
            continue;
        }
        let mut map = HashMap::new();
        if let Ok(entries) = fs::read_dir(&folder) {
            let mut entries: Vec<_> = entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .collect();
            entries.sort();
            for path in entries {
                if let Some(key) = shortcut_key(&path) {
                    if let Some(canonical) = map.get(&key).cloned() {
                        let destination = unique(
                            &storage.join(".DuplicateShortcuts").join(sanitize(name)),
                            path.file_name().unwrap_or_default(),
                            &mut reserved,
                        );
                        plan.push(Planned {
                            movement: backup::Move {
                                identity: backup::identity(&path),
                                from: path,
                                to: destination,
                            },
                            target: name.into(),
                            canonical: Some(canonical),
                        });
                    } else {
                        map.insert(key, path);
                    }
                }
            }
        }
        links.insert(folder, map);
    }
    for root in roots {
        let entries = match fs::read_dir(root) {
            Ok(entries) => entries,
            Err(error) => {
                report.errors.push(format!("{}: {error}", root.display()));
                continue;
            }
        };
        let entries: Vec<_> = entries.filter_map(Result::ok).collect();
        let downloading = entries.iter().any(|entry| {
            Path::new(&entry.file_name())
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("part"))
        });
        for entry in entries {
            let path = entry.path();
            let name = entry.file_name();
            if waiting.contains(&name) {
                continue;
            }
            if matches!(
                name.to_string_lossy().to_ascii_lowercase().as_str(),
                "desktop.ini" | "thumbs.db" | "desktopplus organized"
            ) {
                continue;
            }
            let metadata = match entry.metadata() {
                Ok(meta) => meta,
                Err(error) => {
                    report.errors.push(error.to_string());
                    continue;
                }
            };
            if metadata.is_dir() && metadata.file_attributes() & (4 | 0x400) != 0 {
                continue;
            }
            // Hidden files belong to other programs, like the marker of an open
            // Word document. Firefox reserves the final name of a download with an
            // empty file while the contents arrive in a .part file.
            if metadata.is_file()
                && (metadata.file_attributes() & (2 | 4) != 0 || downloading && metadata.len() == 0)
            {
                continue;
            }
            let Some(rule) = resolve(&rules, &path, metadata.is_dir()) else {
                continue;
            };
            if shell::switches_layout(&path) {
                continue;
            }
            let target = rule.target_panel_name.trim();
            let Some(folder) = report.targets.get(target) else {
                continue;
            };
            if report
                .targets
                .values()
                .chain(&shown)
                .any(|folder| contains(&path, folder))
            {
                continue;
            }
            let key = shortcut_key(&path);
            let canonical = key
                .as_ref()
                .and_then(|key| links.get(folder).and_then(|map| map.get(key)))
                .cloned();
            let destination = if canonical.is_some() {
                unique(
                    &storage.join(".DuplicateShortcuts").join(sanitize(target)),
                    &name,
                    &mut reserved,
                )
            } else {
                unique(folder, &name, &mut reserved)
            };
            if canonical.is_none() {
                if let Some(key) = key {
                    links
                        .entry(folder.clone())
                        .or_default()
                        .insert(key, destination.clone());
                }
            }
            plan.push(Planned {
                movement: backup::Move {
                    identity: backup::identity(&path),
                    from: path,
                    to: destination,
                },
                target: target.into(),
                canonical,
            });
        }
    }
    if plan.is_empty() {
        return Ok(report);
    }
    let archive_path = backup::create_with_references(
        backups,
        settings,
        backup::BEFORE_SORT,
        plan.iter().map(|item| item.movement.clone()).collect(),
        None,
        backup::capture(roots, &storages),
    )?;
    let mut archive = backup::read(&archive_path)?;
    for (number, item) in plan.into_iter().enumerate() {
        let movement = item.movement;
        if movement.identity.is_none() || backup::identity(&movement.from) != movement.identity {
            report.errors.push(format!(
                "File changed or cannot be identified: {}",
                movement.from.display()
            ));
            continue;
        }
        if let Some(canonical) = &item.canonical {
            if shortcut_key(canonical).is_none()
                || shortcut_key(canonical) != shortcut_key(&movement.from)
            {
                report
                    .errors
                    .push(format!("Shortcut changed: {}", movement.from.display()));
                continue;
            }
        }
        if let Some(parent) = movement.to.parent() {
            if let Err(error) = fs::create_dir_all(parent) {
                report.errors.push(error.to_string());
                continue;
            }
        }
        // No replacement flag: a file arriving since planning is never overwritten.
        if unsafe {
            windows_sys::Win32::Storage::FileSystem::MoveFileExW(
                shell::wide(&movement.from).as_ptr(),
                shell::wide(&movement.to).as_ptr(),
                windows_sys::Win32::Storage::FileSystem::MOVEFILE_COPY_ALLOWED,
            )
        } == 0
        {
            report.errors.push(format!(
                "{}: {}",
                movement.from.display(),
                shell::error_text()
            ));
            continue;
        }
        if item.canonical.is_some() {
            report.duplicates += 1;
        } else {
            report.moved += 1;
        }
        let new_identity = backup::identity(&movement.to);
        if new_identity != movement.identity {
            archive.moves[number].identity = new_identity.clone();
            if let Some(new_identity) = new_identity {
                for reference in &mut archive.references {
                    if Some(&reference.identity) == movement.identity.as_ref() {
                        reference.identity = new_identity.clone();
                    }
                }
            }
            if let Err(error) = backup::save(&archive_path, &archive) {
                report.errors.push(format!(
                    "Cannot update restore point after moving {}: {error}",
                    movement.to.display()
                ));
                break;
            }
        }
        report
            .remaps
            .push((movement.from, item.canonical.unwrap_or(movement.to)));
        let _ = item.target;
    }
    if report.moved + report.duplicates == 0 {
        // Nothing to undo. A file that is always in use must not fill the history.
        let _ = fs::remove_file(&archive_path);
    }
    Ok(report)
}
/// A panel would lose its folder if one of these moved.
pub fn shown_folders(settings: &Settings) -> Vec<PathBuf> {
    settings
        .windows
        .iter()
        .flat_map(|panel| panel.tabs.as_deref().unwrap_or_default())
        .filter(|tab| !tab.pinned())
        .flat_map(|tab| [&tab.folder_path, &tab.default_folder_path])
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .chain(settings.storages())
        .collect()
}
/// Resolve a sample name using exactly the same enabled rules as a real sort.
pub fn matching_rule<'a>(
    rules: &'a [SortRule],
    path: &Path,
    directory: bool,
) -> Option<&'a SortRule> {
    resolve(
        &rules.iter().filter(|rule| rule.enabled).collect::<Vec<_>>(),
        path,
        directory,
    )
}

/// Files that a browser or Office is still writing. Only a rule that names the
/// extension moves them, the rule for everything else does not.
const UNFINISHED: [&str; 5] = [".crdownload", ".opdownload", ".part", ".partial", ".tmp"];

fn resolve<'a>(rules: &[&'a SortRule], path: &Path, directory: bool) -> Option<&'a SortRule> {
    if directory {
        return rules.iter().find(|rule| rule.match_folders).copied();
    }
    let extension = path
        .extension()
        .map(|ext| format!(".{}", ext.to_string_lossy()))
        .unwrap_or_default();
    let matches = |rule: &&SortRule| {
        !rule.match_folders
            && !rule.catch_all
            && rule
                .extensions
                .iter()
                .any(|ext| ext.eq_ignore_ascii_case(&extension))
    };
    rules
        .iter()
        .filter(|rule| !rule.is_built_in)
        .find(|rule| matches(rule))
        .copied()
        .or_else(|| {
            rules
                .iter()
                .filter(|rule| rule.is_built_in)
                .find(|rule| matches(rule))
                .copied()
        })
        .or_else(|| {
            rules
                .iter()
                .find(|rule| rule.catch_all && !UNFINISHED.contains(&&*extension.to_lowercase()))
                .copied()
        })
}
/// Whether a folder is `parent` or lies inside it, in any spelling.
pub fn contains(parent: &Path, folder: &Path) -> bool {
    let mut folder = folder.components();
    parent.components().all(|part| {
        folder.next().is_some_and(|other| {
            part.as_os_str().to_string_lossy().to_lowercase()
                == other.as_os_str().to_string_lossy().to_lowercase()
        })
    })
}
/// Windows reserves these names, also with an extension.
fn is_device(name: &str) -> bool {
    let name = name.split('.').next().unwrap_or_default().trim_end();
    let name = name.to_ascii_uppercase();
    matches!(name.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || name
            .strip_prefix("COM")
            .or_else(|| name.strip_prefix("LPT"))
            .is_some_and(|number| matches!(number.as_bytes(), [b'1'..=b'9']))
}
pub fn sanitize(name: &str) -> String {
    let value: String = name
        .chars()
        .map(|ch| {
            if ch.is_control() || "<>:\"/\\|?*".contains(ch) {
                '_'
            } else {
                ch
            }
        })
        .collect();
    let value = value.trim().trim_end_matches('.');
    if value.is_empty() || is_device(value) {
        "Sorted".into()
    } else {
        value.into()
    }
}
pub fn unique(folder: &Path, name: &std::ffi::OsStr, reserved: &mut HashSet<String>) -> PathBuf {
    let original = Path::new(name);
    let stem = original.file_stem().unwrap_or(name).to_string_lossy();
    let extension = original
        .extension()
        .map(|ext| format!(".{}", ext.to_string_lossy()))
        .unwrap_or_default();
    for number in 0u64.. {
        let candidate = if number == 0 {
            folder.join(name)
        } else {
            folder.join(format!("{stem} ({number}){extension}"))
        };
        if !candidate.exists() && reserved.insert(candidate.to_string_lossy().to_lowercase()) {
            return candidate;
        }
    }
    unreachable!()
}

fn shortcut_key(path: &Path) -> Option<String> {
    let extension = path.extension()?.to_string_lossy().to_ascii_lowercase();
    if extension == "url" {
        let text = fs::read_to_string(path).ok()?;
        let mut fields: Vec<_> = text
            .lines()
            .filter_map(|line| line.split_once('='))
            .filter(|(key, _)| {
                matches!(
                    key.trim().to_ascii_lowercase().as_str(),
                    "url" | "iconfile" | "iconindex" | "hotkey"
                )
            })
            .map(|(key, value)| (key.trim().to_ascii_lowercase(), value.trim().to_owned()))
            .collect();
        if !fields.iter().any(|(key, _)| key == "url") {
            return None;
        }
        fields.sort();
        return serde_json::to_string(&fields).ok();
    }
    if extension != "lnk" {
        return None;
    }
    use windows::{
        Win32::{System::Com::*, UI::Shell::*},
        core::{Interface, PCWSTR},
    };
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = link.cast().ok()?;
        file.Load(PCWSTR(shell::wide(path).as_ptr()), STGM_READ)
            .ok()?;
        let mut target = vec![0u16; 32768];
        let mut arguments = vec![0u16; 32768];
        let mut directory = vec![0u16; 32768];
        let mut icon = vec![0u16; 32768];
        let mut icon_index = 0;
        link.GetPath(&mut target, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32)
            .ok()?;
        link.GetArguments(&mut arguments).ok()?;
        link.GetWorkingDirectory(&mut directory).ok()?;
        link.GetIconLocation(&mut icon, &mut icon_index).ok()?;
        let take = |value: &[u16]| {
            String::from_utf16_lossy(
                &value[..value.iter().position(|ch| *ch == 0).unwrap_or(value.len())],
            )
        };
        let target = take(&target);
        if target.is_empty() {
            return None;
        }
        serde_json::to_string(&(
            target.to_lowercase(),
            take(&arguments),
            take(&directory).to_lowercase(),
            take(&icon).to_lowercase(),
            icon_index,
            link.GetHotkey().ok()?,
            link.GetShowCmd().ok()?.0,
        ))
        .ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_shortcuts_are_recoverable_and_target_folders_are_not_sorted() {
        let root = std::env::temp_dir().join(crate::model::new_id());
        let desktop = root.join("desktop");
        let storage = root.join("storage");
        let backups = root.join("backups");
        fs::create_dir_all(desktop.join("Images")).unwrap();
        for name in ["one.url", "two.url"] {
            fs::write(
                desktop.join(name),
                "[InternetShortcut]\nURL=https://example.com/\n",
            )
            .unwrap();
        }
        let mut settings = Settings::default();
        settings.normalize();
        settings.use_storage(&storage);
        settings
            .windows
            .push(crate::model::Panel::folder(&desktop.join("Images")));
        let report = run(
            &settings,
            std::slice::from_ref(&desktop),
            &backups,
            &HashSet::new(),
        )
        .unwrap();
        assert_eq!(report.moved, 1);
        assert_eq!(report.duplicates, 1);
        assert!(desktop.join("Images").is_dir());
        assert!(report.errors.is_empty());
        let archive = backup::read(&backup::list(&backups).unwrap()[0]).unwrap();
        assert!(backup::restore_moves(&archive.moves).is_empty());
        assert!(desktop.join("one.url").is_file());
        assert!(desktop.join("two.url").is_file());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn custom_extensions_win_and_folders_do_not_fall_into_catch_all() {
        let mut rules = crate::model::default_rules();
        rules.push(SortRule {
            extensions: vec![".PDF".into()],
            target_panel_name: "Custom".into(),
            ..SortRule::default()
        });
        let active: Vec<_> = rules.iter().collect();
        assert_eq!(
            resolve(&active, Path::new("report.pdf"), false)
                .unwrap()
                .target_panel_name,
            "Custom"
        );
        assert!(
            resolve(&active, Path::new("folder.pdf"), true)
                .unwrap()
                .match_folders
        );
    }
    #[test]
    fn preview_uses_enabled_rules_and_the_same_priority_as_sorting() {
        let mut rules = crate::model::default_rules();
        rules.push(SortRule {
            extensions: vec![".pdf".into()],
            target_panel_name: "Custom PDFs".into(),
            ..SortRule::default()
        });
        rules.push(SortRule {
            extensions: vec![".pdf".into()],
            target_panel_name: "Later PDFs".into(),
            ..SortRule::default()
        });
        assert_eq!(
            matching_rule(&rules, Path::new("REPORT.PDF"), false)
                .unwrap()
                .target_panel_name,
            "Custom PDFs"
        );
        rules[10].enabled = false;
        assert_eq!(
            matching_rule(&rules, Path::new("report.pdf"), false)
                .unwrap()
                .target_panel_name,
            "Later PDFs"
        );
        rules[11].enabled = false;
        assert_eq!(
            matching_rule(&rules, Path::new("report.pdf"), false)
                .unwrap()
                .target_panel_name,
            "Documents"
        );
        assert!(
            matching_rule(&rules, Path::new("report.unknown"), false)
                .unwrap()
                .catch_all
        );
        rules[0].enabled = false;
        assert!(matching_rule(&rules, Path::new("folder.pdf"), true).is_none());
        for rule in &mut rules {
            rule.enabled = false;
        }
        assert!(matching_rule(&rules, Path::new("report.pdf"), false).is_none());
        assert!(matching_rule(&[], Path::new("report.pdf"), false).is_none());
    }
    #[test]
    fn sort_creates_restore_point_and_never_overwrites_collisions() {
        let root = std::env::temp_dir().join(crate::model::new_id());
        let desktop = root.join("desktop");
        let storage = root.join("storage");
        let backups = root.join("backups");
        fs::create_dir_all(&desktop).unwrap();
        fs::create_dir_all(storage.join("Documents")).unwrap();
        fs::write(desktop.join("report.pdf"), "new").unwrap();
        fs::write(storage.join("Documents/report.pdf"), "existing").unwrap();
        let mut settings = Settings::default();
        settings.normalize();
        settings.use_storage(&storage);
        let report = run(
            &settings,
            std::slice::from_ref(&desktop),
            &backups,
            &HashSet::new(),
        )
        .unwrap();
        assert_eq!(report.moved, 1);
        assert_eq!(
            fs::read_to_string(storage.join("Documents/report.pdf")).unwrap(),
            "existing"
        );
        let backup = backup::read(&backup::list(&backups).unwrap()[0]).unwrap();
        assert!(backup::restore_moves(&backup.moves).is_empty());
        assert_eq!(
            fs::read_to_string(desktop.join("report.pdf")).unwrap(),
            "new"
        );
        fs::remove_dir_all(root).unwrap();
    }
    struct Desk {
        root: PathBuf,
        desktop: PathBuf,
        settings: Settings,
    }
    impl Desk {
        fn new() -> Self {
            let root = std::env::temp_dir().join(crate::model::new_id());
            let desktop = root.join("Desktop");
            fs::create_dir_all(&desktop).unwrap();
            let mut settings = Settings::default();
            settings.normalize();
            settings.use_storage(&root.join("storage"));
            Self {
                root,
                desktop,
                settings,
            }
        }
        fn sort(&self) -> Report {
            self.sort_except(&[])
        }
        fn sort_except(&self, waiting: &[&str]) -> Report {
            run(
                &self.settings,
                std::slice::from_ref(&self.desktop),
                &self.root.join("backups"),
                &waiting.iter().map(OsString::from).collect(),
            )
            .unwrap()
        }
    }
    impl Drop for Desk {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
    #[test]
    fn another_storage_location_moves_nothing_and_keeps_everything_restorable() {
        let mut desk = Desk::new();
        let first = desk.root.join("storage/Documents");
        let second = desk.root.join("OneDrive/DesktopPlus/Documents");
        fs::write(desk.desktop.join("a.pdf"), "a").unwrap();
        desk.sort();
        let mut panel = crate::model::Panel::folder(&first);
        panel.normalize();
        desk.settings.windows.push(panel);

        let shown = desk
            .settings
            .use_storage(&desk.root.join("OneDrive/DesktopPlus"));
        assert_eq!(shown, std::slice::from_ref(&second));
        assert_eq!(fs::read_to_string(first.join("a.pdf")).unwrap(), "a");
        let tabs = desk.settings.windows[0].tabs.clone().unwrap();
        assert_eq!(tabs.len(), 2);
        assert_eq!(Path::new(&tabs[0].folder_path), second);
        assert_eq!(Path::new(&tabs[1].folder_path), first);
        assert_eq!(desk.settings.windows[0].panel_title, "Documents");

        // New files go to the new place even while the old tab is open.
        desk.settings.windows[0].active_tab_index = 1;
        fs::write(desk.desktop.join("b.pdf"), "b").unwrap();
        assert_eq!(desk.sort().moved, 1);
        assert_eq!(fs::read_to_string(second.join("b.pdf")).unwrap(), "b");
        // Files of both places are known to the restore point.
        let archive = backup::read(&backup::list(&desk.root.join("backups")).unwrap()[0]).unwrap();
        for path in [first.join("a.pdf"), desk.desktop.join("b.pdf")] {
            assert!(archive.references.iter().any(|known| known.path == path));
        }

        // An earlier version adds a panel for the standard folder. It follows, once.
        let mut added = crate::model::Panel::folder(&desk.root.join("storage/Images"));
        added.normalize();
        desk.settings.windows.push(added);
        let images = desk.root.join("OneDrive/DesktopPlus/Images");
        assert!(desk.settings.continue_storage().contains(&images));
        let tabs = desk.settings.windows[1].tabs.clone().unwrap();
        assert_eq!(Path::new(&tabs[0].folder_path), images);
        assert!(desk.settings.continue_storage().is_empty());

        // Going back swaps the two tabs instead of adding more.
        desk.settings.use_storage(&desk.root.join("storage"));
        let tabs = desk.settings.windows[0].tabs.clone().unwrap();
        assert_eq!(tabs.len(), 2);
        assert_eq!(Path::new(&tabs[0].folder_path), first);
        assert_eq!(Path::new(&tabs[1].folder_path), second);
        assert_eq!(desk.settings.windows[0].active_tab_index, 0);
    }
    #[test]
    fn a_storage_folder_is_never_sorted_itself() {
        let mut desk = Desk::new();
        let nested = desk.desktop.join("Sorted/Documents");
        fs::create_dir_all(&nested).unwrap();
        desk.settings.use_storage(&desk.desktop.join("Sorted"));
        assert_eq!(desk.sort().moved, 0);
        assert!(nested.exists());
    }
    #[test]
    fn items_in_use_wait_for_a_later_sort() {
        let desk = Desk::new();
        for name in ["old.pdf", "new.pdf"] {
            fs::write(desk.desktop.join(name), name).unwrap();
        }
        assert_eq!(desk.sort_except(&["new.pdf"]).moved, 1);
        assert!(desk.desktop.join("new.pdf").exists());
        assert!(!desk.desktop.join("old.pdf").exists());
        assert_eq!(desk.sort().moved, 1);
    }
    #[test]
    fn folders_shown_in_a_panel_stay_where_the_panel_expects_them() {
        let mut desk = Desk::new();
        for name in ["Projects", "Archive/2026", "Home/Inbox", "Unused"] {
            fs::create_dir_all(desk.desktop.join(name)).unwrap();
        }
        let mut panel = crate::model::Panel::folder(&desk.desktop.join("Projects"));
        panel.panel_title = "My work".into();
        panel.tabs.as_mut().unwrap()[0].tab_name = "My work".into();
        // A nested folder and the spelling of another program.
        let nested = desk
            .desktop
            .join("Archive/2026")
            .to_string_lossy()
            .to_uppercase();
        let mut tab = crate::model::Tab::folder(Path::new(&nested));
        tab.tab_name = "Old".into();
        panel.tabs.as_mut().unwrap().push(tab);
        // Only the home folder of this tab is on the desktop.
        let mut tab = crate::model::Tab::folder(&desk.desktop.join("Home"));
        tab.folder_path = desk.root.to_string_lossy().into_owned();
        tab.tab_name = "Elsewhere".into();
        panel.tabs.as_mut().unwrap().push(tab);
        desk.settings.windows.push(panel);
        let report = desk.sort();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        for name in ["Projects", "Archive/2026", "Home/Inbox"] {
            assert!(desk.desktop.join(name).is_dir(), "{name} was moved");
        }
        assert_eq!(report.moved, 1);
        assert!(desk.root.join("storage/Folders/Unused").is_dir());
    }
    #[test]
    fn unfinished_downloads_and_hidden_files_stay_on_the_desktop() {
        use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_HIDDEN, SetFileAttributesW};
        let desk = Desk::new();
        let write = |name: &str, text: &str| fs::write(desk.desktop.join(name), text).unwrap();
        write("Unconfirmed 12.crdownload", "half");
        write("k3Jd.pdf.part", "half");
        write("invoice.pdf", ""); // Firefox reserves the final name like this.
        write("~WRD0001.tmp", "half");
        write("~$letter.docx", "owner"); // Word marks an open document like this.
        write("letter.docx", "text");
        write("no rule.xyz", "text");
        let owner = shell::wide(desk.desktop.join("~$letter.docx"));
        assert_ne!(
            unsafe { SetFileAttributesW(owner.as_ptr(), FILE_ATTRIBUTE_HIDDEN) },
            0
        );
        let report = desk.sort();
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        let mut left: Vec<_> = fs::read_dir(&desk.desktop)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(
            left,
            [
                "Unconfirmed 12.crdownload",
                "invoice.pdf",
                "k3Jd.pdf.part",
                "~$letter.docx",
                "~WRD0001.tmp",
            ]
        );
        // An empty file is sorted like any other when nothing is downloading.
        fs::remove_file(desk.desktop.join("k3Jd.pdf.part")).unwrap();
        assert_eq!(desk.sort().moved, 1);
        // A rule of one's own for such an extension still counts.
        let rules = [SortRule {
            extensions: vec![".tmp".into()],
            ..SortRule::default()
        }];
        assert!(matching_rule(&rules, Path::new("a.tmp"), false).is_some());
    }
    #[test]
    fn names_reserved_by_windows_are_not_used_for_folders() {
        for name in ["CON", "nul", "COM1", "com7", "LPT9", "LPT3.old", " AUX "] {
            assert_eq!(sanitize(name), "Sorted", "{name}");
        }
        for name in [
            "COM",
            "COM0",
            "COM10",
            "Console",
            "Communication",
            "Lpt-Files",
        ] {
            assert_eq!(sanitize(name), name);
        }
    }
    #[test]
    fn a_sort_that_moves_nothing_leaves_no_restore_point() {
        use std::os::windows::fs::OpenOptionsExt;
        let desk = Desk::new();
        let path = desk.desktop.join("open.pdf");
        fs::write(&path, "open").unwrap();
        let open = fs::File::options()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        for _ in 0..3 {
            let report = desk.sort();
            assert_eq!((report.moved, report.errors.len()), (0, 1));
        }
        assert!(backup::list(&desk.root.join("backups")).unwrap().is_empty());
        drop(open);
        assert_eq!(desk.sort().moved, 1);
        assert_eq!(backup::list(&desk.root.join("backups")).unwrap().len(), 1);
    }
}
