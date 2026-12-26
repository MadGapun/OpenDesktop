use crate::{backup, model::Settings};
use serde_json::Value;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_LOCK_VIOLATION, ERROR_SHARING_VIOLATION,
};
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
use windows_sys::Win32::Storage::FileSystem::{
    MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
};

pub fn app_data() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
pub fn local_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(app_data)
        .join("DesktopPlus")
}

/// Where sorted files are stored unless another folder has been chosen.
pub fn sort_storage() -> PathBuf {
    local_data().join("AutoSortStorage")
}

#[derive(Clone)]
pub struct Store {
    pub path: PathBuf,
    pub data: PathBuf,
}
/// Settings that replaced a damaged file.
pub struct Recovery {
    /// The damaged file, kept for later inspection.
    pub damaged: PathBuf,
    /// False if no earlier state existed and the program starts empty.
    pub found: bool,
}
impl Store {
    pub fn new(path: Option<PathBuf>) -> Self {
        match path {
            Some(path) => Self {
                data: path.parent().unwrap_or(Path::new(".")).join("data"),
                path,
            },
            None => Self {
                path: app_data()
                    .join("DesktopPlus")
                    .join("Native")
                    .join("settings.json"),
                data: local_data().join("Native"),
            },
        }
    }
    /// Loads the settings and keeps a copy of them. Damaged settings are replaced
    /// by that copy, or else by the newest readable restore point.
    pub fn open(&self, import: bool) -> Result<(Settings, Option<Recovery>), String> {
        let good = self.data.join("last-good-settings.json");
        let error = match self.load(import) {
            Ok(settings) => {
                // Only a precaution, so a failure must not prevent the start.
                if let Ok(bytes) = fs::read(&self.path) {
                    if fs::read(&good).ok().as_ref() != Some(&bytes) {
                        let _ = atomic_write(&good, &bytes);
                    }
                }
                return Ok((settings, None));
            }
            Err(error) => error,
        };
        if !self.damaged() {
            return Err(error);
        }
        let damaged = self.path.with_extension(format!(
            "damaged-{}.json",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
        ));
        fs::copy(&self.path, &damaged).map_err(|_| error)?;
        let earlier = fs::read_to_string(&good)
            .ok()
            .and_then(|text| parse(&text).ok())
            .or_else(|| {
                backup::list(&self.data.join("Backups"))
                    .unwrap_or_default()
                    .iter()
                    .find_map(|path| backup::read(path).ok())
                    .map(|backup| backup::restored_settings(backup.settings, None))
            });
        let found = earlier.is_some();
        let mut settings = earlier.unwrap_or_else(first_start);
        settings.normalize();
        self.save(&settings)?;
        Ok((settings, Some(Recovery { damaged, found })))
    }
    /// True only if the file can be read but holds no settings.
    fn damaged(&self) -> bool {
        fs::read(&self.path).is_ok_and(|bytes| {
            std::str::from_utf8(&bytes).map_or(true, |text| parse(text).is_err())
        })
    }
    pub fn load(&self, import: bool) -> Result<Settings, String> {
        let legacy = app_data().join("DesktopPlus_Settings.json");
        let source = if self.path.exists() {
            &self.path
        } else if import && legacy.exists() {
            &legacy
        } else {
            return Ok(first_start());
        };
        let metadata = fs::metadata(source).map_err(|error| error.to_string())?;
        if metadata.len() > 32 * 1024 * 1024 {
            return Err("Settings exceed the 32 MiB limit.".into());
        }
        let bytes = fs::read_to_string(source)
            .map_err(|error| format!("Cannot read {}: {error}", source.display()))?;
        let mut settings = parse(&bytes)?;
        settings.normalize();
        if source == &legacy {
            atomic_write(&self.data.join("migration-original.json"), bytes.as_bytes())
                .map_err(|error| error.to_string())?;
        }
        Ok(settings)
    }
    pub fn save(&self, settings: &Settings) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(settings).map_err(|error| error.to_string())?;
        atomic_write(&self.path, &bytes)
            .map_err(|error| format!("Cannot save {}: {error}", self.path.display()))
    }
}

fn first_start() -> Settings {
    let mut settings = Settings {
        language: windows_language(unsafe { GetUserDefaultUILanguage() }).into(),
        ..Settings::default()
    };
    settings.normalize();
    settings
}
/// The included language that matches the display language of Windows.
fn windows_language(id: u16) -> &'static str {
    // The lower ten bits name the language, the others the region.
    match id & 0x3ff {
        0x07 => "de",
        0x26 => "lv",
        _ => "en",
    }
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        let _s = crate::diag::span("create_dir_all", 50);
        fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension(format!("{}.tmp", crate::model::new_id()));
    let _whole = crate::diag::span(
        format!(
            "atomic_write {}",
            path.file_name().unwrap_or_default().to_string_lossy()
        ),
        100,
    );
    let result = (|| {
        let step = crate::diag::span("create+write", 50);
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(bytes)?;
        drop(step);
        let step = crate::diag::span("sync_all", 50);
        file.sync_all()?;
        drop(step);
        let step = crate::diag::span("close", 50);
        drop(file);
        drop(step);
        let _step = crate::diag::span("move", 50);
        let from: Vec<_> = temp.as_os_str().encode_wide().chain(Some(0)).collect();
        let to: Vec<_> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        // A backup tool or virus scanner may hold the file for a moment.
        let mut attempts = 50;
        while unsafe {
            MoveFileExW(
                from.as_ptr(),
                to.as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        } == 0
        {
            let error = io::Error::last_os_error();
            let blocked = matches!(
                error.raw_os_error().map(|code| code as u32),
                Some(ERROR_ACCESS_DENIED | ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION)
            );
            attempts -= 1;
            crate::diag::log(format!(
                "  blocked move, error {error}, attempts left {attempts}"
            ));
            if !blocked || attempts == 0 {
                return Err(error);
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

pub fn parse(input: &str) -> Result<Settings, String> {
    let cleaned = clean_json(input.trim_start_matches('\u{feff}'));
    let mut value: Value = serde_json::from_str(&cleaned)
        .map_err(|error| format!("Invalid settings JSON: {error}"))?;
    if value.is_array() {
        value = serde_json::json!({"Windows": value});
    }
    normalize_json(&mut value);
    repair_settings_text(&mut value);
    serde_json::from_value(value).map_err(|error| format!("Invalid settings: {error}"))
}

pub(crate) fn repair_settings_text(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for (key, value) in map {
                match key.as_str() {
                    "PanelTitle" | "TabName" | "Name" | "PresetName" | "RuleName"
                    | "TargetPanelName" | "FontFamily" => {
                        if let Value::String(text) = value {
                            *text = crate::text_encoding::repair(text);
                        }
                    }
                    "FolderPath" | "DefaultFolderPath" => repair_path(value),
                    "PinnedItems" => {
                        if let Value::Array(items) = value {
                            for item in items {
                                repair_path(item);
                            }
                        }
                    }
                    _ => repair_settings_text(value),
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                repair_settings_text(item);
            }
        }
        _ => {}
    }
}

fn repair_path(value: &mut Value) {
    if let Value::String(path) = value {
        let repaired = crate::text_encoding::repair(path);
        // A real file may intentionally have this spelling. Only repair a broken
        // reference when the corrected target exists; never rename user files.
        if repaired != *path
            && matches!(Path::new(path).try_exists(), Ok(false))
            && matches!(Path::new(&repaired).try_exists(), Ok(true))
        {
            *path = repaired;
        }
    }
}

fn normalize_json(value: &mut Value) {
    const FIELDS: &str = "Windows Appearance Layouts Presets Language StartWithWindows CloseBehavior DesktopAutoSort GlobalShortcuts PanelId PanelTitle PanelType FolderPath DefaultFolderPath Left Top Width Height ExpandedHeight Zoom IsCollapsed IsHidden ShowHidden ShowFileExtensions OpenFoldersExternally OpenItemsOnSingleClick ViewMode PinnedItems Tabs ActiveTabIndex PresetName TabId TabName BackgroundColor HeaderColor AccentColor TextColor MutedTextColor FontFamily ItemFontSize TitleFontSize BackgroundOpacity Name Panels RuleId Enabled IsBuiltIn MatchFolders CatchAll RuleName TargetPanelName Extensions AutoSortEnabled Rules HidePanelsHotkey ForegroundPanelsHotkey";
    match value {
        Value::Object(map) => {
            for key in map.keys().cloned().collect::<Vec<_>>() {
                if let Some(canonical) = FIELDS
                    .split_whitespace()
                    .chain([
                        "HeaderStyle",
                        "AutoCheckUpdates",
                        "HeaderAlignment",
                        "GlassMode",
                        "GlassOpacity",
                        "RoundedCorners",
                        "HeaderControls",
                        "AppearanceOverrides",
                        "Search",
                        "SearchExpanded",
                        "Close",
                        "EmptyButton",
                        "Parent",
                    ])
                    .find(|field| field.eq_ignore_ascii_case(&key))
                {
                    if key != canonical {
                        if let Some(item) = map.remove(&key) {
                            map.entry(canonical).or_insert(item);
                        }
                    }
                    if map.get(canonical).is_some_and(Value::is_null) {
                        map.remove(canonical);
                        continue;
                    }
                    if matches!(
                        canonical,
                        "Left"
                            | "Top"
                            | "Width"
                            | "Height"
                            | "ExpandedHeight"
                            | "Zoom"
                            | "ItemFontSize"
                            | "BackgroundOpacity"
                    ) {
                        if let Some(text) = map.get(canonical).and_then(Value::as_str) {
                            let number = text.parse::<f64>().unwrap_or(0.0);
                            map.insert(
                                canonical.into(),
                                serde_json::json!(if number.is_finite() { number } else { 0.0 }),
                            );
                        }
                    }
                }
            }
            for item in map.values_mut() {
                normalize_json(item);
            }
        }
        Value::Array(items) => {
            items.retain(|item| !item.is_null());
            for item in items {
                normalize_json(item);
            }
        }
        _ => {}
    }
}

// Match the original settings reader's comments/trailing-comma allowance while
// preserving comment markers and escaped quotes inside string values.
fn clean_json(input: &str) -> String {
    let mut bytes = input.as_bytes().to_vec();
    let mut string = false;
    let mut escaped = false;
    let mut index = 0;
    while index < bytes.len() {
        let ch = bytes[index];
        if string {
            if escaped {
                escaped = false;
            } else if ch == b'\\' {
                escaped = true;
            } else if ch == b'"' {
                string = false;
            }
            index += 1;
            continue;
        }
        if ch == b'"' {
            string = true;
            index += 1;
            continue;
        }
        if ch == b'/' && bytes.get(index + 1) == Some(&b'/') {
            while index < bytes.len() && bytes[index] != b'\n' {
                bytes[index] = b' ';
                index += 1;
            }
        } else if ch == b'/' && bytes.get(index + 1) == Some(&b'*') {
            bytes[index] = b' ';
            bytes[index + 1] = b' ';
            index += 2;
            while index < bytes.len() {
                if bytes[index] == b'*' && bytes.get(index + 1) == Some(&b'/') {
                    bytes[index] = b' ';
                    bytes[index + 1] = b' ';
                    index += 2;
                    break;
                }
                if bytes[index] != b'\n' && bytes[index] != b'\r' {
                    bytes[index] = b' ';
                }
                index += 1;
            }
        } else {
            index += 1;
        }
    }
    string = false;
    escaped = false;
    for index in 0..bytes.len() {
        let ch = bytes[index];
        if string {
            if escaped {
                escaped = false;
            } else if ch == b'\\' {
                escaped = true;
            } else if ch == b'"' {
                string = false;
            }
        } else if ch == b'"' {
            string = true;
        } else if ch == b','
            && bytes[index + 1..]
                .iter()
                .find(|ch| !ch.is_ascii_whitespace())
                .is_some_and(|ch| matches!(ch, b']' | b'}'))
        {
            bytes[index] = b' ';
        }
    }
    String::from_utf8(bytes).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saves_while_another_program_briefly_reads_the_file() {
        use std::os::windows::fs::OpenOptionsExt;
        let directory = std::env::temp_dir().join(crate::model::new_id());
        let path = directory.join("settings.json");
        atomic_write(&path, b"old").unwrap();
        // Backup tools and virus scanners open files like this.
        let reader = OpenOptions::new()
            .read(true)
            .share_mode(windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ)
            .open(&path)
            .unwrap();
        let release = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(150));
            drop(reader);
        });
        let result = atomic_write(&path, b"new");
        release.join().unwrap();
        let content = fs::read(&path).unwrap();
        fs::remove_dir_all(directory).unwrap();
        result.unwrap();
        assert_eq!(content, b"new");
    }
    #[test]
    fn repairs_saved_labels_in_panels_layouts_presets_and_rules() {
        let settings = parse(
            r#"{
            "windows": [{
                "paneltitle": "VerknÃƒÂ¼pfungen",
                "PresetName": "RosÃƒÂ©",
                "Tabs": [{"TabName": "BÃ¼ro"}],
                "PanelId": "literal-Ã¼",
                "Unknown": "literal-Ã¼"
            }],
            "Layouts": [{"Name": "BÃ¼ro", "Panels": [{"PanelTitle": "GrÃ¼ÃŸe"}]}],
            "Presets": [{"Name": "RosÃƒÂ©", "FontFamily": "SchÃ¶ne Schrift"}],
            "DesktopAutoSort": {"Rules": [{
                "RuleName": "Verkn\u00c3\u0192\u00c2\u00bcpfungen",
                "TargetPanelName": "VerknÃ¼pfungen"
            }]}
        }"#,
        )
        .unwrap();
        assert_eq!(settings.windows[0].panel_title, "Verknüpfungen");
        assert_eq!(settings.windows[0].preset_name, "Rosé");
        assert_eq!(
            settings.windows[0].tabs.as_ref().unwrap()[0].tab_name,
            "Büro"
        );
        assert_eq!(settings.windows[0].panel_id, "literal-Ã¼");
        assert_eq!(settings.windows[0].extra["Unknown"], "literal-Ã¼");
        assert_eq!(settings.layouts[0].name, "Büro");
        assert_eq!(settings.layouts[0].panels[0].panel_title, "Grüße");
        assert_eq!(settings.presets[0]["Name"], "Rosé");
        assert_eq!(settings.presets[0]["FontFamily"], "Schöne Schrift");
        assert_eq!(
            settings.desktop_auto_sort.rules[0].rule_name,
            "Verknüpfungen"
        );
        assert_eq!(
            settings.desktop_auto_sort.rules[0].target_panel_name,
            "Verknüpfungen"
        );
    }

    #[test]
    fn repairs_only_missing_paths_with_an_existing_corrected_target() {
        let directory = std::env::temp_dir().join(crate::model::new_id());
        fs::create_dir_all(&directory).unwrap();
        let correct = directory.join("Grüße.txt");
        let broken = directory.join("GrÃƒÂ¼ÃƒÅ¸e.txt");
        let absent = directory.join("fehlend-Ã¼.txt");
        fs::write(&correct, "keep file contents").unwrap();
        let input = serde_json::json!({"Windows": [{
            "FolderPath": broken,
            "DefaultFolderPath": broken,
            "PinnedItems": [broken, absent],
            "Tabs": [{"PinnedItems": [broken]}]
        }]})
        .to_string();
        let settings = parse(&input).unwrap();
        let panel = &settings.windows[0];
        assert_eq!(Path::new(&panel.folder_path), correct);
        assert_eq!(Path::new(&panel.default_folder_path), correct);
        assert_eq!(Path::new(&panel.pinned_items[0]), correct);
        assert_eq!(Path::new(&panel.pinned_items[1]), absent);
        assert_eq!(
            Path::new(&panel.tabs.as_ref().unwrap()[0].pinned_items[0]),
            correct
        );
        assert!(!broken.exists());
        assert_eq!(fs::read_to_string(&correct).unwrap(), "keep file contents");

        fs::write(&broken, "intentional filename").unwrap();
        let settings = parse(&input).unwrap();
        assert_eq!(Path::new(&settings.windows[0].folder_path), broken);
        assert_eq!(Path::new(&settings.windows[0].pinned_items[0]), broken);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn the_first_start_uses_the_display_language_of_windows() {
        for (id, language) in [
            (0x0407, "de"),
            (0x0807, "de"),
            (0x0c07, "de"),
            (0x0426, "lv"),
            (0x0409, "en"),
            (0x040c, "en"),
        ] {
            assert_eq!(windows_language(id), language, "{id:#06x}");
        }
        let directory = std::env::temp_dir().join(crate::model::new_id());
        let store = Store::new(Some(directory.join("settings.json")));
        let expected = windows_language(unsafe { GetUserDefaultUILanguage() });
        assert_eq!(store.load(false).unwrap().language, expected);
        // A saved language always wins.
        atomic_write(&store.path, br#"{"Language":"lv"}"#).unwrap();
        assert_eq!(store.load(false).unwrap().language, "lv");
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn damaged_settings_are_replaced_by_the_last_good_ones() {
        let directory = std::env::temp_dir().join(crate::model::new_id());
        let store = Store::new(Some(directory.join("settings.json")));
        let mut settings = Settings {
            language: "lv".into(),
            ..Settings::default()
        };
        settings
            .windows
            .push(crate::model::Panel::folder(&directory));
        store.save(&settings).unwrap();
        assert!(store.open(false).unwrap().1.is_none());

        // Cut off, emptied and filled with zeros, as after a power failure.
        for bytes in [&br#"{"Language":"lv","Windows":[{"Pan"#[..], b"", &[0; 512]] {
            fs::write(&store.path, bytes).unwrap();
            let (settings, recovery) = store.open(false).unwrap();
            let recovery = recovery.unwrap();
            assert!(recovery.found);
            assert_eq!(settings.language, "lv");
            assert_eq!(settings.windows.len(), 1);
            assert_eq!(fs::read(&recovery.damaged).unwrap(), bytes);
            assert!(store.open(false).unwrap().1.is_none());
            fs::remove_file(recovery.damaged).unwrap();
        }
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn damaged_settings_fall_back_to_a_restore_point_and_then_to_an_empty_start() {
        let directory = std::env::temp_dir().join(crate::model::new_id());
        let store = Store::new(Some(directory.join("settings.json")));
        atomic_write(&store.path, b"{").unwrap();
        let (settings, recovery) = store.open(false).unwrap();
        assert!(!recovery.unwrap().found);
        assert!(settings.windows.is_empty());

        let mut settings = Settings::default();
        settings
            .windows
            .push(crate::model::Panel::folder(&directory));
        let backups = store.data.join("Backups");
        backup::create_with_references(&backups, &settings, "Test", Vec::new(), None, Vec::new())
            .unwrap();
        fs::remove_file(store.data.join("last-good-settings.json")).unwrap_or_default();
        fs::write(&store.path, "{").unwrap();
        let (settings, recovery) = store.open(false).unwrap();
        assert!(recovery.unwrap().found);
        assert_eq!(settings.windows.len(), 1);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn utf8_settings_survive_save_and_reload_without_further_changes() {
        let directory = std::env::temp_dir().join(crate::model::new_id());
        let store = Store::new(Some(directory.join("settings.json")));
        let input = serde_json::json!({"Windows": [{
            "PanelTitle": "VerknÃƒÂ¼pfungen – 日本語 😀",
            "Tabs": [{"TabName": "Büro / Latviešu / Україна"}]
        }], "Appearance": {"FontFamily": "Schöne Schrift"}});
        atomic_write(&store.path, input.to_string().as_bytes()).unwrap();
        let settings = store.load(false).unwrap();
        assert_eq!(settings.windows[0].panel_title, "Verknüpfungen – 日本語 😀");
        assert_eq!(
            settings.windows[0].active().tab_name,
            "Büro / Latviešu / Україна"
        );
        store.save(&settings).unwrap();
        let saved = fs::read(&store.path).unwrap();
        let reloaded = store.load(false).unwrap();
        store.save(&reloaded).unwrap();
        assert_eq!(fs::read(&store.path).unwrap(), saved);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn imports_case_insensitive_commented_legacy_json() {
        let data = "/* config */ {\"windows\": [{\"FolderPath\":\"C:\\\\files\", \"width\":\"420\",\"Tabs\":null,},], // yes\n \"Language\": \"de\",}";
        let mut settings = parse(data).unwrap();
        settings.normalize();
        assert_eq!(settings.language, "de");
        assert_eq!(settings.windows[0].width, 420.0);
    }
    #[test]
    fn does_not_strip_comment_characters_inside_strings() {
        let settings = parse(r#"{"Language":"https://host/a/*b*/"}"#).unwrap();
        assert_eq!(settings.language, "https://host/a/*b*/");
    }
    #[test]
    fn atomic_save_replaces_existing_file_and_failed_parse_is_reported() {
        let directory = std::env::temp_dir().join(crate::model::new_id());
        let path = directory.join("settings.json");
        atomic_write(&path, b"one").unwrap();
        atomic_write(&path, b"two").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"two");
        assert!(parse("{broken").is_err());
        fs::remove_file(path).unwrap();
        fs::remove_dir(directory).unwrap();
    }
}
