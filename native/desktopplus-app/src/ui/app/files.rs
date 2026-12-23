//! Rules for file commands inside a panel.
use super::*;

/// The new path of an item, or why the name cannot be used.
pub(super) fn renamed(path: &Path, name: &str) -> Result<PathBuf, String> {
    let name = name.trim();
    if name.is_empty() || name.contains(['\\', '/', ':']) || name == "." || name == ".." {
        return Err("Enter a valid filename.".into());
    }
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
