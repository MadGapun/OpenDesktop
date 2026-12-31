//! Saving layouts and switching between them, also without the main window: with
//! keys that work everywhere and with shortcuts on the desktop.
use super::*;
use crate::model::Layout;
use form::Input;

#[cfg(test)]
#[path = "layouts_tests.rs"]
mod tests;

pub(super) const NEXT_HOTKEY: i32 = 3;
/// The first layout has this number, the others follow.
pub(super) const FIRST_HOTKEY: i32 = 100;
/// The field for the next layout on the page for shortcuts.
const NEXT_KEYS: usize = 6;
/// The fields before those of the single layouts.
const SHORTCUT_FIELDS: usize = 9;

/// The shortcuts that are in use, with their numbers.
pub(super) fn hotkeys(settings: &Settings) -> Vec<(i32, String)> {
    if settings.layouts.is_empty() {
        // Without layouts the keys stay free for other programs.
        return Vec::new();
    }
    let next = &settings.global_shortcuts.next_layout_hotkey;
    std::iter::once((NEXT_HOTKEY, next))
        .chain((FIRST_HOTKEY..).zip(settings.layouts.iter().map(|layout| &layout.hotkey)))
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(id, value)| (id, value.clone()))
        .collect()
}
/// The part of the page for shortcuts that belongs to layouts.
pub(super) fn shortcut_fields(settings: &Settings) -> Vec<Input> {
    let mut fields = vec![
        Input::Text(
            "Next layout".into(),
            shown_shortcut(&settings.global_shortcuts.next_layout_hotkey),
        ),
        Input::Hint("Shows the next saved layout. After the last one comes the first.".into()),
        Input::Note(if settings.layouts.is_empty() {
            "Save a layout first, then you can give it its own keys here.".into()
        } else {
            "Keys for one layout. An empty field means no keys.".into()
        }),
    ];
    fields.extend(
        settings
            .layouts
            .iter()
            .map(|layout| Input::Text(layout.name.clone(), shown_shortcut(&layout.hotkey))),
    );
    fields
}
pub(super) fn read_shortcuts(settings: &mut Settings, values: &[String]) {
    settings.global_shortcuts.next_layout_hotkey = saved_shortcut(values[NEXT_KEYS].trim());
    for (layout, value) in settings
        .layouts
        .iter_mut()
        .zip(values.iter().skip(SHORTCUT_FIELDS))
    {
        layout.hotkey = saved_shortcut(value.trim());
    }
}
/// Asks the program that is already running to switch.
pub(super) fn ask_for(window: HWND, name: &str) -> bool {
    shell::request_layout(window, name)
}
fn arguments(name: &str, settings: Option<&Path>) -> String {
    let mut arguments = format!("--layout {}", shell::quoted(name));
    if let Some(path) = settings {
        arguments += &format!(" --settings {}", shell::quoted(&path.to_string_lossy()));
    }
    arguments
}
/// The name of the shortcut on the desktop. "Layout 1" is not called "Layout Layout 1".
fn shortcut_name(name: &str) -> String {
    let pattern = crate::locale::text("Layout {name}");
    let word = pattern.replace("{name}", "").trim().to_lowercase();
    let full = if name.to_lowercase().starts_with(&word) {
        name.to_owned()
    } else {
        pattern.replace("{name}", name)
    };
    crate::sort::sanitize(&full)
}

impl App {
    /// The layout that the panels on the screen belong to.
    pub(super) fn active_layout(&self) -> Option<usize> {
        self.layout_index(&self.settings.active_layout)
    }
    fn layout_index(&self, name: &str) -> Option<usize> {
        self.settings
            .layouts
            .iter()
            .position(|layout| layout.name.eq_ignore_ascii_case(name))
    }
    fn layout_choices(&self) -> Vec<(u16, String)> {
        let active = self.active_layout();
        self.settings
            .layouts
            .iter()
            .enumerate()
            .map(|(index, layout)| {
                let mut label = layout.name.clone();
                if active == Some(index) {
                    label.insert_str(0, "✓ ");
                }
                if !layout.hotkey.is_empty() {
                    label += &format!("\t{}", shown_shortcut(&layout.hotkey));
                }
                (1000 + index as u16, label)
            })
            .collect()
    }
    fn choose_layout(&self) -> Option<usize> {
        popup(self.main, None, &self.layout_choices()).map(|choice| (choice - 1000) as usize)
    }
    pub(super) fn layouts(&mut self) -> Result<(), String> {
        let mut items = vec![(1, "Save current layout…".into())];
        items.extend(self.layout_choices());
        if !self.settings.layouts.is_empty() {
            items.push((3, "Shortcut on the desktop…".into()));
            items.push((2, "Delete a layout…".into()));
        }
        match popup(self.main, None, &items) {
            Some(1) => {
                if let Some(values) = dialog::edit(
                    self.main,
                    "Save layout",
                    vec![Field::Text(
                        "Layout name".into(),
                        crate::locale::text("My layout"),
                    )],
                ) {
                    self.save_layout(values[0].clone());
                }
            }
            Some(2) => self.delete_layout(),
            Some(3) => {
                if let Some(index) = self.choose_layout() {
                    self.put_on_desktop(index, &shell::desktop())?;
                }
            }
            Some(choice) => self.load_layout((choice - 1000) as usize)?,
            None => {}
        }
        Ok(())
    }
    fn delete_layout(&mut self) {
        let Some(index) = self.choose_layout() else {
            return;
        };
        let Some(name) = self.settings.layouts.get(index).map(|layout| &layout.name) else {
            return;
        };
        let question = crate::locale::text(
            "Delete the saved layout \"{name}\"? Your panels and files stay as they are.",
        )
        .replace("{name}", name);
        if confirm(self.main, &question) {
            self.remove_layout(index);
        }
    }
    fn remove_layout(&mut self, index: usize) {
        let held = desktop_items::in_layouts(&self.settings);
        if self.active_layout() == Some(index) {
            self.settings.active_layout.clear();
        }
        self.settings.layouts.remove(index);
        self.return_layout_items(held);
        self.layouts_changed();
    }
    /// The panels as they are now.
    fn current_layout(&self, name: String) -> Layout {
        Layout {
            name,
            panels: self.settings.windows.clone(),
            appearance: self.settings.appearance.clone(),
            grid: self
                .settings
                .grid
                .clone()
                .filter(|grid| grid.active)
                .map(|grid| Grid {
                    before: Vec::new(),
                    ..grid
                }),
            panel_places: self.settings.panel_places.clone(),
            ..Layout::default()
        }
    }
    fn store_layout(&mut self, layout: Layout) {
        if let Some(index) = self.layout_index(&layout.name) {
            let existing = &mut self.settings.layouts[index];
            *existing = Layout {
                hotkey: std::mem::take(&mut existing.hotkey),
                extra: std::mem::take(&mut existing.extra),
                ..layout
            };
        } else {
            self.settings.layouts.push(layout);
        }
    }
    pub(super) fn save_layout(&mut self, name: String) {
        self.capture_geometry();
        let held = desktop_items::in_layouts(&self.settings);
        let layout = self.current_layout(name.clone());
        self.store_layout(layout);
        self.settings.active_layout = name;
        self.return_layout_items(held);
        self.layouts_changed();
    }
    /// After a layout was added or removed.
    fn layouts_changed(&mut self) {
        self.register_hotkeys();
        let shown = dashboard::active(self.main) == SHORTCUTS;
        self.reset_page(SHORTCUTS);
        if shown {
            if let Err(error) = self.open_preference(SHORTCUTS) {
                self.show_error(&error);
            }
        }
        self.changed();
    }
    /// Shows a layout as it was left. What was changed in the present one stays in it.
    /// Loading the present layout again brings back its saved state.
    pub(super) fn load_layout(&mut self, index: usize) -> Result<(), String> {
        if index >= self.settings.layouts.len() {
            return Ok(());
        }
        self.set_foreground(false);
        match self.active_layout() {
            Some(active) if active != index => {
                self.capture_geometry();
                // Panels opened with a click are folded, as when the program ends.
                self.fold_for_next_start();
                let name = self.settings.layouts[active].name.clone();
                let layout = self.current_layout(name);
                self.store_layout(layout);
            }
            // These panels would be gone, so they are kept in a backup.
            _ => self.backup("Before applying layout")?,
        }
        self.apply_layout(self.settings.layouts[index].clone())
    }
    pub(super) fn apply_layout(&mut self, layout: Layout) -> Result<(), String> {
        self.keep_layout_items();
        self.settings.windows = layout.panels;
        self.settings.appearance = layout.appearance;
        // The panels stay where the layout puts them. They are only kept in a
        // grid if they were in it when the layout was saved.
        self.settings.grid = layout
            .grid
            .or_else(|| self.settings.grid.take().map(Grid::stopped));
        if !layout.panel_places.is_empty() {
            self.settings.panel_places = layout.panel_places;
        }
        self.settings.active_layout = layout.name;
        self.hidden = false;
        self.reopen()
    }
    /// With keys or a shortcut. The layout that is already shown stays untouched, so
    /// pressing twice loses nothing.
    pub(super) fn switch_layout(&mut self, index: usize) -> Result<(), String> {
        let Some(name) = self.settings.layouts.get(index).map(|l| l.name.clone()) else {
            return Ok(());
        };
        if self.active_layout() == Some(index) {
            if self.hidden {
                self.toggle();
            }
            return Ok(());
        }
        self.load_layout(index)?;
        self.status(&crate::locale::text("{name} was loaded.").replace("{name}", &name));
        Ok(())
    }
    pub(super) fn next_layout(&mut self) -> Result<(), String> {
        let count = self.settings.layouts.len();
        if count == 0 {
            self.status(&crate::locale::text("There is no saved layout yet."));
            return Ok(());
        }
        let next = self.active_layout().map_or(0, |index| (index + 1) % count);
        self.switch_layout(next)
    }
    pub(super) fn switch_to_named(&mut self, name: &str) -> Result<(), String> {
        let Some(index) = self.layout_index(name) else {
            return Err(
                crate::locale::text("The layout \"{name}\" does not exist any more.")
                    .replace("{name}", name),
            );
        };
        self.switch_layout(index)
    }
    fn put_on_desktop(&mut self, index: usize, desktop: &Path) -> Result<(), String> {
        let Some(layout) = self.settings.layouts.get(index) else {
            return Ok(());
        };
        let own = Some(&self.store.path).filter(|path| **path != Store::new(None).path);
        let arguments = arguments(&layout.name, own.map(PathBuf::as_path));
        let name = shortcut_name(&layout.name);
        let target = desktop.join(format!("{name}.lnk"));
        let same = || shell::shortcut_target(&target).is_some_and(|t| t.arguments == arguments);
        if target.exists() && !same() {
            return Err(crate::locale::text("{file} already exists.")
                .replace("{file}", &target.display().to_string()));
        }
        let program = std::env::current_exe().map_err(|e| e.to_string())?;
        shell::create_shortcut(&program, &target, &arguments)?;
        self.status(
            &crate::locale::text("The shortcut \"{name}\" is on your desktop.")
                .replace("{name}", &name),
        );
        Ok(())
    }
}
