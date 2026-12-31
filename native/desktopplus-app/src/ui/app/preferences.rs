use super::*;
use form::Input;

const OPEN_SETTINGS_FOLDER: u16 = 3;
const IMPORT_LANGUAGE: u16 = 4;
const CHECK_UPDATES: u16 = 5;
const OTHER_VERSION: u16 = 6;
const EXPORT_LANGUAGE: u16 = 7;

#[cfg(test)]
#[path = "preferences_tests.rs"]
pub(super) mod tests;

/// The places of the two shortcuts that are always needed on their page. The lines
/// that explain them count as well.
const HIDE_KEYS: usize = 0;
const FRONT_KEYS: usize = 2;

fn validate(command: u16, values: &[String]) -> Result<(), String> {
    match command {
        SHORTCUTS => {
            let mut used = HashSet::new();
            for (index, value) in values.iter().enumerate() {
                let needed = [HIDE_KEYS, FRONT_KEYS].contains(&index);
                if !needed && value.trim().is_empty() {
                    continue;
                }
                let Some(keys) = hotkey(value) else {
                    return Err("Use a shortcut such as Ctrl + Alt + H.".into());
                };
                if !used.insert(keys) {
                    return Err("Each shortcut can only be used once.".into());
                }
            }
        }
        ARRANGE => {
            arrange::read(values, Grid::default())?;
        }
        _ => {}
    }
    Ok(())
}

impl App {
    pub(super) fn panel_layout_builder(&mut self, hwnd: usize) -> Result<(), String> {
        if let Some(index) = self.panel_index(hwnd) {
            if let Some(draft) = design::show(hwnd as _, &self.settings, Some(index)) {
                self.save_design(draft);
            }
        }
        Ok(())
    }
    pub(super) fn layout_builder(&mut self) -> Result<(), String> {
        if let Some(draft) = design::show(self.main, &self.settings, None) {
            self.save_design(draft);
            let editor = control(self.main, dashboard::form_id(THEMES));
            if !editor.is_null() {
                unsafe {
                    DestroyWindow(editor);
                }
                self.open_preference(THEMES)?;
            }
        }
        Ok(())
    }
    pub(super) fn save_design(&mut self, draft: Settings) {
        self.settings.appearance = draft.appearance;
        for panel in &mut self.settings.windows {
            if let Some(updated) = draft.windows.iter().find(|p| p.panel_id == panel.panel_id) {
                panel.header_style = updated.header_style;
                panel.appearance_overrides = updated.appearance_overrides.clone();
                panel.preset_name = updated.preset_name.clone();
                panel.picture = updated.picture.clone();
                layout_builder::copy_legacy(panel, updated);
            }
        }
        self.apply_theme();
        for hwnd in self.windows.keys().copied().collect::<Vec<_>>() {
            self.refresh(hwnd);
        }
        self.keep_pictures();
        self.changed();
    }
    /// Copies chosen pictures into the program's data. The original can be moved
    /// afterwards, for example by sorting the desktop.
    fn keep_pictures(&self) {
        let folder = self.store.data.join("Pictures");
        let mut asked = Vec::new();
        for panel in &self.settings.windows {
            if let Some(picture) = panel.picture.as_ref().filter(|p| p.shown()) {
                let path = PathBuf::from(&picture.path);
                if !path.starts_with(&folder) && !asked.contains(&path) {
                    backdrop::keep(self.main, path.clone(), folder.clone());
                    asked.push(path);
                }
            }
        }
    }
    pub(super) fn pictures_kept(&mut self) {
        let mut changed = false;
        for (from, to) in backdrop::kept() {
            for panel in &mut self.settings.windows {
                if let Some(picture) = &mut panel.picture {
                    if Path::new(&picture.path) == from {
                        picture.path = to.to_string_lossy().into_owned();
                        changed = true;
                    }
                }
            }
        }
        if changed {
            for (hwnd, window) in &self.windows {
                if let Some(panel) = self
                    .settings
                    .windows
                    .iter()
                    .find(|panel| panel.panel_id == window.id)
                {
                    backdrop::set(*hwnd as _, panel.picture.as_ref());
                }
            }
            self.changed();
        }
    }

    pub(super) fn open_preference(&mut self, command: u16) -> Result<(), String> {
        self.leave_guides();
        if command == AUTO_SORT {
            let page = control(self.main, dashboard::form_id(AUTO_SORT));
            if page.is_null() {
                sort_rules::embed(self.main, &self.settings.desktop_auto_sort)?;
            } else {
                sort_rules::refresh(page, &self.settings.desktop_auto_sort);
            }
            dashboard::select(self.main, AUTO_SORT);
            sort_rules::busy(
                control(self.main, dashboard::form_id(AUTO_SORT)),
                self.sorting,
            );
            return Ok(());
        }
        if command == THEMES {
            if control(self.main, dashboard::form_id(THEMES)).is_null() {
                design::embed(self.main, &self.settings)?;
            }
            dashboard::select(self.main, THEMES);
            return Ok(());
        }
        if control(self.main, dashboard::form_id(command)).is_null() {
            let (title, fields) = match command {
                GENERAL => {
                    self.preference_languages =
                        crate::locale::languages(&self.store.data.join("Languages"));
                    let language = self
                        .preference_languages
                        .iter()
                        .position(|(code, _)| code == &self.settings.language)
                        .unwrap_or(0);
                    (
                        "General",
                        vec![
                            Input::Choice(
                                "Language".into(),
                                self.preference_languages
                                    .iter()
                                    .map(|(_, name)| name.clone())
                                    .collect(),
                                language,
                            ),
                            Input::Check(
                                "Start with Windows".into(),
                                self.settings.start_with_windows,
                            ),
                            Input::Choice(
                                "When closing the main window".into(),
                                vec!["Minimize to tray".into(), "Exit".into()],
                                usize::from(self.settings.close_behavior == "Exit"),
                            ),
                            Input::Check(
                                "Automatically install updates".into(),
                                self.settings.auto_check_updates,
                            ),
                            Input::Check(
                                "Double-click on the empty desktop folds opened panels".into(),
                                self.settings.fold_on_desktop_double_click,
                            ),
                            Input::Action("Check for updates now".into(), CHECK_UPDATES),
                            Input::Action("Use another version…".into(), OTHER_VERSION),
                            Input::Action("Import language file…".into(), IMPORT_LANGUAGE),
                            Input::Action("Export language file…".into(), EXPORT_LANGUAGE),
                            Input::Action("Open settings folder".into(), OPEN_SETTINGS_FOLDER),
                            Input::Action("Show introduction".into(), INTRODUCTION),
                            Input::Action("Open assistant".into(), ASSISTANT),
                            Input::Action("Exit DesktopPlus".into(), EXIT),
                        ],
                    )
                }
                SHORTCUTS => (
                    "Keyboard shortcuts",
                    vec![
                        Input::Text(
                            "Show / hide panels".into(),
                            shown_shortcut(&self.settings.global_shortcuts.hide_panels_hotkey),
                        ),
                        Input::Hint("Hides all panels. The next press shows them again.".into()),
                        Input::Text(
                            "Bring panels to the front".into(),
                            shown_shortcut(
                                &self.settings.global_shortcuts.foreground_panels_hotkey,
                            ),
                        ),
                        Input::Hint("Short press: the panels stay in front of all windows.".into()),
                        Input::Hint("Press again or click another window: they go back.".into()),
                        Input::Hint("Hold: they are in front until you let go.".into()),
                    ]
                    .into_iter()
                    .chain(layouts::shortcut_fields(&self.settings))
                    .collect(),
                ),
                HELP => ("Help and about", help::fields()),
                ARRANGE => (
                    "Arrange panels",
                    arrange::fields(self.settings.grid.as_ref().unwrap_or(&Grid::default())),
                ),
                _ => return Ok(()),
            };
            let accept = if command == ARRANGE {
                "Arrange"
            } else {
                "Save"
            };
            form::embed(self.main, command, title, fields, accept, move |values| {
                validate(command, values)
            })?;
        }
        dashboard::select(self.main, command);
        if command == GENERAL {
            let status = if self.updater.status.is_empty() {
                format!("{} {}", crate::APP_NAME, env!("DESKTOPPLUS_VERSION"))
            } else {
                self.updater.status.clone()
            };
            form::status(control(self.main, dashboard::form_id(GENERAL)), &status);
        }
        if command == ARRANGE {
            let page = control(self.main, dashboard::form_id(ARRANGE));
            form::status(page, self.grid_status());
        }
        Ok(())
    }

    pub(super) fn save_preference(
        &mut self,
        command: u16,
        answer: form::Answer,
    ) -> Result<(), String> {
        if let Some(action) = answer.action {
            return if command == HELP {
                self.help_action(action)
            } else {
                self.preference_action(action)
            };
        }
        if command == THEMES {
            let draft = design::saved(control(self.main, dashboard::form_id(THEMES)))?;
            self.save_design(draft);
            return Ok(());
        }
        let values = answer.values;
        validate(command, &values)?;
        if command == ARRANGE {
            return self.arrange_from_page(&values);
        }
        match command {
            GENERAL => {
                let startup = values[1] == "1";
                if startup != self.settings.start_with_windows {
                    shell::startup(startup)?;
                }
                self.settings.language = self.preference_languages[values[0]
                    .parse::<usize>()
                    .unwrap_or(0)
                    .min(self.preference_languages.len() - 1)]
                .0
                .clone();
                self.settings.start_with_windows = startup;
                self.settings.close_behavior =
                    if values[2] == "1" { "Exit" } else { "Minimize" }.into();
                let auto_updates = values[3] == "1";
                if auto_updates != self.settings.auto_check_updates {
                    self.settings.auto_check_updates = auto_updates;
                    self.configure_updates();
                }
                self.settings.fold_on_desktop_double_click = values[4] == "1";
                self.relabel();
            }
            SHORTCUTS => {
                let shortcuts = &mut self.settings.global_shortcuts;
                shortcuts.hide_panels_hotkey = saved_shortcut(&values[HIDE_KEYS]);
                shortcuts.foreground_panels_hotkey = saved_shortcut(&values[FRONT_KEYS]);
                layouts::read_shortcuts(&mut self.settings, &values);
                if let Some(problem) = self.register_hotkeys() {
                    self.changed();
                    form::status(control(self.main, dashboard::form_id(command)), &problem);
                    return Ok(());
                }
            }
            _ => return Ok(()),
        }
        self.changed();
        form::status(control(self.main, dashboard::form_id(command)), "Saved.");
        Ok(())
    }

    fn preference_action(&mut self, action: u16) -> Result<(), String> {
        match action {
            CHECK_UPDATES => self.check_updates(true)?,
            OTHER_VERSION => self.other_version()?,
            OPEN_SETTINGS_FOLDER => {
                if let Some(parent) = self.store.path.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                    shell::open(self.main, parent)?;
                }
            }
            IMPORT_LANGUAGE => {
                if let Some(path) = shell::choose_path(self.main, false)? {
                    self.import_language(&path)?;
                }
            }
            EXPORT_LANGUAGE => self.export_language()?,
            command => self.command(self.main as usize, command)?,
        }
        Ok(())
    }
}
