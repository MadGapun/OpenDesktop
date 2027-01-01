use super::*;

#[test]
fn shown_texts_use_the_name_of_this_edition() {
    let directory = std::env::temp_dir().join(crate::model::new_id());
    for (code, update, open) in [
        ("en", "DesktopPlus M is up to date.", "Open DesktopPlus M"),
        ("de", "DesktopPlus M ist aktuell.", "DesktopPlus M öffnen"),
        (
            "lv",
            "DesktopPlus M ir atjaunināts.",
            "Atvērt DesktopPlus M",
        ),
    ] {
        configure(code, &directory);
        assert_eq!(text("DesktopPlus is up to date."), update);
        assert_eq!(text("Open DesktopPlus"), open);
        CURRENT.with(|current| {
            for target in current.borrow().values() {
                assert_eq!(
                    target.matches("DesktopPlus").count(),
                    target.matches(crate::APP_NAME).count(),
                    "{target}"
                );
            }
        });
    }
    configure("en", &directory);
}
#[test]
fn dialogs_backups_and_views_are_translated() {
    let directory = std::env::temp_dir().join(crate::model::new_id());
    for code in ["de", "lv"] {
        configure(code, &directory);
        for source in [
            "Icons",
            "Photos",
            "Rename item",
            "Folder name",
            "Save layout",
            "Restore this layout and its recorded file moves? A safety backup will be created first.",
            "Delete this backup? Your files will not be deleted.",
            "Restore before uninstall",
            "Sorting desktop…",
            crate::backup::BEFORE_SORT,
            crate::backup::MANUAL,
            "Before removing panel",
            "Before changing tabs",
            "Before applying layout",
            "Before restore",
            "Before uninstall restore",
            "Before changing the storage location",
            "earlier files",
        ] {
            assert_ne!(text(source), source, "{code}");
        }
    }
    configure("en", &directory);
}
#[test]
fn imported_language_text_recovers_encoding_and_preserves_unicode() {
    let directory = std::env::temp_dir().join(crate::model::new_id());
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("test.json");
    let value = serde_json::json!({
        "code": "test",
        "name": "FranÃƒÂ§ais 日本語",
        "translations": {
            "AutoSortRuleShortcuts": "VerknÃƒÂ¼pfungen",
            "Loc.AutoSortRuleInstallers": "Büro – Latviešu 😀"
        }
    });
    std::fs::write(&path, format!("\u{feff}{value}")).unwrap();
    let language = read(&path).unwrap();
    let translations = &language.stored["translations"];
    assert_eq!(language.code, "test");
    assert_eq!(language.name, "Français 日本語");
    assert_eq!(translations["Loc.AutoSortRuleShortcuts"], "Verknüpfungen");
    assert_eq!(
        translations["Loc.AutoSortRuleInstallers"],
        "Büro – Latviešu 😀"
    );
    configure("test", &directory);
    assert_eq!(text("Shortcuts"), "Verknüpfungen");
    assert_eq!(text("Shortcuts\tCtrl+U"), "Verknüpfungen\tCtrl+U");
    configure("en", &directory);
    std::fs::remove_dir_all(directory).unwrap();
}

struct Folder(PathBuf);
impl Folder {
    fn new() -> Self {
        let path = std::env::temp_dir().join(crate::model::new_id());
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn file(&self, name: &str, content: impl AsRef<[u8]>) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, content).unwrap();
        path
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        configure("en", &self.0);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn exported(code: &str, texts: Value) -> String {
    json!({"format": 2, "code": code, "name": "Test", "translations": texts}).to_string()
}

#[test]
fn every_text_is_in_the_catalog_once_with_matching_placeholders() {
    let mut seen = HashSet::new();
    for text in catalog() {
        assert!(seen.insert(text.source), "Twice: {}", text.source);
        assert!(!text.source.trim().is_empty() && !text.source.contains('\t'));
        for target in [text.german, text.latvian] {
            assert!(!target.trim().is_empty(), "{}", text.source);
            assert_eq!(
                placeholders(text.source),
                placeholders(target),
                "{}",
                text.source
            );
        }
    }
}
#[test]
fn a_fully_translated_export_shows_no_english() {
    let folder = Folder::new();
    let mut file: Value = serde_json::from_str(&export("fr", "Français", None, &folder.0)).unwrap();
    assert_eq!(file["format"], 2);
    for (source, target) in file["translations"].as_object_mut().unwrap() {
        assert_eq!(target, "");
        *target = format!("»{source}« “\"\\\n日本語 العربية 😀").into();
    }
    let path = folder.file("fr.json", serde_json::to_vec_pretty(&file).unwrap());
    let language = read(&path).unwrap();
    assert_eq!(language.coverage(), (catalog().len(), 0));
    assert_eq!((language.skipped, language.unknown), (0, 0));
    configure("fr", &folder.0);
    for text in catalog() {
        let shown = super::text(text.source);
        assert!(shown.starts_with('»') && shown.ends_with("“\"\\\n日本語 العربية 😀"));
    }
    // Exporting again continues with the same translations.
    let again: Value =
        serde_json::from_str(&export("fr", "Français", Some("fr"), &folder.0)).unwrap();
    assert_eq!(again, file);
}
#[test]
fn an_unchanged_export_shows_english() {
    let folder = Folder::new();
    configure("en", &folder.0);
    let english: Vec<_> = catalog()
        .iter()
        .map(|text| super::text(text.source))
        .collect();
    let path = folder.file("fr.json", export("fr", "Français", None, &folder.0));
    assert_eq!(read(&path).unwrap().coverage(), (0, catalog().len()));
    configure("fr", &folder.0);
    for (text, english) in catalog().iter().zip(english) {
        assert_eq!(super::text(text.source), english);
    }
    // The hint for the translator is not a part of the name.
    let rule = crate::model::AutoSort::default()
        .rules
        .into_iter()
        .find(|rule| rule.rule_name == "Shortcuts")
        .unwrap();
    assert_eq!(rule.label(), "Shortcuts");
}
#[test]
fn included_languages_are_templates_with_every_text() {
    let folder = Folder::new();
    for code in ["de", "lv"] {
        let path = folder.file("own.json", export("own", "Own", Some(code), &folder.0));
        assert_eq!(read(&path).unwrap().coverage(), (catalog().len(), 0));
        configure(code, &folder.0);
        let included: Vec<_> = catalog()
            .iter()
            .map(|text| super::text(text.source))
            .collect();
        configure("own", &folder.0);
        for (text, included) in catalog().iter().zip(included) {
            assert_eq!(super::text(text.source), included);
        }
    }
}
#[test]
fn only_usable_translations_are_shown() {
    let folder = Folder::new();
    let path = folder.file(
        "fr.json",
        exported(
            "fr",
            json!({
                "Save": "Enregistrer\tCtrl+S",
                "Cancel": "  ",
                "Install version {version} and restart DesktopPlus?": "Installer ?",
                "Invalid shortcut: {value}": "{value} {name}",
                "Sorted {count} items; saved {duplicates} duplicate shortcuts; {errors} errors.":
                    "{errors} {duplicates} {count}",
                "Not a text": "x",
                "Close tab": 5
            }),
        ),
    );
    let language = read(&path).unwrap();
    assert_eq!((language.skipped, language.unknown), (2, 2));
    assert_eq!(language.coverage().0, 2);
    configure("fr", &folder.0);
    for (source, shown) in [
        ("Save", "Enregistrer Ctrl+S"),
        ("Cancel", "Cancel"),
        ("Invalid shortcut: {value}", "Invalid shortcut: {value}"),
        (
            "Sorted {count} items; saved {duplicates} duplicate shortcuts; {errors} errors.",
            "{errors} {duplicates} {count}",
        ),
        ("Not a text", "Not a text"),
    ] {
        assert_eq!(super::text(source), shown);
    }
    // The work of the translator is kept, also where it cannot be used yet.
    assert_eq!(language.stored["translations"]["Not a text"], "x");
}
#[test]
fn original_language_files_are_read_and_exported_again() {
    let folder = Folder::new();
    for content in [
        json!({"code": "fr", "translations": {"Loc.AutoSortRuleShortcuts": "Raccourcis"}}),
        json!({"code": "fr", "AutoSortRuleShortcuts": "Raccourcis"}),
        json!({"resources": {"fr": {"translation": {"Loc.AutoSortRuleShortcuts": "Raccourcis"}}}}),
    ] {
        let path = folder.file("fr.json", content.to_string());
        assert!(read(&path).unwrap().stored.get("format").is_none());
        configure("fr", &folder.0);
        assert_eq!(super::text("Shortcuts"), "Raccourcis");
        let again: Value =
            serde_json::from_str(&export("fr", "Français", Some("fr"), &folder.0)).unwrap();
        assert_eq!(again["translations"]["Shortcuts"], "Raccourcis");
        assert_eq!(again["translations"]["Save"], "");
    }
}
#[test]
fn a_later_exported_file_replaces_an_earlier_one() {
    let folder = Folder::new();
    folder.file(
        "a.json",
        json!({"code": "fr", "name": "Old", "AutoSortRuleShortcuts": "Raccourcis"}).to_string(),
    );
    folder.file("b.json", exported("fr", json!({"Save": "Enregistrer"})));
    configure("fr", &folder.0);
    assert_eq!(super::text("Shortcuts"), "Shortcuts");
    assert_eq!(super::text("Save"), "Enregistrer");
    let languages = languages(&folder.0);
    assert!(languages.contains(&("fr".into(), "Test".into())));
}
#[test]
fn unusable_language_files_are_explained() {
    let folder = Folder::new();
    configure("en", &folder.0);
    let refused = |content: &[u8]| read(&folder.file("x.json", content)).unwrap_err();
    assert!(refused(b"{\n\"format\": 2,\n\"code\" \"fr\"}").contains("line 3 "));
    assert!(refused(b"{\"code\": \"fr\", \"name\": \"Fran\xe7ais\"}").contains("UTF-8"));
    assert!(refused(&vec![b' '; LIMIT as usize + 1]).contains("too large"));
    assert!(refused(br#"{"format": 3}"#).contains("newer version"));
    assert!(refused(br#"{"format": 2, "code": "../x", "translations": {}}"#).contains("code"));
    assert!(refused(br#"{"format": 2, "code": "fr"}"#).contains("No supported"));
    assert!(refused(br#"{"code": "fr", "translations": {"x": "y"}}"#).contains("No supported"));
}

/// Texts that are put together while the program runs.
const COMPOSED: &[&str] = &["Rule: Shortcuts"];
/// Parts of the source that look like texts but are never shown through `text`:
/// names of folders, fields, fonts, keys and pages, and output for the console.
#[rustfmt::skip]
const NOT_SHOWN: &[&str] = &[
    // Folders, fields and values of files and of the registry.
    "Close", "Desktop", "Height", "Languages", "Native", "Parent", "Path", "Reason", "Release", "Rust",
    "Rust / Win32", "Sorted", "Top", "Updates", "Versions", "Width", "Windows", "Zoom",
    "desktopplus organized", "Progman", "DesktopPlus Startup", "Preferred DropEffect",
    "Starts DesktopPlus immediately when the user signs in.",
    "\\ea games\\", "\\epic games\\", "\\gog galaxy\\games\\", "\\gog games\\", "\\origin games\\",
    "\\riot games\\", "\\rockstar games\\", "\\ubisoft game launcher\\games\\",
    "exe msi msix appx bat cmd", "lnk url", "mp3 wav flac ogg aac m4a", "mp4 mkv mov avi wmv webm",
    "pdf doc docx xls xlsx ppt pptx txt rtf odt csv", "png jpg jpeg gif bmp webp tif tiff svg heic",
    "rs cs js ts tsx jsx py java cpp c h hpp json xml yaml yml html css ps1 sql", "zip 7z rar tar gz",
    "Accept: application/octet-stream\r\n",
    "Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n",
    // Names that are the same in every language: the program, languages, keys, fonts.
    "DesktopPlus M", "English", "Deutsch", "Alt", "Win", "Explorer",
    "Ctrl + Alt + D", "Ctrl + Alt + F", "Ctrl + Alt + H", "Ctrl + Alt + L", "Ctrl + Alt + P", "Ctrl + Alt + V",
    "Ctrl + Alt + W", "Ctrl + Shift + F9", "Ctrl + Shift + F10",
    "Segoe UI", "Segoe UI Variable Display", "Segoe UI Variable Text", "Segoe MDL2 Assets",
    // Pages of the wiki.
    "Allgemein", "Assistent", "Aussehen", "Dateien", "Sortierregeln", "Files", "Guide",
    // Samples in a preview, and texts for tests.
    "Desktop / Projects", "FL Projects", "Music", "Music / FL Projects",
    "Render only the five panel headers to local review images", "Not translated: {source}",
    // Before a language is known, on the command line, or a detail of a technical error.
    "Cannot initialize Windows drag and drop.", "Cannot initialize Windows recovery.",
    "--apply-update does not accept additional arguments", "--apply-update requires a job file",
    "--configure-startup does not accept additional arguments",
    "--configure-startup requires enable or disable", "--open requires a folder", "--layout requires a name", "--layout ",
    "--settings requires a file path", "--smoke-test requires a report path",
    "Smoke tests require an isolated --settings path.", "Cannot open ", "Folder watcher ended.",
    "Invalid search index", "No destination", "No picture arrived",
    "Windows Appearance Layouts Presets Language StartWithWindows CloseBehavior DesktopAutoSort GlobalShortcuts PanelId PanelTitle PanelType FolderPath DefaultFolderPath Left Top Width Height ExpandedHeight Zoom IsCollapsed IsHidden ShowHidden ShowFileExtensions OpenFoldersExternally OpenItemsOnSingleClick ViewMode PinnedItems Tabs ActiveTabIndex PresetName TabId TabName BackgroundColor HeaderColor AccentColor TextColor MutedTextColor FontFamily ItemFontSize TitleFontSize BackgroundOpacity Name Panels RuleId Enabled IsBuiltIn MatchFolders CatchAll RuleName TargetPanelName Extensions AutoSortEnabled Rules HidePanelsHotkey ForegroundPanelsHotkey",
];

/// String literals of a source file, with what comes before each of them.
fn literals(source: &str) -> Vec<(String, String)> {
    let source: Vec<char> = source.chars().collect();
    let mut found = Vec::new();
    let mut at = 0;
    let starts = |at: usize, text: &str| {
        text.chars()
            .enumerate()
            .all(|(index, ch)| source.get(at + index) == Some(&ch))
    };
    while at < source.len() {
        if starts(at, "//") {
            while at < source.len() && source[at] != '\n' {
                at += 1;
            }
        } else if source[at] == '\'' && source.get(at + 1) == Some(&'\\') {
            at += 3;
            while source[at] != '\'' {
                at += 1;
            }
            at += 1;
        } else if source[at] == '\'' && source.get(at + 2) == Some(&'\'') {
            at += 3;
        } else if source[at] == 'r'
            && (starts(at, "r\"") || starts(at, "r#\""))
            && !source[at - 1].is_alphanumeric()
        {
            let end = if starts(at, "r\"") { "\"" } else { "\"#" };
            at += end.len() + 1;
            while !starts(at, end) {
                at += 1;
            }
            at += end.len();
        } else if source[at] == '"' {
            let before = source[at.saturating_sub(80)..at].iter().collect();
            at += 1;
            let mut text = String::new();
            while source[at] != '"' {
                if source[at] != '\\' {
                    text.push(source[at]);
                    at += 1;
                    continue;
                }
                at += 2;
                match source[at - 1] {
                    'n' => text.push('\n'),
                    't' => text.push('\t'),
                    'r' => text.push('\r'),
                    '0' => text.push('\0'),
                    'u' => {
                        let end = (at..).find(|at| source[*at] == '}').unwrap();
                        let code: String = source[at + 1..end].iter().collect();
                        text.push(char::from_u32(u32::from_str_radix(&code, 16).unwrap()).unwrap());
                        at = end + 1;
                    }
                    '\n' => {
                        while source[at].is_whitespace() {
                            at += 1;
                        }
                    }
                    other => text.push(other),
                }
            }
            at += 1;
            found.push((text, before));
        } else {
            at += 1;
        }
    }
    found
}
/// The literals of the program itself, without tests and the tables of texts.
fn program_literals() -> Vec<(String, String, String)> {
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    let tables = folders[0].join("locale");
    let mut found = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                if path != tables {
                    folders.push(path);
                }
            } else if name.ends_with(".rs") && !name.contains("test") {
                let source = std::fs::read_to_string(&path).unwrap().replace('\r', "");
                // Modules for tests are at the end of a file.
                let end = ["mod tests {", "mod test {"]
                    .iter()
                    .filter_map(|module| source.find(&format!("#[cfg(test)]\n{module}")))
                    .min()
                    .unwrap_or(source.len());
                found.extend(
                    literals(&source[..end])
                        .into_iter()
                        .map(|(text, before)| (text, before, name.clone())),
                );
            }
        }
    }
    found
}
#[test]
fn every_shown_text_can_be_translated() {
    let sources: HashSet<_> = catalog().iter().map(|text| text.source).collect();
    let ignored: HashSet<_> = NOT_SHOWN.iter().copied().collect();
    let found = program_literals();
    let used: HashSet<_> = found
        .iter()
        .map(|(text, ..)| text.split('\t').next().unwrap())
        .chain(COMPOSED.iter().copied())
        .collect();
    let mut missing = Vec::new();
    for (text, before, file) in &found {
        let label = text.split('\t').next().unwrap();
        let word = label.trim_end_matches(['…', ':']);
        let readable = label.contains(|ch: char| ch.is_lowercase())
            && (label.trim().contains(' ')
                || word.len() > 1
                    && word.starts_with(|ch: char| ch.is_ascii_uppercase())
                    && word.chars().skip(1).all(|ch| ch.is_ascii_lowercase()));
        // The result of these differs from the literal, so nothing would be found.
        let before = before.trim_end();
        let composed = ["format!(", "println!(", "expect(", ".name("]
            .iter()
            .any(|call| before.ends_with(call));
        if readable && !composed && !sources.contains(label) && !ignored.contains(label) {
            missing.push(format!("{file}: {label:?}"));
        }
    }
    missing.sort();
    missing.dedup();
    assert!(
        missing.is_empty(),
        "Add these to a table in `locale`, or to NOT_SHOWN if they are never shown:\n{}",
        missing.join("\n")
    );
    let unused: Vec<_> = sources
        .iter()
        .filter(|text| !used.contains(**text))
        .collect();
    assert!(unused.is_empty(), "No longer shown: {unused:#?}");
}
