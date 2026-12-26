use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
mod appearance;
pub use appearance::*;

pub fn new_id() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    format!(
        "{:x}-{:x}-{:x}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Tab {
    pub tab_id: String,
    pub tab_name: String,
    pub panel_type: String,
    pub folder_path: String,
    pub default_folder_path: String,
    pub is_hidden: bool,
    pub show_hidden: bool,
    pub show_file_extensions: bool,
    pub open_folders_externally: bool,
    pub open_items_on_single_click: bool,
    pub view_mode: String,
    pub pinned_items: Vec<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
impl Default for Tab {
    fn default() -> Self {
        Self {
            tab_id: new_id(),
            tab_name: "Folder".into(),
            panel_type: "Folder".into(),
            folder_path: String::new(),
            default_folder_path: String::new(),
            is_hidden: false,
            show_hidden: true,
            show_file_extensions: true,
            open_folders_externally: false,
            open_items_on_single_click: false,
            view_mode: "details".into(),
            pinned_items: Vec::new(),
            extra: Map::new(),
        }
    }
}
impl Tab {
    pub fn folder(path: &Path) -> Self {
        let path_string = path.to_string_lossy().into_owned();
        Self {
            tab_name: path
                .file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned(),
            folder_path: path_string.clone(),
            default_folder_path: path_string,
            ..Self::default()
        }
    }
    pub fn pinned(&self) -> bool {
        self.panel_type.eq_ignore_ascii_case("List")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Panel {
    pub panel_id: String,
    pub panel_title: String,
    pub panel_type: String,
    pub folder_path: String,
    pub default_folder_path: String,
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    pub expanded_height: f64,
    pub zoom: f64,
    pub is_collapsed: bool,
    pub is_hidden: bool,
    pub show_hidden: bool,
    pub show_file_extensions: bool,
    pub open_folders_externally: bool,
    pub open_items_on_single_click: bool,
    pub view_mode: String,
    pub pinned_items: Vec<String>,
    pub tabs: Option<Vec<Tab>>,
    pub active_tab_index: usize,
    pub preset_name: String,
    pub header_style: Option<HeaderStyle>,
    pub appearance_overrides: AppearanceOverrides,
    #[serde(rename = "BackgroundPicture", skip_serializing_if = "Option::is_none")]
    pub picture: Option<Picture>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            panel_id: new_id(),
            panel_title: "DesktopPlus".into(),
            panel_type: "Folder".into(),
            folder_path: String::new(),
            default_folder_path: String::new(),
            left: 100.0,
            top: 100.0,
            width: 440.0,
            height: 400.0,
            expanded_height: 400.0,
            zoom: 1.0,
            is_collapsed: false,
            is_hidden: false,
            show_hidden: true,
            show_file_extensions: true,
            open_folders_externally: false,
            open_items_on_single_click: false,
            view_mode: "details".into(),
            pinned_items: Vec::new(),
            tabs: None,
            active_tab_index: 0,
            preset_name: String::new(),
            header_style: None,
            appearance_overrides: AppearanceOverrides::default(),
            picture: None,
            extra: Map::new(),
        }
    }
}
impl Panel {
    pub fn folder(path: &Path) -> Self {
        let tab = Tab::folder(path);
        Self {
            panel_title: tab.tab_name.clone(),
            folder_path: tab.folder_path.clone(),
            default_folder_path: tab.default_folder_path.clone(),
            tabs: Some(vec![tab]),
            ..Self::default()
        }
    }
    pub fn normalize(&mut self) {
        if self.panel_id.is_empty() {
            self.panel_id = new_id();
        }
        if !self.width.is_finite() || self.width < 220.0 {
            self.width = 440.0;
        }
        if !self.height.is_finite() || self.height < if self.is_collapsed { 32.0 } else { 80.0 } {
            self.height = if self.is_collapsed { 48.0 } else { 400.0 };
        }
        if !self.expanded_height.is_finite() || self.expanded_height < 160.0 {
            self.expanded_height = self.height.max(400.0);
        }
        if !self.left.is_finite() {
            self.left = 100.0;
        }
        if !self.top.is_finite() {
            self.top = 100.0;
        }
        self.zoom = if self.zoom.is_finite() {
            self.zoom.clamp(0.7, 2.0)
        } else {
            1.0
        };
        self.width = self.width.min(10000.0);
        self.height = self.height.min(10000.0);
        if self.tabs.as_ref().is_none_or(Vec::is_empty) {
            self.tabs = Some(vec![Tab {
                tab_name: self.panel_title.clone(),
                panel_type: self.panel_type.clone(),
                folder_path: self.folder_path.clone(),
                default_folder_path: self.default_folder_path.clone(),
                show_hidden: self.show_hidden,
                show_file_extensions: self.show_file_extensions,
                open_folders_externally: self.open_folders_externally,
                open_items_on_single_click: self.open_items_on_single_click,
                view_mode: self.view_mode.clone(),
                pinned_items: self.pinned_items.clone(),
                extra: self.extra.clone(),
                ..Tab::default()
            }]);
        }
        let tabs = self.tabs.as_mut().unwrap();
        for tab in tabs.iter_mut() {
            if tab.tab_id.is_empty() {
                tab.tab_id = new_id();
            }
            for path in [&mut tab.folder_path, &mut tab.default_folder_path] {
                if !path.is_empty() && tab.panel_type.eq_ignore_ascii_case("Folder") {
                    if let Ok(absolute) = std::path::absolute(&*path) {
                        *path = absolute.to_string_lossy().replace('/', "\\");
                    }
                }
            }
        }
        self.ensure_visible_active_tab();
    }
    pub fn visible_tab_indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.tabs
            .as_ref()
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(index, tab)| (!tab.is_hidden).then_some(index))
    }
    pub fn ensure_visible_active_tab(&mut self) {
        let tabs = self.tabs.as_ref().unwrap();
        self.active_tab_index = self.active_tab_index.min(tabs.len() - 1);
        if tabs[self.active_tab_index].is_hidden {
            if let Some(index) = tabs.iter().position(|tab| !tab.is_hidden) {
                self.active_tab_index = index;
            }
        }
    }
    pub fn hidden(&self) -> bool {
        self.is_hidden || self.visible_tab_indices().next().is_none()
    }
    pub fn active(&self) -> &Tab {
        &self.tabs.as_ref().unwrap()[self.active_tab_index]
    }
    pub fn active_mut(&mut self) -> &mut Tab {
        &mut self.tabs.as_mut().unwrap()[self.active_tab_index]
    }
    /// Whether a tab shows files from an earlier storage folder, but none shows
    /// the same category in the current one.
    fn left_storage(&self, storages: &[PathBuf]) -> bool {
        let shows = |path: &Path| {
            self.tabs
                .iter()
                .flatten()
                .any(|tab| !tab.pinned() && same_path(Path::new(&tab.default_folder_path), path))
        };
        self.tabs.iter().flatten().any(|tab| {
            let folder = Path::new(&tab.default_folder_path);
            let (Some(parent), Some(category)) = (folder.parent(), folder.file_name()) else {
                return false;
            };
            !tab.pinned()
                && storages[1..]
                    .iter()
                    .any(|storage| same_path(storage, parent))
                && !shows(&storages[0].join(category))
        })
    }
    fn follow_storage(&mut self, storages: &[PathBuf], shown: &mut Vec<PathBuf>) {
        let active = self.active().tab_id.clone();
        let mut tabs: Vec<Tab> = Vec::new();
        for tab in self.tabs.take().unwrap_or_default() {
            let category = storages.iter().find_map(|storage| {
                if tab.pinned() {
                    return None;
                }
                let folder = Path::new(&tab.default_folder_path);
                folder
                    .parent()
                    .filter(|parent| same_path(parent, storage))
                    .and(folder.file_name())
            });
            let Some(category) = category else {
                tabs.push(tab);
                continue;
            };
            let current = storages[0].join(category);
            let known = |tabs: &[Tab], path: &Path| {
                tabs.iter()
                    .any(|tab| same_path(Path::new(&tab.default_folder_path), path))
            };
            if known(&tabs, &current) {
                // Handled together with the first tab of this category.
                continue;
            }
            let mut first = tab.clone();
            first.folder_path = current.to_string_lossy().into_owned();
            first.default_folder_path = first.folder_path.clone();
            tabs.push(first);
            shown.push(current);
            for earlier in storages[1..].iter().map(|storage| storage.join(category)) {
                let filled =
                    std::fs::read_dir(&earlier).is_ok_and(|mut entries| entries.next().is_some());
                if filled && !known(&tabs, &earlier) {
                    let mut old = tab.clone();
                    old.tab_id = new_id();
                    old.tab_name = format!(
                        "{} ({})",
                        category.to_string_lossy(),
                        crate::locale::text("earlier files")
                    );
                    old.folder_path = earlier.to_string_lossy().into_owned();
                    old.default_folder_path = old.folder_path.clone();
                    tabs.push(old);
                }
            }
        }
        self.active_tab_index = tabs
            .iter()
            .position(|tab| tab.tab_id == active)
            .unwrap_or(0);
        self.tabs = Some(tabs);
        self.synchronize();
    }
    pub fn synchronize(&mut self) {
        let tab = self.active().clone();
        self.folder_path = tab.folder_path;
        self.default_folder_path = tab.default_folder_path;
        self.panel_type = tab.panel_type;
        self.pinned_items = tab.pinned_items;
        self.show_hidden = tab.show_hidden;
        self.show_file_extensions = tab.show_file_extensions;
        self.open_folders_externally = tab.open_folders_externally;
        self.open_items_on_single_click = tab.open_items_on_single_click;
        self.view_mode = tab.view_mode;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HeaderStyle {
    Pills,
    Segmented,
    TwoRows,
    Floating,
    #[default]
    #[serde(other)]
    Line,
}
impl HeaderStyle {
    pub const ALL: [Self; 5] = [
        Self::Line,
        Self::Pills,
        Self::Segmented,
        Self::TwoRows,
        Self::Floating,
    ];
    pub fn caption(self) -> &'static str {
        match self {
            Self::Line => "Clear line",
            Self::Pills => "Compact pills",
            Self::Segmented => "Centered switch",
            Self::TwoRows => "Two rows",
            Self::Floating => "Floating center",
        }
    }
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|style| *style == self)
            .unwrap_or(0)
    }
    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or_default()
    }
    pub fn captions() -> Vec<String> {
        Self::ALL
            .iter()
            .map(|style| style.caption().into())
            .collect()
    }
    pub fn panel_captions() -> Vec<String> {
        std::iter::once("Inherit from theme".into())
            .chain(Self::captions())
            .collect()
    }
    pub fn height(self, collapsed: bool) -> i32 {
        if collapsed {
            return 48;
        }
        match self {
            Self::TwoRows => 88,
            Self::Floating => 64,
            _ => 48,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Theme {
    pub header_style: HeaderStyle,
    pub header_alignment: HeaderAlignment,
    pub glass_mode: GlassMode,
    pub glass_opacity: u8,
    pub rounded_corners: bool,
    pub header_controls: HeaderControls,
    pub background_color: String,
    pub header_color: String,
    pub accent_color: String,
    pub text_color: String,
    pub muted_text_color: String,
    pub font_family: String,
    pub item_font_size: f64,
    pub title_font_size: f64,
    pub background_opacity: f64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            header_style: HeaderStyle::default(),
            header_alignment: HeaderAlignment::default(),
            glass_mode: GlassMode::default(),
            glass_opacity: 72,
            rounded_corners: true,
            header_controls: HeaderControls::default(),
            background_color: "#11151F".into(),
            header_color: "#1B2231".into(),
            accent_color: "#A5B4FC".into(),
            text_color: "#EFF2FA".into(),
            muted_text_color: "#9CA9BD".into(),
            font_family: "Segoe UI Variable Text".into(),
            item_font_size: 15.0,
            title_font_size: 16.0,
            background_opacity: 1.0,
            extra: Map::new(),
        }
    }
}

/// How all panels are arranged together. Sizes are for a scaling of 100 %.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct PanelGrid {
    pub fold: bool,
    pub gap: i32,
    pub width: i32,
    /// 0 for as many as needed.
    pub columns: usize,
    pub by_row: bool,
    pub from_right: bool,
    pub from_bottom: bool,
    /// Panels return to the grid after every change.
    pub keep: bool,
    /// Identifiers of the panels, first cell first.
    pub order: Vec<String>,
}
impl Default for PanelGrid {
    fn default() -> Self {
        Self {
            fold: true,
            gap: 8,
            width: 300,
            columns: 0,
            by_row: false,
            // Windows puts the desktop icons on the left.
            from_right: true,
            from_bottom: false,
            keep: true,
            order: Vec::new(),
        }
    }
}
impl PanelGrid {
    /// Top left, top right, bottom left, bottom right.
    pub fn corner(&self) -> usize {
        usize::from(self.from_right) + 2 * usize::from(self.from_bottom)
    }
    pub fn set_corner(&mut self, corner: usize) {
        self.from_right = corner % 2 == 1;
        self.from_bottom = corner >= 2;
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Layout {
    pub name: String,
    pub panels: Vec<Panel>,
    pub appearance: Theme,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panel_grid: Option<PanelGrid>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct SortRule {
    pub rule_id: String,
    pub enabled: bool,
    pub is_built_in: bool,
    pub match_folders: bool,
    pub catch_all: bool,
    pub rule_name: String,
    pub target_panel_name: String,
    pub extensions: Vec<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
impl Default for SortRule {
    fn default() -> Self {
        Self {
            rule_id: new_id(),
            enabled: true,
            is_built_in: false,
            match_folders: false,
            catch_all: false,
            rule_name: String::new(),
            target_panel_name: String::new(),
            extensions: Vec::new(),
            extra: Map::new(),
        }
    }
}
impl SortRule {
    /// The visible name. Included rules follow the language until they are renamed.
    /// The stored name and the target folder stay the same.
    pub fn label(&self) -> String {
        let included = self.is_built_in
            && default_rules()
                .iter()
                .any(|rule| rule.rule_id == self.rule_id && rule.rule_name == self.rule_name);
        if !included {
            return self.rule_name.clone();
        }
        // "Shortcuts" also means keyboard shortcuts, so the rule has its own phrase.
        let phrase = format!("Rule: {}", self.rule_name);
        let label = crate::locale::text(&phrase);
        if label == phrase {
            crate::locale::text(&self.rule_name)
        } else {
            label
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct AutoSort {
    pub auto_sort_enabled: bool,
    pub rules: Vec<SortRule>,
}
impl Default for AutoSort {
    fn default() -> Self {
        Self {
            auto_sort_enabled: false,
            rules: default_rules(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Shortcuts {
    pub hide_panels_hotkey: String,
    pub foreground_panels_hotkey: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            hide_panels_hotkey: "Ctrl + Alt + H".into(),
            foreground_panels_hotkey: "Ctrl + Alt + F".into(),
            extra: Map::new(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Places {
    pub displays: String,
    pub panels: BTreeMap<String, Place>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Place {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Settings {
    pub windows: Vec<Panel>,
    pub appearance: Theme,
    pub layouts: Vec<Layout>,
    pub presets: Vec<Value>,
    pub language: String,
    pub start_with_windows: bool,
    pub auto_check_updates: bool,
    pub close_behavior: String,
    pub desktop_auto_sort: AutoSort,
    pub global_shortcuts: Shortcuts,
    /// Where sorting stores files: the current folder, then earlier ones. It is
    /// kept at the top level because earlier versions keep unknown values only there.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sort_storage: Vec<String>,
    /// Panel places for each arrangement of monitors, the one in use first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub panel_places: Vec<Places>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panel_grid: Option<PanelGrid>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            windows: Vec::new(),
            appearance: Theme::default(),
            layouts: Vec::new(),
            presets: Vec::new(),
            language: "en".into(),
            start_with_windows: false,
            auto_check_updates: false,
            close_behavior: "Minimize".into(),
            desktop_auto_sort: AutoSort::default(),
            global_shortcuts: Shortcuts::default(),
            sort_storage: Vec::new(),
            panel_places: Vec::new(),
            panel_grid: None,
            extra: Map::new(),
        }
    }
}
impl Settings {
    /// Puts the panels where they were with these monitors. Returns whether the
    /// places are known; otherwise the panels keep the ones they have.
    pub fn use_displays(&mut self, displays: &str) -> bool {
        if displays.is_empty() {
            return false;
        }
        let found = self
            .panel_places
            .iter()
            .position(|places| places.displays == displays);
        // The panels already have the places of the arrangement used last. An
        // earlier version may have changed them, which must be respected.
        if found == Some(0) {
            return true;
        }
        if let Some(index) = found {
            let places = self.panel_places.remove(index);
            for panel in &mut self.windows {
                if let Some(place) = places.panels.get(&panel.panel_id) {
                    panel.left = place.left;
                    panel.top = place.top;
                    panel.width = place.width;
                    panel.expanded_height = place.height;
                    if !panel.is_collapsed {
                        panel.height = place.height;
                    }
                }
            }
            self.panel_places.insert(0, places);
        } else {
            self.panel_places.insert(
                0,
                Places {
                    displays: displays.into(),
                    ..Places::default()
                },
            );
            self.panel_places.truncate(8);
        }
        self.remember_places();
        found.is_some()
    }
    /// Notes the current places for the arrangement in use.
    pub fn remember_places(&mut self) {
        let Some(places) = self.panel_places.first_mut() else {
            return;
        };
        for panel in &self.windows {
            places.panels.insert(
                panel.panel_id.clone(),
                Place {
                    left: panel.left,
                    top: panel.top,
                    width: panel.width,
                    height: panel.expanded_height,
                },
            );
        }
        let layouts = self.layouts.iter().flat_map(|layout| &layout.panels);
        let kept: HashSet<&String> = self
            .windows
            .iter()
            .chain(layouts)
            .map(|panel| &panel.panel_id)
            .collect();
        for places in &mut self.panel_places {
            places.panels.retain(|id, _| kept.contains(id));
        }
    }
    /// Every folder that sorting has used, the current one first.
    pub fn storages(&self) -> Vec<PathBuf> {
        let standard = crate::config::sort_storage();
        let mut result: Vec<PathBuf> = Vec::new();
        for path in self
            .sort_storage
            .iter()
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .chain([standard])
        {
            if !result.iter().any(|known| same_path(known, &path)) {
                result.push(path);
            }
        }
        result
    }
    /// Names the panels of the included sort rules in the selected language.
    /// `before` holds the names of the language that was selected until now.
    /// A name that a panel, a tab or a folder with sorted files uses stays.
    pub fn name_sort_targets(&mut self, before: &[String]) {
        let storages = self.storages();
        let shown: Vec<_> = self
            .windows
            .iter()
            .flat_map(|panel| {
                std::iter::once(panel.panel_title.to_lowercase()).chain(
                    panel
                        .tabs
                        .as_deref()
                        .unwrap_or_default()
                        .iter()
                        .map(|tab| tab.tab_name.to_lowercase()),
                )
            })
            .collect();
        for (index, standard) in default_rules().into_iter().enumerate() {
            let Some(rule) = self.desktop_auto_sort.rules.iter_mut().find(|rule| {
                rule.is_built_in
                    && rule.rule_id == standard.rule_id
                    && rule.rule_name == standard.rule_name
            }) else {
                continue;
            };
            let target = &rule.target_panel_name;
            if (*target == standard.target_panel_name || before.get(index) == Some(target))
                && !shown.contains(&target.to_lowercase())
                && !storages.iter().any(|folder| folder.join(target).exists())
            {
                rule.target_panel_name = standard.label();
            }
        }
    }
    /// Remembers folders that sorting has used according to other settings.
    pub fn remember_storages(&mut self, other: &Settings) {
        let mut all = self.storages();
        for path in other.storages() {
            if !all.iter().any(|known| same_path(known, &path)) {
                all.push(path);
            }
        }
        self.set_storages(&all);
    }
    fn set_storages(&mut self, all: &[PathBuf]) {
        self.sort_storage = if all.len() == 1 {
            Vec::new()
        } else {
            all.iter()
                .map(|path| path.to_string_lossy().into_owned())
                .collect()
        };
    }
    /// An earlier version sorts into the standard folder and adds panels for it.
    /// Lets these panels show the chosen folder again.
    pub fn continue_storage(&mut self) -> Vec<PathBuf> {
        if self.sort_storage.is_empty() {
            return Vec::new();
        }
        let storages = self.storages();
        if self
            .windows
            .iter()
            .any(|panel| panel.left_storage(&storages))
        {
            self.use_storage(&storages[0])
        } else {
            Vec::new()
        }
    }
    /// Stores files in `folder` from the next sort on and moves nothing. Panels
    /// of sorted files show the new folder and keep the old one in another tab.
    /// Returns the folders that the panels now show.
    pub fn use_storage(&mut self, folder: &Path) -> Vec<PathBuf> {
        let mut all = self.storages();
        all.retain(|known| !same_path(known, folder));
        all.insert(0, folder.to_owned());
        self.set_storages(&all);
        let mut shown = Vec::new();
        let layouts = self
            .layouts
            .iter_mut()
            .flat_map(|layout| &mut layout.panels);
        for panel in self.windows.iter_mut().chain(layouts) {
            panel.follow_storage(&all, &mut shown);
        }
        shown
    }
    pub fn normalize(&mut self) {
        let mut ids = std::collections::HashSet::new();
        for panel in &mut self.windows {
            panel.normalize();
            if !ids.insert(panel.panel_id.clone()) {
                panel.panel_id = new_id();
                ids.insert(panel.panel_id.clone());
            }
        }
        for layout in &mut self.layouts {
            for panel in &mut layout.panels {
                panel.normalize();
            }
        }
    }
}

fn same_path(left: &Path, right: &Path) -> bool {
    left.as_os_str().eq_ignore_ascii_case(right.as_os_str())
}

/// The visible names of the included rules in the selected language.
pub fn rule_labels() -> Vec<String> {
    default_rules().iter().map(SortRule::label).collect()
}
pub fn default_rules() -> Vec<SortRule> {
    [
        ("Folders", ""),
        ("Images", "png jpg jpeg gif bmp webp tif tiff svg heic"),
        ("Videos", "mp4 mkv mov avi wmv webm"),
        ("Audio", "mp3 wav flac ogg aac m4a"),
        (
            "Documents",
            "pdf doc docx xls xlsx ppt pptx txt rtf odt csv",
        ),
        ("Archives", "zip 7z rar tar gz"),
        ("Installers", "exe msi msix appx bat cmd"),
        ("Shortcuts", "lnk url"),
        (
            "Code",
            "rs cs js ts tsx jsx py java cpp c h hpp json xml yaml yml html css ps1 sql",
        ),
        ("Other", ""),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (name, ext))| SortRule {
        rule_id: format!("builtin-{i}"),
        rule_name: name.into(),
        target_panel_name: name.into(),
        is_built_in: true,
        match_folders: i == 0,
        catch_all: i == 9,
        extensions: ext
            .split_whitespace()
            .map(|ext| format!(".{ext}"))
            .collect(),
        ..SortRule::default()
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_background_picture_is_stored_only_when_chosen_and_keeps_unknown_values() {
        let plain = serde_json::to_value(Panel::default()).unwrap();
        assert!(plain.get("BackgroundPicture").is_none());
        let panel: Panel = serde_json::from_value(serde_json::json!({
            "BackgroundPicture": { "Path": "C:\\a.jpg", "Mode": "tile", "Later": 1 }
        }))
        .unwrap();
        let picture = panel.picture.as_ref().unwrap();
        assert!(picture.shown() && picture.mode == PictureMode::Tile);
        assert_eq!((picture.dim, picture.zoom), (50, 100));
        let stored = serde_json::to_value(&panel).unwrap();
        assert_eq!(stored["BackgroundPicture"]["Later"], 1);
        // A kind of picture from a later version falls back to the color.
        let panel: Panel = serde_json::from_value(serde_json::json!({
            "BackgroundPicture": { "Path": "C:\\a.jpg", "Mode": "video" }
        }))
        .unwrap();
        assert!(!panel.picture.unwrap().shown());
    }
    #[test]
    fn panels_of_included_rules_follow_the_language_until_they_are_used() {
        let directory =
            std::env::temp_dir().join(format!("desktopplus-targets-{}", std::process::id()));
        std::fs::create_dir_all(directory.join("Videos")).unwrap();
        let target = |settings: &Settings, index: usize| {
            settings.desktop_auto_sort.rules[index]
                .target_panel_name
                .clone()
        };
        let mut settings = Settings {
            sort_storage: vec![directory.to_string_lossy().into_owned()],
            ..Settings::default()
        };
        settings.windows = vec![Panel {
            panel_title: "documents".into(),
            ..Panel::default()
        }];
        settings.desktop_auto_sort.rules[3].target_panel_name = "Music".into();
        crate::locale::configure("de", &directory);
        settings.name_sort_targets(&[]);
        assert_eq!(target(&settings, 1), "Bilder");
        assert_eq!(target(&settings, 7), "Verknüpfungen");
        // Folders with sorted files, existing panels and own names stay.
        assert_eq!(target(&settings, 2), "Videos");
        assert_eq!(target(&settings, 3), "Music");
        assert_eq!(target(&settings, 4), "Documents");
        let before = rule_labels();
        std::fs::create_dir_all(directory.join("Bilder")).unwrap();
        crate::locale::configure("en", &directory);
        settings.name_sort_targets(&before);
        assert_eq!(target(&settings, 1), "Bilder");
        assert_eq!(target(&settings, 7), "Shortcuts");
        std::fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn hidden_tabs_survive_reload_and_active_selection_uses_visible_tabs() {
        let mut panel = Panel {
            tabs: Some(vec![
                Tab {
                    tab_name: "Hidden first".into(),
                    is_hidden: true,
                    ..Tab::default()
                },
                Tab {
                    tab_name: "Visible".into(),
                    ..Tab::default()
                },
                Tab {
                    tab_name: "Hidden last".into(),
                    is_hidden: true,
                    ..Tab::default()
                },
            ]),
            active_tab_index: 2,
            ..Panel::default()
        };
        panel.normalize();
        assert_eq!(panel.active_tab_index, 1);
        assert_eq!(panel.visible_tab_indices().collect::<Vec<_>>(), vec![1]);
        assert!(!panel.hidden());
        panel.active_mut().is_hidden = true;
        let mut saved: Panel =
            serde_json::from_str(&serde_json::to_string(&panel).unwrap()).unwrap();
        saved.normalize();
        assert!(saved.hidden());
        assert_eq!(saved.visible_tab_indices().count(), 0);
        assert_eq!(saved.active_tab_index, 1);
        assert_eq!(saved.tabs.as_ref().unwrap().len(), 3);
        saved.tabs.as_mut().unwrap()[2].is_hidden = false;
        saved.ensure_visible_active_tab();
        assert_eq!(saved.active_tab_index, 2);
        assert!(!saved.hidden());
    }

    #[test]
    fn removed_rules_stay_removed_after_save_and_reload() {
        let mut settings = Settings::default();
        assert_eq!(settings.desktop_auto_sort.rules.len(), 10);
        settings.desktop_auto_sort.rules.clear();
        let json = serde_json::to_string(&settings).unwrap();
        let mut reloaded = crate::config::parse(&json).unwrap();
        reloaded.normalize();
        assert!(reloaded.desktop_auto_sort.rules.is_empty());
        for json in ["{}", r#"{"DesktopAutoSort":{}}"#] {
            let defaults = crate::config::parse(json).unwrap();
            assert_eq!(defaults.desktop_auto_sort.rules.len(), 10);
        }
    }
    #[test]
    fn header_styles_default_and_roundtrip_with_saved_layouts() {
        let legacy = crate::config::parse(r#"{"Windows":[{"PanelTitle":"Old panel"}]}"#).unwrap();
        assert_eq!(legacy.appearance.header_style, HeaderStyle::Line);
        assert_eq!(legacy.windows[0].header_style, None);
        for style in HeaderStyle::ALL {
            let mut settings = Settings::default();
            settings.appearance.header_style = style;
            settings.windows = vec![
                Panel {
                    header_style: Some(style),
                    ..Panel::default()
                },
                Panel::default(),
            ];
            settings.layouts.push(Layout {
                name: "Saved".into(),
                panels: settings.windows.clone(),
                appearance: settings.appearance.clone(),
                ..Layout::default()
            });
            let saved = serde_json::to_string(&settings).unwrap();
            let restored = crate::config::parse(&saved).unwrap();
            assert_eq!(restored.appearance.header_style, style);
            assert_eq!(restored.windows[0].header_style, Some(style));
            assert_eq!(restored.windows[1].header_style, None);
            assert_eq!(restored.layouts[0].appearance.header_style, style);
            assert_eq!(restored.layouts[0].panels[0].header_style, Some(style));
        }
        let imported = crate::config::parse(
            r#"{"appearance":{"headerstyle":"pills"},"windows":[{"headerStyle":"floating"}]}"#,
        )
        .unwrap();
        assert_eq!(imported.appearance.header_style, HeaderStyle::Pills);
        assert_eq!(
            imported.windows[0].header_style,
            Some(HeaderStyle::Floating)
        );
        let unknown =
            crate::config::parse(r#"{"Appearance":{"HeaderStyle":"future-style"}}"#).unwrap();
        assert_eq!(unknown.appearance.header_style, HeaderStyle::Line);
    }
    #[test]
    fn preserves_collapsed_geometry_and_expanded_height() {
        let mut settings: Settings = serde_json::from_str(r#"{"Windows":[{"PanelTitle":"Bottom","Width":249,"Height":48,"Top":1344,"IsCollapsed":true,"ExpandedHeight":354}]}"#).unwrap();
        settings.normalize();
        let panel = &settings.windows[0];
        assert_eq!(
            (panel.width, panel.height, panel.top, panel.expanded_height),
            (249.0, 48.0, 1344.0, 354.0)
        );
    }
    #[test]
    fn imports_legacy_panels_tabs_and_preserves_unimplemented_settings() {
        let mut settings: Settings = serde_json::from_str(r##"{"Windows":[{"PanelTitle":"Work","FolderPath":"C:\\Work","Width":0,"Height":0,"Tabs":null,"MetadataWidths":{"name":250}}],"Language":"de","Appearance":{"Pattern":"Dots","BackgroundColor":"#123456"},"AutoCheckUpdates":true}"##).unwrap();
        settings.normalize();
        assert_eq!(settings.windows[0].active().folder_path, r"C:\Work");
        assert_eq!(settings.windows[0].width, 440.0);
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(saved["Windows"][0]["MetadataWidths"]["name"], 250);
        assert_eq!(saved["Appearance"]["Pattern"], "Dots");
        assert_eq!(saved["AutoCheckUpdates"], true);
    }
    #[test]
    fn every_arrangement_of_monitors_keeps_its_own_places() {
        let mut settings = Settings::default();
        let mut panel = Panel::folder(Path::new("C:\\Work"));
        (panel.left, panel.top) = (2500.0, 700.0);
        settings.windows.push(panel);
        assert!(!settings.use_displays("docked"));
        assert!(!settings.use_displays("notebook"));
        assert_eq!(settings.windows[0].left, 2500.0);
        // Moved into view without the second monitor.
        settings.windows[0].left = 900.0;
        settings.remember_places();
        assert!(settings.use_displays("docked"));
        assert_eq!(settings.windows[0].left, 2500.0);

        // The file keeps everything, also through earlier versions, which know
        // the field only as one more value at the top level.
        let saved = serde_json::to_string(&settings).unwrap();
        let mut read: Settings = serde_json::from_str(&saved).unwrap();
        read.windows[0].left = 2200.0;
        assert!(read.use_displays("docked"));
        assert_eq!(read.windows[0].left, 2200.0);
        assert!(read.use_displays("notebook"));
        assert_eq!(read.windows[0].left, 900.0);

        // Nothing is kept for panels that no longer exist.
        read.windows.clear();
        read.remember_places();
        assert!(
            read.panel_places
                .iter()
                .all(|places| places.panels.is_empty())
        );
        for number in 0..20 {
            read.use_displays(&number.to_string());
        }
        assert_eq!(read.panel_places.len(), 8);
    }
    #[test]
    fn the_storage_location_is_only_saved_if_it_was_changed() {
        let mut settings = Settings::default();
        settings.normalize();
        assert!(
            !serde_json::to_string(&settings)
                .unwrap()
                .contains("SortStorage")
        );
        settings.use_storage(Path::new("D:\\Cloud\\DesktopPlus"));
        // Earlier versions keep unknown values only at the top level.
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(saved["SortStorage"][0], "D:\\Cloud\\DesktopPlus");
        let mut read: Settings = serde_json::from_value(saved).unwrap();
        read.use_storage(&crate::config::sort_storage());
        assert_eq!(read.storages().len(), 2);
    }
}
