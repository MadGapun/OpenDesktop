//! Rules for file commands inside a panel.
use super::*;
use crate::worker::hidden_extension;

/// The name to edit. Shortcuts are named as the panel shows them.
pub(super) fn editable_name(path: &Path) -> String {
    let name = match hidden_extension(path) {
        Some(_) if !path.is_dir() => path.file_stem(),
        _ => path.file_name(),
    };
    name.unwrap_or_default().to_string_lossy().into_owned()
}

/// The new path of an item, or why the name cannot be used.
pub(super) fn renamed(path: &Path, name: &str) -> Result<PathBuf, String> {
    let name = name.trim();
    if name.is_empty() || name.contains(['\\', '/', ':']) || name == "." || name == ".." {
        return Err("Enter a valid filename.".into());
    }
    // A shortcut without its extension would no longer open anything.
    let name = &match hidden_extension(path) {
        Some(extension)
            if !path.is_dir()
                && !hidden_extension(Path::new(name))
                    .is_some_and(|typed| typed.eq_ignore_ascii_case(extension)) =>
        {
            format!("{name}.{extension}")
        }
        _ => name.to_owned(),
    };
    let target = path.with_file_name(name);
    // Windows finds the item itself when only upper and lower case differ.
    let same = path
        .file_name()
        .is_some_and(|old| old.to_string_lossy().to_lowercase() == name.to_lowercase());
    if !same && target.exists() {
        return Err("An item with that name already exists.".into());
    }
    Ok(target)
}

/// Pinned lists have no folder of their own. Items in the Recycle Bin have
/// internal names, and copied files pasted there would delete the originals.
pub(super) fn available(tab: &Tab, command: u16, cut: bool) -> bool {
    let bin = tab.panel_type.eq_ignore_ascii_case("RecycleBin");
    match command {
        NEW_DIRECTORY => !bin && !tab.pinned(),
        RENAME => !bin,
        PASTE => !bin || cut,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_case_of_a_name_can_be_changed() {
        let folder = std::env::temp_dir().join(crate::model::new_id());
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("übersicht.TXT");
        std::fs::write(&path, "one").unwrap();
        std::fs::write(folder.join("other.txt"), "two").unwrap();
        let result = renamed(&path, "Übersicht.txt").and_then(|target| fs_rename(&path, &target));
        let mut names: Vec<_> = std::fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        let occupied = renamed(&path, "Other.txt");
        std::fs::remove_dir_all(folder).unwrap();
        result.unwrap();
        assert_eq!(names, ["other.txt", "Übersicht.txt"]);
        assert!(occupied.is_err());
        for name in ["", " ", ".", "..", "a/b", "a\\b", "c:d"] {
            assert!(renamed(Path::new("C:\\a.txt"), name).is_err(), "{name}");
        }
    }
    #[test]
    fn a_renamed_shortcut_stays_a_shortcut() {
        let path = Path::new("C:\\Missing\\Editor.lnk");
        for (name, expected) in [
            ("Notes", "Notes.lnk"),
            ("Notes 2.0", "Notes 2.0.lnk"),
            ("Notes.LNK", "Notes.LNK"),
        ] {
            assert_eq!(renamed(path, name).unwrap(), path.with_file_name(expected));
        }
        assert_eq!(editable_name(path), "Editor");
        assert!(renamed(path, " ").is_err());
        let text = Path::new("C:\\Missing\\a.txt");
        assert_eq!(editable_name(text), "a.txt");
        assert_eq!(renamed(text, "b").unwrap(), text.with_file_name("b"));
    }
    #[test]
    fn commands_that_need_a_real_folder_are_limited_to_folder_panels() {
        let tab = |kind: &str| Tab {
            panel_type: kind.into(),
            ..Tab::folder(Path::new("C:\\files"))
        };
        for command in [NEW_DIRECTORY, RENAME, PASTE, DELETE, COPY] {
            assert!(available(&tab("Folder"), command, false));
        }
        // A new folder would end up beside the program or in a hidden place.
        assert!(!available(&tab("List"), NEW_DIRECTORY, false));
        assert!(available(&tab("List"), RENAME, false));
        assert!(!available(&tab("RecycleBin"), NEW_DIRECTORY, false));
        // Items in the bin have internal names. Changing one makes it unrecoverable.
        assert!(!available(&tab("RecycleBin"), RENAME, false));
        // Pasting copied files must not delete the originals.
        assert!(!available(&tab("RecycleBin"), PASTE, false));
        assert!(available(&tab("RecycleBin"), PASTE, true));
    }
}
