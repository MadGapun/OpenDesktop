use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::OnceLock,
};

mod arrange;
mod general;
mod guides;
mod shared;
#[cfg(test)]
mod tests;

fn bundled() -> &'static Value {
    static BUNDLED: OnceLock<Value> = OnceLock::new();
    BUNDLED.get_or_init(|| {
        serde_json::from_str(include_str!("../assets/languages.json"))
            .expect("Bundled languages are valid")
    })
}
/// A text of the program and its included translations.
struct Text {
    source: &'static str,
    german: &'static str,
    latvian: &'static str,
    /// From `assets/languages.json`, so language files of the original program can
    /// contain it.
    shared: bool,
}
/// Every text that is shown, each once and always in the same order. What is missing
/// here is neither translated nor part of an exported language file.
fn catalog() -> &'static [Text] {
    static CATALOG: OnceLock<Vec<Text>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let english = bundled()["en"].as_object().unwrap();
        let mut keys = HashMap::new();
        for (key, source) in english {
            keys.insert(source.as_str().unwrap_or_default(), key.as_str());
        }
        let shared = shared::TEXTS.iter().map(|source| {
            let translation = |code: &str| {
                keys.get(source)
                    .and_then(|key| bundled()[code][*key].as_str())
                    .unwrap_or(source)
            };
            Text {
                source,
                german: translation("de"),
                latvian: translation("lv"),
                shared: true,
            }
        });
        let own = general::TEXTS
            .iter()
            .chain(guides::TEXTS)
            .chain(arrange::TEXTS)
            .map(|(source, german, latvian)| Text {
                source,
                german,
                latvian,
                shared: false,
            });
        shared.chain(own).collect()
    })
}
thread_local! { static CURRENT: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new()); }
pub fn configure(code: &str, directory: &Path) {
    let mut phrases = included(code, |text| text.shared);
    phrases.extend(own(code, directory));
    phrases.extend(included(code, |text| !text.shared));
    use_edition_name(&mut phrases);
    CURRENT.with(|current| *current.borrow_mut() = phrases);
}
fn included(code: &str, wanted: impl Fn(&Text) -> bool) -> HashMap<String, String> {
    let translation: fn(&Text) -> &str = match code {
        "de" => |text| text.german,
        "lv" => |text| text.latvian,
        _ => return HashMap::new(),
    };
    catalog()
        .iter()
        .filter(|text| wanted(text))
        .map(|text| (text.source.to_owned(), translation(text).to_owned()))
        .collect()
}
/// The language files of the original program and of this one. The later ones win.
fn files(directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for folder in [
        crate::config::app_data().join("DesktopPlus/Languages"),
        directory.to_owned(),
    ] {
        let mut found: Vec<_> = std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|file| file.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
            .collect();
        found.sort();
        files.extend(found);
    }
    files
}
/// The translations of an imported language by their English texts.
fn own(code: &str, directory: &Path) -> HashMap<String, String> {
    let mut phrases = HashMap::new();
    for language in files(directory).iter().filter_map(|path| read(path).ok()) {
        if language.code == code {
            if language.complete {
                phrases.clear();
            }
            phrases.extend(language.phrases);
        }
    }
    phrases
}
/// The source texts keep the original name, which keeps them easy to compare with
/// the original project. Only what is shown uses the name of this edition.
fn use_edition_name(phrases: &mut HashMap<String, String>) {
    for text in catalog() {
        if text.source.contains("DesktopPlus") {
            phrases
                .entry(text.source.to_owned())
                .or_insert_with(|| text.source.to_owned());
        }
    }
    for target in phrases.values_mut() {
        if target.contains("DesktopPlus") && !target.contains(crate::APP_NAME) {
            *target = target.replace("DesktopPlus", crate::APP_NAME);
        }
    }
}
/// Whether the selected language has its own text for an English source.
#[cfg(test)]
pub fn known(source: &str) -> bool {
    CURRENT.with(|current| {
        let current = current.borrow();
        current.contains_key(source) || !current.contains_key("What can I help you with?")
    })
}
pub fn text(source: &str) -> String {
    let (label, shortcut) = source
        .split_once('\t')
        .map_or((source, None), |(label, shortcut)| (label, Some(shortcut)));
    let translated = CURRENT
        .with(|current| current.borrow().get(label).cloned())
        .unwrap_or_else(|| label.to_owned());
    if let Some(shortcut) = shortcut {
        format!("{translated}\t{shortcut}")
    } else {
        translated
    }
}
/// The format of exported language files. Their keys are the English texts.
const FORMAT: u64 = 2;
const LIMIT: u64 = 4 * 1024 * 1024;

/// A language file that was read.
#[derive(Debug)]
pub struct Language {
    pub code: String,
    pub name: String,
    /// Usable translations by their English texts.
    phrases: HashMap<String, String>,
    /// The file has room for every text, so it replaces earlier files.
    complete: bool,
    /// Texts that stay English because their placeholders do not match.
    pub skipped: usize,
    /// Texts that this version does not show.
    pub unknown: usize,
    /// What is saved after the import.
    pub stored: Value,
}
impl Language {
    /// How many texts are translated and how many stay English.
    pub fn coverage(&self) -> (usize, usize) {
        let translated = catalog()
            .iter()
            .filter(|text| self.phrases.contains_key(text.source))
            .count();
        (translated, catalog().len() - translated)
    }
}
pub fn valid_code(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 32
        && code
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}
/// Codes of included languages. Windows does not distinguish the case of file names.
pub fn is_included(code: &str) -> bool {
    ["en", "de", "lv"]
        .iter()
        .any(|included| code.eq_ignore_ascii_case(included))
}
pub fn read(path: &Path) -> Result<Language, String> {
    if std::fs::metadata(path).map_err(|e| e.to_string())?.len() > LIMIT {
        return Err("Language file is too large.".into());
    }
    let source = String::from_utf8(std::fs::read(path).map_err(|e| e.to_string())?).map_err(
        |_| "The language file is not saved as UTF-8. Save it again in your text editor and choose the encoding UTF-8.",
    )?;
    let value: Value =
        serde_json::from_str(source.trim_start_matches('\u{feff}')).map_err(|error| {
            text("The language file has a mistake in line {line} or just before it. Often a quotation mark or a comma is missing there. Nothing was changed.")
                .replace("{line}", &error.line().to_string())
        })?;
    match value.get("format") {
        None => read_original(path, &value),
        Some(format) if format.as_u64() == Some(FORMAT) => read_exported(&value),
        Some(_) => Err("This language file was made for a newer version of the program.".into()),
    }
}
fn read_exported(value: &Value) -> Result<Language, String> {
    let entry = |key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default();
    let code = entry("code").trim();
    if !valid_code(code) {
        return Err("Invalid language code.".into());
    }
    let name = match entry("name").trim() {
        "" => code,
        name => name,
    };
    let texts = value
        .get("translations")
        .and_then(Value::as_object)
        .ok_or("No supported translations were found.")?;
    let sources: HashSet<_> = catalog().iter().map(|text| text.source).collect();
    let mut language = Language {
        code: code.into(),
        name: name.into(),
        phrases: HashMap::new(),
        complete: true,
        skipped: 0,
        unknown: 0,
        // Also keeps what cannot be used, because it is the work of a translator.
        stored: json!({"format": FORMAT, "code": code, "name": name, "translations": texts}),
    };
    for (source, target) in texts {
        let Some(target) = target
            .as_str()
            .filter(|_| sources.contains(source.as_str()))
        else {
            language.unknown += 1;
            continue;
        };
        if target.trim().is_empty() {
            continue;
        }
        if placeholders(source) != placeholders(target) {
            language.skipped += 1;
            continue;
        }
        // A tab would separate a keyboard shortcut, and a null ends a text.
        language
            .phrases
            .insert(source.clone(), target.replace(['\t', '\0'], " "));
    }
    Ok(language)
}
/// Words in curly braces that the program replaces, in any order.
fn placeholders(text: &str) -> Vec<&str> {
    let mut found: Vec<_> = text
        .split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}').map(|(name, _)| name))
        .collect();
    found.sort_unstable();
    found
}
/// Reads a language file of the original program or of a version before 2.3.109.
fn read_original(path: &Path, value: &Value) -> Result<Language, String> {
    let resources = value
        .get("resources")
        .and_then(Value::as_object)
        .and_then(|map| map.iter().next());
    let code = value
        .get("code")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| resources.map(|(code, _)| code.to_owned()))
        .or_else(|| {
            path.file_stem()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_default();
    if !valid_code(&code) {
        return Err("Invalid language code.".into());
    }
    let name =
        crate::text_encoding::repair(value.get("name").and_then(Value::as_str).unwrap_or(&code));
    let source = resources
        .map(|(_, value)| value.get("translation").unwrap_or(value))
        .or_else(|| value.get("translations"))
        .unwrap_or(value);
    let english = bundled()["en"].as_object().unwrap();
    let mut translations = serde_json::Map::new();
    for (key, value) in source.as_object().into_iter().flatten() {
        let Some(text) = value.as_str() else {
            continue;
        };
        let key = if key.starts_with("Loc.") {
            key.clone()
        } else {
            format!("Loc.{key}")
        };
        if english.contains_key(&key) {
            translations.insert(key, Value::String(crate::text_encoding::repair(text)));
        }
    }
    if translations.is_empty() {
        return Err("No supported translations were found.".into());
    }
    let phrases = translations
        .iter()
        .filter_map(|(key, target)| {
            Some((
                english[key].as_str()?.to_owned(),
                target.as_str()?.to_owned(),
            ))
        })
        .collect();
    Ok(Language {
        phrases,
        complete: false,
        skipped: 0,
        unknown: 0,
        // Earlier versions can still read this.
        stored: json!({"code": code, "name": name, "translations": translations}),
        code,
        name,
    })
}
/// A language file with every text of the program. Texts without a translation in the
/// language `template` stay empty.
pub fn export(code: &str, name: &str, template: Option<&str>, directory: &Path) -> String {
    let translations = match template {
        Some(template) if is_included(template) => included(template, |_| true),
        Some(template) => own(template, directory),
        None => HashMap::new(),
    };
    let quoted = |text: &str| Value::from(text).to_string();
    let lines: Vec<_> = catalog()
        .iter()
        .map(|text| {
            let target = translations.get(text.source).map_or("", String::as_str);
            format!("    {}: {}", quoted(text.source), quoted(target))
        })
        .collect();
    format!(
        "{{\n  \"format\": {FORMAT},\n  \"code\": {},\n  \"name\": {},\n  \"translations\": {{\n{}\n  }}\n}}\n",
        quoted(code),
        quoted(name),
        lines.join(",\n")
    )
}
pub fn languages(directory: &Path) -> Vec<(String, String)> {
    let mut languages: Vec<(String, String)> = vec![
        ("en".into(), "English".into()),
        ("de".into(), "Deutsch".into()),
        ("lv".into(), "Latviešu".into()),
    ];
    for language in files(directory).iter().filter_map(|path| read(path).ok()) {
        match languages
            .iter_mut()
            .find(|(code, _)| *code == language.code)
        {
            Some((code, _)) if is_included(code) => {}
            Some((_, name)) => *name = language.name,
            None => languages.push((language.code, language.name)),
        }
    }
    languages
}
