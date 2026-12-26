use super::*;
use crate::model::SortRule;
use form::Input;
use sort_rules::Action;

fn parse_rule(original: &SortRule, values: &[String]) -> Result<SortRule, String> {
    let [name, kind, extensions, target, enabled] = values else {
        return Err("Invalid rule fields.".into());
    };
    if name.trim().is_empty() {
        return Err("Enter a rule name.".into());
    }
    let target = target.trim();
    if target.is_empty()
        || matches!(target, "." | "..")
        || target.ends_with('.')
        || target
            .chars()
            .any(|ch| ch.is_control() || "<>:\"/\\|?*".contains(ch))
    {
        return Err(
            "Enter a target panel name without path separators or special filename characters."
                .into(),
        );
    }
    let mut rule = original.clone();
    if name.trim() != original.label() {
        rule.rule_name = name.trim().into();
    }
    rule.target_panel_name = target.into();
    rule.enabled = enabled == "1";
    rule.match_folders = kind == "1";
    rule.catch_all = kind == "2";
    if !matches!(kind.as_str(), "0" | "1" | "2") {
        return Err("Choose a rule type.".into());
    }
    rule.extensions.clear();
    if kind == "0" {
        rule.extensions = rule_editor::parse_extensions(extensions)?;
    }
    Ok(rule)
}

/// Uses a folder of its own within the chosen one. Restore points list every
/// file in it, which should not include files that have never been sorted.
fn storage_in(chosen: &Path, desktop: &Path, known: &[PathBuf]) -> Result<PathBuf, String> {
    if known.iter().any(|storage| storage == chosen) {
        return Ok(chosen.to_owned());
    }
    if chosen.starts_with(desktop) {
        return Err("Choose a folder outside the desktop.".into());
    }
    Ok(chosen.join("DesktopPlus"))
}

impl App {
    pub(super) fn sort_rule_action(&mut self, action: Action) -> Result<(), String> {
        let page = control(self.main, dashboard::form_id(AUTO_SORT));
        match action {
            Action::Add => self.edit_sort_rule(None)?,
            Action::Edit(id) => self.edit_sort_rule(Some(&id))?,
            Action::Toggle(id) => {
                if let Some(rule) = self
                    .settings
                    .desktop_auto_sort
                    .rules
                    .iter_mut()
                    .find(|rule| rule.rule_id == id)
                {
                    rule.enabled = !rule.enabled;
                    self.changed();
                    sort_rules::refresh(page, &self.settings.desktop_auto_sort);
                    sort_rules::status(
                        page,
                        "Rule saved. Previously sorted files stay where they are.",
                    );
                }
            }
            Action::Delete(id) => {
                let Some(index) = self
                    .settings
                    .desktop_auto_sort
                    .rules
                    .iter()
                    .position(|rule| rule.rule_id == id)
                else {
                    return Ok(());
                };
                let prompt = crate::locale::text(
                    "Delete rule \"{name}\"? Files and panels will stay where they are.",
                )
                .replace(
                    "{name}",
                    &self.settings.desktop_auto_sort.rules[index].label(),
                );
                if unsafe {
                    MessageBoxW(
                        self.main,
                        wide(prompt).as_ptr(),
                        wide(crate::locale::text("Delete rule")).as_ptr(),
                        MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
                    )
                } == IDYES
                {
                    self.settings.desktop_auto_sort.rules.remove(index);
                    self.changed();
                    sort_rules::refresh(page, &self.settings.desktop_auto_sort);
                    sort_rules::status(page, "Rule deleted. Files and panels were kept.");
                }
            }
            Action::Automatic(enabled) => {
                self.settings.desktop_auto_sort.auto_sort_enabled = enabled;
                self.configure();
                self.changed();
                sort_rules::refresh(page, &self.settings.desktop_auto_sort);
                sort_rules::status(
                    page,
                    if enabled {
                        "New desktop items will be sorted automatically."
                    } else {
                        "Automatic sorting is off. You can still sort manually."
                    },
                );
            }
            Action::Sort => self.sort_desktop()?,
            Action::Storage => self.choose_storage()?,
            Action::Test => {
                if let Some(answer) = form::show_with(
                    self.main,
                    "Test a filename",
                    &crate::locale::text("Preview only. No files are moved."),
                    vec![form::Page {
                        name: "Test a filename",
                        fields: vec![
                            Input::Text(
                                "Filename, for example invoice.pdf".into(),
                                crate::locale::text("invoice.pdf"),
                            ),
                            Input::Check("This is a folder".into(), false),
                        ],
                    }],
                    "Test",
                    &|values| {
                        if values[0].trim().is_empty() {
                            Err("Enter a filename to test.".into())
                        } else {
                            Ok(())
                        }
                    },
                ) {
                    let name = answer.values[0].trim();
                    let result = match crate::sort::matching_rule(&self.settings.desktop_auto_sort.rules, Path::new(name), answer.values[1] == "1") {
                        Some(rule) => crate::locale::text("{file} → {target}\nMatched rule: {rule}\n\nPreview only. No files were moved.")
                            .replace("{file}", name).replace("{target}", &rule.target_panel_name).replace("{rule}", &rule.label()),
                        None => crate::locale::text("No enabled rule matches this item. It would stay on the desktop.\n\nPreview only. No files were moved."),
                    };
                    unsafe {
                        MessageBoxW(
                            self.main,
                            wide(result).as_ptr(),
                            wide(crate::locale::text("Test result")).as_ptr(),
                            MB_OK | MB_ICONINFORMATION,
                        );
                    }
                }
            }
        }
        Ok(())
    }

    fn choose_storage(&mut self) -> Result<(), String> {
        let current = self.settings.storages().remove(0);
        let standard = crate::config::sort_storage();
        let mut items = vec![
            (
                1,
                crate::locale::text("Open {folder}")
                    .replace("{folder}", &current.to_string_lossy()),
            ),
            (2, "Choose another folder…".into()),
        ];
        if current != standard {
            items.push((3, "Use the standard folder".into()));
        }
        let folder = match popup(self.main, None, &items) {
            Some(1) => {
                std::fs::create_dir_all(&current).map_err(|error| error.to_string())?;
                return shell::open(self.main, &current);
            }
            Some(2) => match shell::choose_folder(self.main)? {
                Some(chosen) => storage_in(&chosen, &shell::desktop(), &self.settings.storages())?,
                None => return Ok(()),
            },
            Some(3) => standard,
            _ => return Ok(()),
        };
        if folder == current {
            return Ok(());
        }
        let question = crate::locale::text(
            "New files will be sorted into this folder:\n{folder}\n\nNothing is moved. Files sorted before stay where they are, and their panels get another tab for them. Continue?",
        )
        .replace("{folder}", &folder.to_string_lossy());
        if !confirm(self.main, &question) {
            return Ok(());
        }
        std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
        self.backup("Before changing the storage location")?;
        for shown in self.settings.use_storage(&folder) {
            std::fs::create_dir_all(shown).map_err(|error| error.to_string())?;
        }
        self.reopen()
    }

    fn edit_sort_rule(&mut self, id: Option<&str>) -> Result<(), String> {
        let original = match id {
            Some(id) => match self
                .settings
                .desktop_auto_sort
                .rules
                .iter()
                .find(|rule| rule.rule_id == id)
            {
                Some(rule) => rule.clone(),
                None => return Ok(()),
            },
            None => SortRule::default(),
        };
        if let Some(values) = rule_editor::show(
            self.main,
            &original,
            &self.settings.windows,
            id.is_some(),
            &|values| parse_rule(&original, values).map(|_| ()),
        ) {
            let rule = parse_rule(&original, &values)?;
            let saved_id = rule.rule_id.clone();
            if let Some(index) = self
                .settings
                .desktop_auto_sort
                .rules
                .iter()
                .position(|entry| entry.rule_id == rule.rule_id)
            {
                self.settings.desktop_auto_sort.rules[index] = rule;
            } else {
                self.settings.desktop_auto_sort.rules.push(rule);
            }
            self.changed();
            let page = control(self.main, dashboard::form_id(AUTO_SORT));
            sort_rules::refresh(page, &self.settings.desktop_auto_sort);
            sort_rules::select_rule(page, &saved_id);
            sort_rules::status(
                page,
                "Rule saved. Previously sorted files stay where they are.",
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn values(kind: &str, extensions: &str, target: &str) -> Vec<String> {
        [" My PDFs ", kind, extensions, target, "1"]
            .map(str::to_owned)
            .to_vec()
    }
    #[test]
    fn normalizes_extensions_and_preserves_identity_and_unknown_settings() {
        let mut original = crate::model::default_rules().remove(4);
        original
            .extra
            .insert("FutureOption".into(), serde_json::json!(true));
        let parsed = parse_rule(&original, &values("0", "PDF, .pdf; *.PNG jpg", " Work ")).unwrap();
        assert_eq!(parsed.extensions, [".pdf", ".png", ".jpg"]);
        assert_eq!(parsed.rule_name, "My PDFs");
        assert_eq!(parsed.target_panel_name, "Work");
        assert_eq!(parsed.rule_id, original.rule_id);
        assert!(parsed.is_built_in);
        assert_eq!(parsed.extra, original.extra);
    }
    #[test]
    fn included_rules_follow_the_language_until_they_are_renamed() {
        let directory = std::env::temp_dir().join(crate::model::new_id());
        crate::locale::configure("de", &directory);
        let rules = crate::model::default_rules();
        let labels: Vec<_> = rules.iter().map(SortRule::label).collect();
        let mut values = values("0", "pdf", "Documents");
        values[0] = rules[4].label();
        let saved = parse_rule(&rules[4], &values).unwrap();
        values[0] = "Papiere".into();
        let renamed = parse_rule(&rules[4], &values).unwrap();
        crate::locale::configure("en", &directory);
        assert_eq!(
            labels,
            [
                "Ordner",
                "Bilder",
                "Videos",
                "Audio",
                "Dokumente",
                "Archive",
                "Installer",
                "Verknüpfungen",
                "Code",
                "Sonstige"
            ]
        );
        // Saving without a new name keeps the stored one, so the language can change.
        assert_eq!(saved.rule_name, "Documents");
        assert_eq!(saved.target_panel_name, "Documents");
        assert_eq!(
            (renamed.rule_name.as_str(), renamed.label().as_str()),
            ("Papiere", "Papiere")
        );
    }
    #[test]
    fn rejects_empty_names_destinations_and_invalid_extensions() {
        let rule = SortRule::default();
        for target in [
            "",
            " ",
            "..",
            ".",
            "../Documents",
            "C:\\Docs",
            "Docs.",
            "a\nb",
        ] {
            assert!(
                parse_rule(&rule, &values("0", "pdf", target)).is_err(),
                "{target}"
            );
        }
        for extensions in ["", ".", "*", "*.a*", "tar.gz", "a/b", "..pdf", "pdf:"] {
            assert!(
                parse_rule(&rule, &values("0", extensions, "Documents")).is_err(),
                "{extensions}"
            );
        }
        let mut input = values("0", "pdf", "Documents");
        input[0] = " ".into();
        assert!(parse_rule(&rule, &input).is_err());
    }
    #[test]
    fn rule_types_are_exclusive_and_clear_unused_extensions() {
        let original = SortRule {
            match_folders: true,
            catch_all: true,
            ..SortRule::default()
        };
        let folders = parse_rule(&original, &values("1", "ignored", "Folders")).unwrap();
        assert!(folders.match_folders && !folders.catch_all && folders.extensions.is_empty());
        let fallback = parse_rule(&original, &values("2", "ignored", "Other")).unwrap();
        assert!(!fallback.match_folders && fallback.catch_all && fallback.extensions.is_empty());
        let extension = parse_rule(&original, &values("0", "pdf", "PDFs")).unwrap();
        assert!(!extension.match_folders && !extension.catch_all);
    }
}
