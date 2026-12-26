//! Language files under **General**: export them for translating and import them.

use super::*;
use crate::locale;
use form::Input;

const INCLUDED: &str = "The codes en, de and lv belong to the included languages. Use another one, for example de-own.";

/// The fields of the export. A selected language of one's own is continued.
fn fields(languages: &[(String, String)], selected: &str) -> Vec<Input> {
    let templates = templates(languages);
    let own = templates
        .iter()
        .position(|(code, _)| code == selected)
        .filter(|_| !locale::is_included(selected));
    let (code, name) = own.map_or_else(Default::default, |index| templates[index].clone());
    let mut choices = vec!["Empty translations".to_owned()];
    choices.extend(templates.into_iter().map(|(_, name)| name));
    vec![
        Input::Text("Name of the language, for example Français".into(), name),
        Input::Text("Short code, for example fr or de-own".into(), code),
        Input::Choice(
            "Start with".into(),
            choices,
            own.map_or(0, |index| index + 1),
        ),
    ]
}
/// English is the source of every text, so it cannot be a template.
fn templates(languages: &[(String, String)]) -> Vec<(String, String)> {
    languages
        .iter()
        .filter(|(code, _)| code != "en")
        .cloned()
        .collect()
}
fn validate(values: &[String]) -> Result<(), String> {
    let code = values[1].trim();
    if values[0].trim().is_empty() {
        Err("Enter a name for the language.".into())
    } else if !locale::valid_code(code) {
        Err("Enter a short code from letters, digits, - and _ with at most 32 characters.".into())
    } else if locale::is_included(code) {
        Err(INCLUDED.into())
    } else {
        Ok(())
    }
}
/// What was taken over from a language file.
fn summary(language: &locale::Language) -> String {
    let (translated, english) = language.coverage();
    let mut lines = vec![
        locale::text("{translated} texts are translated, {english} stay in English.")
            .replace("{translated}", &translated.to_string())
            .replace("{english}", &english.to_string()),
    ];
    for (count, line) in [
        (
            language.skipped,
            "{count} of them were skipped because words in curly braces are missing or were added.",
        ),
        (
            language.unknown,
            "{count} texts in the file are unknown and were ignored.",
        ),
    ] {
        if count > 0 {
            lines.push(locale::text(line).replace("{count}", &count.to_string()));
        }
    }
    lines.join("\n")
}

impl App {
    fn language_folder(&self) -> PathBuf {
        self.store.data.join("Languages")
    }
    pub(super) fn export_language(&mut self) -> Result<(), String> {
        let folder = self.language_folder();
        let languages = locale::languages(&folder);
        let Some(answer) = form::show_with(
            self.main,
            "Export language file",
            &locale::text(
                "The file contains every text of the program, in English and with room for yours.",
            ),
            vec![form::Page {
                name: "General",
                fields: fields(&languages, &self.settings.language),
            }],
            "Export",
            &validate,
        ) else {
            return Ok(());
        };
        let code = answer.values[1].trim();
        let Some(path) = shell::choose_new_file(
            self.main,
            &format!("DesktopPlus-{code}.json"),
            &locale::text("Language files"),
            "json",
        )?
        else {
            return Ok(());
        };
        self.write_language(&path, &languages, &answer.values)?;
        let file = path.display().to_string();
        form::status(
            control(self.main, dashboard::form_id(GENERAL)),
            &locale::text("Language file saved: {file}").replace("{file}", &file),
        );
        message(
            self.main,
            &locale::text("The language file is here:\n{file}\n\nOpen it with a text editor, for example Notepad. Write your translation between the quotation marks on the right. Leave the English text on the left and words in curly braces as they are. Then choose Import language file under General.")
                .replace("{file}", &file),
        );
        Ok(())
    }
    fn write_language(
        &self,
        path: &Path,
        languages: &[(String, String)],
        values: &[String],
    ) -> Result<(), String> {
        let templates = templates(languages);
        let template = values[2]
            .parse::<usize>()
            .ok()
            .and_then(|index| index.checked_sub(1))
            .and_then(|index| templates.get(index))
            .map(|(code, _)| code.as_str());
        let content = locale::export(
            values[1].trim(),
            values[0].trim(),
            template,
            &self.language_folder(),
        );
        crate::config::atomic_write(path, content.as_bytes()).map_err(|e| e.to_string())
    }
    pub(super) fn import_language(&mut self, path: &Path) -> Result<(), String> {
        let language = locale::read(path)?;
        if locale::is_included(&language.code) {
            return Err(INCLUDED.into());
        }
        // Windows does not distinguish the case of file names.
        let existing = locale::languages(&self.language_folder())
            .into_iter()
            .find(|(code, _)| code.eq_ignore_ascii_case(&language.code));
        if let Some((_, name)) = existing {
            let question =
                locale::text("The language \"{name}\" already exists. Replace it with this file?")
                    .replace("{name}", &name);
            if !confirm(self.main, &question) {
                return Ok(());
            }
        }
        let summary = self.use_language(language)?;
        message(self.main, &summary);
        Ok(())
    }
    /// Saves an imported language and selects it. Returns what was taken over.
    fn use_language(&mut self, language: locale::Language) -> Result<String, String> {
        crate::config::atomic_write(
            &self
                .language_folder()
                .join(format!("{}.json", language.code)),
            &serde_json::to_vec_pretty(&language.stored).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        self.settings.language = language.code.clone();
        self.preference_languages = locale::languages(&self.language_folder());
        let selected = self
            .preference_languages
            .iter()
            .position(|(code, _)| code == &self.settings.language)
            .unwrap_or(0);
        let page = control(self.main, dashboard::form_id(GENERAL));
        form::choices(
            page,
            0,
            self.preference_languages
                .iter()
                .map(|(_, name)| name.clone())
                .collect(),
            selected,
        );
        self.relabel();
        self.changed();
        let summary = summary(&language);
        form::status(page, summary.lines().next().unwrap_or_default());
        Ok(summary)
    }
}

#[cfg(test)]
#[path = "languages_tests.rs"]
mod tests;
