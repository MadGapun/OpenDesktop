//! Lines up the panels in a grid and keeps them there. `crate::grid` calculates
//! the cells, this part knows the windows and the monitors.
use super::*;
use crate::grid::{self, COLUMNS, Corner, Earlier, GAPS, Grid, Shape, WIDTHS};
use form::Input;

#[cfg(test)]
#[path = "arrange_tests.rs"]
mod tests;

/// A visible panel that takes part in the grid.
struct Member {
    hwnd: usize,
    index: usize,
    /// Its own place, also while it is pushed down. While it is unfolded under the
    /// pointer, this is the folded place.
    bounds: RECT,
    monitor: HMONITOR,
}
struct Monitor {
    work: RECT,
    dpi: u32,
}

fn monitor_of(bounds: &RECT) -> HMONITOR {
    unsafe { MonitorFromRect(bounds, MONITOR_DEFAULTTONEAREST) }
}
fn describe(monitor: HMONITOR) -> Option<Monitor> {
    unsafe {
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..std::mem::zeroed()
        };
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return None;
        }
        let (mut dpi, mut vertical) = (96, 0);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut vertical);
        Some(Monitor {
            work: info.rcWork,
            dpi,
        })
    }
}
fn differ(a: &RECT, b: &RECT) -> bool {
    (a.left, a.top, a.right, a.bottom) != (b.left, b.top, b.right, b.bottom)
}
/// Where a panel lies when it unfolds at `folded`.
pub(super) fn opened_bounds(folded: RECT, height: i32) -> RECT {
    match describe(monitor_of(&folded)) {
        Some(monitor) => resized_panel_bounds(folded, height, monitor.work),
        None => RECT {
            bottom: folded.top + height,
            ..folded
        },
    }
}

/// The fields of the page, in the order that `read` expects.
pub(super) fn fields(grid: &Grid) -> Vec<Input> {
    vec![
        Input::Check("Fold all panels".into(), grid.fold),
        Input::Text("Gap in pixels (0 to 100)".into(), grid.gap.to_string()),
        Input::Text(
            "Panel width in pixels (220 to 1200)".into(),
            grid.panel_width.to_string(),
        ),
        Input::Choice(
            "Number of columns".into(),
            std::iter::once("As many as needed".into())
                .chain((1..=COLUMNS).map(|count| count.to_string()))
                .collect(),
            grid.columns,
        ),
        Input::Choice(
            "Order".into(),
            vec!["Below each other".into(), "Beside each other".into()],
            usize::from(grid.beside),
        ),
        Input::Choice(
            "Starting corner".into(),
            Corner::ALL
                .iter()
                .map(|corner| corner.caption().into())
                .collect(),
            Corner::ALL
                .iter()
                .position(|corner| *corner == grid.corner)
                .unwrap_or(0),
        ),
        Input::Check("Keep the grid".into(), grid.keep),
        Input::Action("Bring back the places from before".into(), EARLIER_PLACES),
    ]
}
/// Reads the fields into a grid and keeps what the page does not show.
pub(super) fn read(values: &[String], current: Grid) -> Result<Grid, String> {
    let number = |value: &str| value.trim().parse::<i32>().ok();
    let gap = number(&values[1])
        .filter(|gap| GAPS.contains(gap))
        .ok_or("Enter a gap from 0 to 100.")?;
    let panel_width = number(&values[2])
        .filter(|width| WIDTHS.contains(width))
        .ok_or("Enter a panel width from 220 to 1200.")?;
    let choice = |index: usize| values[index].parse::<usize>().unwrap_or(0);
    Ok(Grid {
        fold: values[0] == "1",
        gap,
        panel_width,
        columns: choice(3).min(COLUMNS),
        beside: choice(4) == 1,
        corner: Corner::ALL.get(choice(5)).copied().unwrap_or_default(),
        keep: values[6] == "1",
        ..current
    })
}

impl App {
    fn members(&self) -> Vec<Member> {
        let mut members: Vec<_> = self
            .windows
            .iter()
            .filter_map(|(hwnd, window)| {
                let index = self.panel_index(*hwnd)?;
                if self.settings.windows[index].hidden() {
                    return None;
                }
                let mut bounds = RECT::default();
                unsafe {
                    GetWindowRect(*hwnd as _, &mut bounds);
                }
                let bounds = window
                    .hover_restore
                    .or_else(|| motion::destination(*hwnd as _))
                    .unwrap_or(bounds);
                let bounds = self.own_area(*hwnd, bounds);
                Some(Member {
                    hwnd: *hwnd,
                    index,
                    bounds,
                    monitor: monitor_of(&bounds),
                })
            })
            .collect();
        let order = self.settings.grid.as_ref().map(|grid| &grid.order);
        members.sort_by_key(|member| {
            let id = &self.settings.windows[member.index].panel_id;
            let place = order.and_then(|order| order.iter().position(|known| known == id));
            (place.unwrap_or(usize::MAX), member.index)
        });
        members
    }
    /// The space a panel takes in the grid.
    fn cell_height(&self, member: &Member, fold: bool, dpi: u32) -> i32 {
        if fold || self.settings.windows[member.index].is_collapsed {
            PANEL_HEADER_HEIGHT * dpi.max(96) as i32 / 96
        } else {
            member.bounds.bottom - member.bounds.top
        }
    }
    /// The gap between arranged panels in pixels, 0 if they were not arranged.
    pub(super) fn grid_gap(&self, monitor: HMONITOR) -> i32 {
        self.settings
            .grid
            .as_ref()
            .filter(|grid| grid.active || !grid.before.is_empty())
            .and_then(|grid| Some(grid.shape(describe(monitor)?.dpi).gap))
            .unwrap_or(0)
    }
    /// Adds panels that have no place in the order yet and forgets removed ones.
    fn complete_order(&mut self) {
        let Some(grid) = &self.settings.grid else {
            return;
        };
        let mut order = grid.order.clone();
        let panels = &self.settings.windows;
        order.retain(|id| panels.iter().any(|panel| &panel.panel_id == id));
        if order.is_empty() {
            // Follow the places the panels have now, one monitor after the other.
            let mut groups: Vec<(HMONITOR, Vec<(usize, RECT)>)> = Vec::new();
            for (index, panel) in panels.iter().enumerate() {
                let bounds = RECT {
                    left: panel.left as i32,
                    top: panel.top as i32,
                    right: (panel.left + panel.width) as i32,
                    bottom: (panel.top + panel.height) as i32,
                };
                let monitor = monitor_of(&bounds);
                match groups.iter_mut().find(|(known, _)| *known == monitor) {
                    Some((_, group)) => group.push((index, bounds)),
                    None => groups.push((monitor, vec![(index, bounds)])),
                }
            }
            for (monitor, group) in groups {
                let shape = grid.shape(describe(monitor).map_or(96, |monitor| monitor.dpi));
                let places: Vec<_> = group.iter().map(|(_, bounds)| *bounds).collect();
                order.extend(
                    grid::reading_order(&places, &shape)
                        .into_iter()
                        .map(|place| panels[group[place].0].panel_id.clone()),
                );
            }
        } else {
            for panel in panels {
                if !order.contains(&panel.panel_id) {
                    order.push(panel.panel_id.clone());
                }
            }
        }
        self.settings.grid.as_mut().unwrap().order = order;
    }
    /// Moves every panel into its cell. Returns whether a panel had to move, and
    /// how many did not fit.
    fn place_in_grid(&mut self) -> (bool, usize) {
        self.complete_order();
        let Some(grid) = self.settings.grid.clone() else {
            return (false, 0);
        };
        let members = self.members();
        let mut monitors: Vec<_> = members.iter().map(|member| member.monitor).collect();
        monitors.sort_unstable();
        monitors.dedup();
        let (mut moved, mut left_out) = (false, 0);
        for handle in monitors {
            let Some(monitor) = describe(handle) else {
                continue;
            };
            let group: Vec<_> = members.iter().filter(|m| m.monitor == handle).collect();
            let heights: Vec<_> = group
                .iter()
                .map(|member| self.cell_height(member, grid.fold, monitor.dpi))
                .collect();
            let cells = grid::cells(monitor.work, &heights, &grid.shape(monitor.dpi));
            for ((member, cell), height) in group.into_iter().zip(cells).zip(heights) {
                let collapsed = self.settings.windows[member.index].is_collapsed;
                let current = member.bounds.bottom - member.bounds.top;
                let target = match cell {
                    // An unfolded panel covers others until it is folded again.
                    Some(cell) if grid.fold && !collapsed => {
                        resized_panel_bounds(cell, current, monitor.work)
                    }
                    Some(cell) => cell,
                    None => {
                        left_out += 1;
                        if collapsed && current != height {
                            resized_panel_bounds(member.bounds, height, monitor.work)
                        } else {
                            member.bounds
                        }
                    }
                };
                let window = self.windows.get_mut(&member.hwnd).unwrap();
                if window.pushed.is_some() && !differ(&target, &member.bounds) {
                    // It belongs here and only makes room for an open panel.
                    continue;
                }
                window.pushed = None;
                window.folded_place = cell
                    .filter(|_| grid.fold && !collapsed)
                    .map(|cell| (cell, target));
                if differ(&target, &member.bounds) {
                    moved = true;
                    motion::resize(member.hwnd as _, target, collapsed);
                    layout(member.hwnd as _);
                }
            }
        }
        (moved, left_out)
    }
    /// Arranges all visible panels with the saved choices. Returns how many did
    /// not fit and stayed where they were.
    pub(super) fn arrange_panels(&mut self) -> Result<usize, String> {
        if !self.displays_settled() {
            return Err("The monitors are just changing. Please try again in a moment.".into());
        }
        if self.settings.windows.iter().all(Panel::hidden) {
            return Err("There are no visible panels to arrange.".into());
        }
        for hwnd in self.windows.keys().copied().collect::<Vec<_>>() {
            self.restore_hover(hwnd);
        }
        self.bring_back_pushed();
        self.capture_geometry();
        let mut grid = self.settings.grid.take().unwrap_or_default();
        // Arranging again must not replace the places from before by the grid.
        if grid.order.is_empty() || grid.before.is_empty() {
            grid.before = self
                .settings
                .windows
                .iter()
                .map(|panel| Earlier {
                    panel_id: panel.panel_id.clone(),
                    left: panel.left,
                    top: panel.top,
                    width: panel.width,
                    height: panel.expanded_height,
                    is_collapsed: panel.is_collapsed,
                })
                .collect();
        }
        grid.active = grid.keep;
        let fold = grid.fold;
        self.settings.grid = Some(grid);
        // The order follows the places of the panels, so set it before folding.
        self.complete_order();
        if fold {
            for panel in &mut self.settings.windows {
                if !panel.hidden() {
                    panel.is_collapsed = true;
                }
            }
        }
        let (_, left_out) = self.place_in_grid();
        self.capture_geometry();
        self.changed();
        Ok(left_out)
    }
    /// Puts the panels back where they were before they were arranged.
    pub(super) fn restore_places(&mut self) -> Result<(), String> {
        let grid = self.settings.grid.clone().unwrap_or_default();
        if grid.before.is_empty() {
            return Err("There are no places from before.".into());
        }
        if !self.displays_settled() {
            return Err("The monitors are just changing. Please try again in a moment.".into());
        }
        self.bring_back_pushed();
        for hwnd in self.windows.keys().copied().collect::<Vec<_>>() {
            self.restore_hover(hwnd);
            let Some(index) = self.panel_index(hwnd) else {
                continue;
            };
            let panel = &mut self.settings.windows[index];
            let Some(earlier) = grid.before.iter().find(|e| e.panel_id == panel.panel_id) else {
                continue;
            };
            panel.is_collapsed = earlier.is_collapsed;
            panel.expanded_height = earlier.height;
            let mut bounds = RECT {
                left: earlier.left as i32,
                top: earlier.top as i32,
                right: (earlier.left + earlier.width) as i32,
                bottom: (earlier.top + earlier.height) as i32,
            };
            if earlier.is_collapsed {
                let dpi = describe(monitor_of(&bounds)).map_or(96, |monitor| monitor.dpi);
                bounds.bottom = bounds.top + PANEL_HEADER_HEIGHT * dpi.max(96) as i32 / 96;
            }
            self.windows.get_mut(&hwnd).unwrap().folded_place = None;
            let bounds = displays::fit_to_monitor(bounds);
            motion::resize(hwnd as _, bounds, earlier.is_collapsed);
            layout(hwnd as _);
        }
        self.settings.grid = Some(grid.stopped());
        self.capture_geometry();
        self.changed();
        Ok(())
    }
    /// Looks at the grid soon, after everything else for this change is done.
    pub(super) fn grid_due(&self) {
        if self.settings.grid.as_ref().is_some_and(|grid| grid.active) {
            unsafe {
                SetTimer(self.main, GRID_TIMER, 80, None);
            }
        }
    }
    /// Moves panels up after one was added, shown, hidden, moved or removed.
    pub(super) fn keep_grid(&mut self) {
        unsafe {
            KillTimer(self.main, GRID_TIMER);
        }
        if !self.settings.grid.as_ref().is_some_and(|grid| grid.active) {
            return;
        }
        let mut gui = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..unsafe { std::mem::zeroed() }
        };
        unsafe {
            GetGUIThreadInfo(0, &mut gui);
        }
        // Nothing moves while a panel is held, unfolded under the pointer or
        // being tried out in the introduction.
        if gui.flags & (GUI_INMOVESIZE | GUI_INMENUMODE) != 0
            || !gui.hwndCapture.is_null()
            || !introduction::page(self.main).is_null()
            || self.windows.values().any(|w| w.hover_restore.is_some())
        {
            unsafe {
                SetTimer(self.main, GRID_TIMER, 500, None);
            }
            return;
        }
        // Once the monitors have settled, `arrange_displays` reports a change.
        if !self.displays_settled() {
            return;
        }
        if self.place_in_grid().0 {
            self.capture_geometry();
            self.changed();
            // The panels are in place. Looking again could never end if a window
            // refused its cell.
            unsafe {
                KillTimer(self.main, GRID_TIMER);
            }
        }
    }
    /// A panel was dropped somewhere else and takes the nearest cell there.
    pub(super) fn dropped_in_grid(&mut self, hwnd: usize) {
        self.windows.get_mut(&hwnd).unwrap().folded_place = None;
        let Some(grid) = &mut self.settings.grid else {
            return;
        };
        if !grid.active {
            // The next time, the order follows the new places.
            grid.order.clear();
            return;
        }
        self.complete_order();
        let grid = self.settings.grid.clone().unwrap();
        let members = self.members();
        let Some(dropped) = members.iter().find(|member| member.hwnd == hwnd) else {
            return;
        };
        let Some(monitor) = describe(dropped.monitor) else {
            return;
        };
        let others: Vec<_> = members
            .iter()
            .filter(|member| member.monitor == dropped.monitor && member.hwnd != hwnd)
            .collect();
        let height = |member: &Member| self.cell_height(member, grid.fold, monitor.dpi);
        let shape: Shape = grid.shape(monitor.dpi);
        let place = grid::nearest(
            monitor.work,
            &others.iter().map(|m| height(m)).collect::<Vec<_>>(),
            height(dropped),
            self.dropped_place(hwnd, dropped.bounds),
            &shape,
        );
        let id = |member: &Member| self.settings.windows[member.index].panel_id.clone();
        let own = id(dropped);
        let mut order = grid.order;
        order.retain(|known| *known != own);
        let position = |member: &Member| order.iter().position(|known| *known == id(member));
        let target = match (others.get(place), others.last()) {
            (Some(next), _) => position(next),
            (None, Some(last)) => position(last).map(|index| index + 1),
            (None, None) => None,
        };
        order.insert(target.unwrap_or(order.len()), own);
        self.settings.grid.as_mut().unwrap().order = order;
    }
    /// What the page says about the grid.
    pub(super) fn grid_status(&self) -> &'static str {
        if self.settings.grid.as_ref().is_some_and(|grid| grid.active) {
            "The grid is being kept."
        } else {
            "The grid is not being kept at the moment."
        }
    }
    /// Arranges the panels and says on the page how it went.
    pub(super) fn arrange_from_page(&mut self, values: &[String]) -> Result<(), String> {
        let grid = read(values, self.settings.grid.clone().unwrap_or_default())?;
        self.settings.grid = Some(grid);
        let page = control(self.main, dashboard::form_id(ARRANGE));
        match self.arrange_panels() {
            Ok(left_out) => form::status(page, &arranged(left_out)),
            Err(error) => {
                // The choices are kept, even if there is nothing to arrange yet.
                self.changed();
                form::status(page, &error);
            }
        }
        Ok(())
    }
}
/// The result of arranging, in the selected language.
pub(super) fn arranged(left_out: usize) -> String {
    if left_out == 0 {
        crate::locale::text("The panels are arranged.")
    } else {
        crate::locale::text(
            "The panels are arranged. {count} did not fit and stayed where they were.",
        )
        .replace("{count}", &left_out.to_string())
    }
}
