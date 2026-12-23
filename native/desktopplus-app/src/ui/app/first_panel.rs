//! Connects the introduction page with real panels and settings.
use super::assistant_flows::{free_places, overlaps};
use super::*;
use introduction::{Action, Step};

const FINISHED: &str = "IntroductionDone";

/// Moves a panel away from the ones that are already there. If the screen is
/// full, it lies slightly shifted on top so that all titles stay in reach.
fn clear_place(panel: RECT, window: RECT, work: RECT, gap: i32, taken: &[RECT]) -> RECT {
    let covered = |place: RECT| taken.iter().any(|other| overlaps(place, *other));
    if !covered(panel) {
        return panel;
    }
    let size = (panel.right - panel.left, panel.bottom - panel.top);
    // Best right below an earlier panel, then anywhere else.
    for other in taken {
        let place = RECT {
            top: other.bottom + gap,
            bottom: other.bottom + gap + size.1,
            ..panel
        };
        if place.bottom <= work.bottom && !covered(place) {
            return place;
        }
    }
    let mut full = taken.to_vec();
    full.push(window);
    for others in [&full[..], taken] {
        let place = free_places(work, size, gap, others, 1)[0];
        if !covered(place) {
            return place;
        }
    }
    let shift = (taken.len() as i32 % 8) * 3 * gap;
    let left = (panel.left - shift).max(work.left);
    let top = (panel.top + shift).min(work.bottom - size.1).max(work.top);
    RECT {
        left,
        top,
        right: left + size.0,
        bottom: top + size.1,
    }
}

#[cfg(test)]
#[path = "first_panel_tests.rs"]
mod tests;

/// Finds room for a panel beside the main window. The main window moves, and
/// then shrinks, only if the monitor has no room otherwise.
fn place_beside(main: RECT, work: RECT, size: (i32, i32), minimum: i32, gap: i32) -> (RECT, RECT) {
    let height = size.1.min(work.bottom - work.top - 2 * gap);
    let total = work.right - work.left;
    let mut window = main;
    let mut width = size.0;
    let left = if work.right - main.right >= width + 2 * gap {
        main.right + gap
    } else if main.left - work.left >= width + 2 * gap {
        main.left - gap - width
    } else {
        let current = main.right - main.left;
        let mut main_width = current;
        if current + width + 3 * gap > total {
            main_width = (total - width - 3 * gap).max(minimum).min(current);
            width = width.min((total - main_width - 3 * gap).max(width * 3 / 4));
        }
        window.left = work.left + gap;
        window.right = window.left + main_width;
        // On a very small screen the panel covers a part of the main window.
        (window.right + gap).min(work.right - gap - width)
    };
    let top = (main.top + 4 * gap).clamp(work.top + gap, work.bottom - gap - height);
    (
        window,
        RECT {
            left,
            top,
            right: left + width,
            bottom: top + height,
        },
    )
}

impl App {
    /// Only for an empty workspace. Anyone who has panels is left alone.
    pub(super) fn introduction_due(&self) -> bool {
        self.settings.windows.is_empty()
            && self.settings.layouts.is_empty()
            && self.settings.extra.get(FINISHED) != Some(&serde_json::Value::Bool(true))
    }
    pub(super) fn introduction_finished(&mut self) {
        self.settings
            .extra
            .insert(FINISHED.into(), serde_json::Value::Bool(true));
    }
    pub(super) fn open_introduction(&mut self) -> Result<(), String> {
        self.leave_guides();
        introduction::embed(
            self.main,
            introduction::places(),
            &self.settings.global_shortcuts.foreground_panels_hotkey,
            self.settings.start_with_windows,
        )?;
        dashboard::select(self.main, INTRODUCTION);
        Ok(())
    }
    /// The introduction and the assistant end when another page opens.
    pub(super) fn leave_guides(&mut self) {
        self.leave_introduction();
        self.leave_assistant();
    }
    /// Removes the page and puts the tried panel back on the desktop level.
    fn leave_introduction(&mut self) {
        let page = introduction::page(self.main);
        if page.is_null() {
            return;
        }
        if let Some(hwnd) = self.trial_window() {
            unsafe {
                theme_frame(hwnd as _);
                SetWindowPos(
                    hwnd as _,
                    HWND_BOTTOM,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
        unsafe {
            DestroyWindow(page);
        }
    }
    fn trial_window(&self) -> Option<usize> {
        let id = introduction::trial_panel(introduction::page(self.main))?;
        self.windows
            .iter()
            .find(|(_, window)| window.id == id)
            .map(|(hwnd, _)| *hwnd)
    }
    pub(super) fn observe_introduction(&self, hwnd: usize) {
        let mut bounds = RECT::default();
        if let Some(window) = self.windows.get(&hwnd) {
            if unsafe { GetWindowRect(hwnd as _, &mut bounds) } != 0 {
                introduction::observe(introduction::page(self.main), &window.id, bounds);
            }
        }
    }
    pub(super) fn introduction_action(&mut self, action: Action) -> Result<(), String> {
        let page = introduction::page(self.main);
        if page.is_null() {
            return Ok(());
        }
        match action {
            Action::Folder(path, name) => self.introduce_folder(&path, Some(name))?,
            Action::Browse => {
                if let Some(path) = shell::choose_folder(self.main)? {
                    self.introduce_folder(&path, None)?;
                }
            }
            Action::Skip | Action::Finish => {
                self.introduction_finished();
                self.leave_introduction();
                dashboard::select(self.main, OVERVIEW);
                unsafe {
                    SetFocus(control(self.main, NEW_FOLDER as i32));
                }
                self.changed();
            }
            Action::Back => {
                // This removes only the panel made a moment ago, never a folder.
                if let Some(hwnd) = self.trial_window() {
                    if let Some(index) = self.panel_index(hwnd) {
                        self.settings.windows.remove(index);
                    }
                    self.windows.remove(&hwnd);
                    unsafe {
                        DestroyWindow(hwnd as _);
                    }
                    self.configure();
                    self.changed();
                }
                introduction::show(page, Step::Choose);
            }
            Action::Next => introduction::show(page, Step::Done),
            Action::Another => {
                self.open_introduction()?;
                introduction::focus(introduction::page(self.main));
            }
            Action::Assistant => self.open_assistant(Some(assistant_flows::Flow::Setup))?,
            Action::Startup(enabled) => {
                if let Err(error) = shell::startup(enabled) {
                    introduction::set_startup(page, !enabled);
                    return Err(error);
                }
                self.settings.start_with_windows = enabled;
                // The General tab may already be open with the old value.
                let general = control(self.main, dashboard::form_id(GENERAL));
                unsafe {
                    SendMessageW(
                        control(control(general, 801), 1001),
                        BM_SETCHECK,
                        usize::from(enabled),
                        0,
                    );
                }
                self.changed();
            }
        }
        Ok(())
    }
    fn introduce_folder(&mut self, path: &Path, name: Option<String>) -> Result<(), String> {
        let mut panel = Panel::folder(path);
        if let Some(name) = name {
            // Windows stores these folders under their English names.
            panel.tabs.as_mut().unwrap()[0].tab_name = name.clone();
            panel.panel_title = name;
        }
        let bounds = self.make_room();
        panel.left = bounds.left as f64;
        panel.top = bounds.top as f64;
        panel.width = (bounds.right - bounds.left) as f64;
        panel.height = (bounds.bottom - bounds.top) as f64;
        panel.expanded_height = panel.height;
        panel.normalize();
        let (id, name) = (panel.panel_id.clone(), panel.panel_title.clone());
        // Panels hidden by the shortcut would make the new one invisible, too.
        if self.hidden {
            self.toggle();
        }
        self.settings.windows.push(panel.clone());
        self.open_panel(&panel)?;
        self.introduction_finished();
        self.configure();
        self.changed();
        let page = introduction::page(self.main);
        let mut bounds = RECT::default();
        if let Some((hwnd, _)) = self.windows.iter().find(|(_, window)| window.id == id) {
            unsafe {
                GetWindowRect(*hwnd as _, &mut bounds);
                // Panels normally lie behind all windows. Show this one in front
                // while the user tries it out, with a highlighted frame.
                SetWindowPos(
                    *hwnd as _,
                    HWND_TOP,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
                use windows_sys::Win32::Graphics::Dwm::*;
                let accent = with_palette(self.main, |palette| palette.accent);
                DwmSetWindowAttribute(
                    *hwnd as _,
                    DWMWA_BORDER_COLOR as _,
                    (&accent as *const u32).cast(),
                    4,
                );
            }
        }
        introduction::try_panel(page, id, name, bounds);
        Ok(())
    }
    fn make_room(&self) -> RECT {
        unsafe {
            if IsZoomed(self.main) != 0 {
                ShowWindow(self.main, SW_RESTORE);
            }
            let mut main = RECT::default();
            GetWindowRect(self.main, &mut main);
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of_val(&info) as u32;
            GetMonitorInfoW(
                MonitorFromWindow(self.main, MONITOR_DEFAULTTONEAREST),
                &mut info,
            );
            let s = |value| chrome::scale(self.main, value);
            let (window, panel) = place_beside(main, info.rcWork, (s(440), s(400)), s(820), s(12));
            if (window.left, window.right) != (main.left, main.right) {
                SetWindowPos(
                    self.main,
                    null_mut(),
                    window.left,
                    window.top,
                    window.right - window.left,
                    window.bottom - window.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            // A further panel must not cover the earlier ones.
            let taken: Vec<_> = self
                .windows
                .keys()
                .filter(|hwnd| IsWindowVisible(**hwnd as _) != 0)
                .map(|hwnd| {
                    let mut area = RECT::default();
                    GetWindowRect(*hwnd as _, &mut area);
                    area
                })
                .collect();
            clear_place(panel, window, info.rcWork, s(12), &taken)
        }
    }
}
