//! Arranges all visible panels in a grid, once or permanently.
use super::*;
use form::Input;

#[cfg(test)]
#[path = "arrange_tests.rs"]
mod tests;

const UNDO: u16 = 30;
const WIDTHS: std::ops::RangeInclusive<i32> = 220..=1200;
const GAPS: std::ops::RangeInclusive<i32> = 0..=100;
const MOST_COLUMNS: usize = 12;
pub(super) const CORNERS: [&str; 4] = ["Top left", "Top right", "Bottom left", "Bottom right"];

#[derive(Default)]
pub(super) struct Arranging {
    /// Where the panels were before the first arrangement, until one is moved by hand.
    before: Vec<Before>,
    /// Panels are being arranged, which must not start the next arrangement.
    busy: bool,
}
struct Before {
    id: String,
    bounds: RECT,
    collapsed: bool,
}
/// Panels of one monitor in the order of the grid, with their cells.
struct Group {
    work: RECT,
    panels: Vec<(usize, usize)>,
    cells: Vec<Option<RECT>>,
}

/// The cells for panels of these heights. All have the same width, which shrinks
/// down to `least` if that makes room. `None` stands for a panel that does not fit.
fn cells(
    work: RECT,
    grid: &PanelGrid,
    scale: impl Fn(i32) -> i32,
    heights: &[i32],
) -> Vec<Option<RECT>> {
    let count = heights.len();
    if count == 0 {
        return Vec::new();
    }
    let gap = scale(grid.gap);
    let least = scale(*WIDTHS.start());
    let (width, height) = (work.right - work.left, work.bottom - work.top);
    let heights: Vec<_> = heights
        .iter()
        .map(|value| (*value).min(height - 2 * gap))
        .collect();
    let most = ((width - gap) / (least + gap)).max(1) as usize;
    // Column and distance from the starting edge for every panel.
    let (columns, spots) = if grid.by_row {
        let wished = if grid.columns > 0 {
            grid.columns
        } else {
            ((width - gap) / (scale(grid.width) + gap)).max(1) as usize
        };
        let mut result = (1, Vec::new());
        // Further columns make room if the rows do not fit.
        for columns in wished.min(most)..=most {
            let mut top = gap;
            let mut spots = Vec::new();
            for row in heights.chunks(columns) {
                for (column, value) in row.iter().enumerate() {
                    spots.push((top + value + gap <= height).then_some((column, top)));
                }
                top += row.iter().max().unwrap() + gap;
            }
            let complete = spots.iter().all(Option::is_some);
            result = (columns.min(count), spots);
            if complete {
                break;
            }
        }
        result
    } else {
        let wished = grid.columns.min(most).min(count);
        let quota = |column: usize| {
            if column < wished {
                count / wished + usize::from(column < count % wished)
            } else {
                count
            }
        };
        let (mut column, mut top, mut filled) = (0, gap, 0);
        let mut spots = Vec::new();
        for value in &heights {
            if filled > 0 && (filled == quota(column) || top + value + gap > height) {
                (column, top, filled) = (column + 1, gap, 0);
            }
            spots.push((column < most).then_some((column, top)));
            top += value + gap;
            filled += 1;
        }
        ((column + 1).min(most), spots)
    };
    let used = columns as i32;
    let cell = scale(grid.width)
        .min((width - gap * (used + 1)) / used)
        .max(1);
    spots
        .into_iter()
        .zip(heights)
        .map(|(spot, value)| {
            let (column, top) = spot?;
            let across = gap + column as i32 * (cell + gap);
            let left = if grid.from_right {
                work.right - across - cell
            } else {
                work.left + across
            };
            let top = if grid.from_bottom {
                work.bottom - top - value
            } else {
                work.top + top
            };
            Some(RECT {
                left,
                top,
                right: left + cell,
                bottom: top + value,
            })
        })
        .collect()
}

/// Reads the panels as rows or columns, although hand-placed ones are never
/// exactly in line.
fn sort_by_place(panels: &mut [(String, RECT)], work: RECT, grid: &PanelGrid, header: i32) {
    let across = |area: &RECT| {
        if grid.from_right {
            work.right - area.right
        } else {
            area.left - work.left
        }
    };
    let down = |area: &RECT| {
        if grid.from_bottom {
            work.bottom - area.bottom
        } else {
            area.top - work.top
        }
    };
    let main = |area: &RECT| {
        if grid.by_row {
            down(area)
        } else {
            across(area)
        }
    };
    let other = |area: &RECT| {
        if grid.by_row {
            across(area)
        } else {
            down(area)
        }
    };
    panels.sort_by_key(|(_, area)| (main(area), other(area)));
    let mut start = 0;
    while start < panels.len() {
        let first = panels[start].1;
        let room = if grid.by_row {
            header / 2
        } else {
            (first.right - first.left) / 2
        };
        let end = start
            + panels[start..]
                .iter()
                .take_while(|(_, area)| main(area) - main(&first) <= room)
                .count();
        panels[start..end].sort_by_key(|(_, area)| (other(area), main(area)));
        start = end;
    }
}

fn same(a: RECT, b: RECT) -> bool {
    (a.left, a.top, a.right, a.bottom) == (b.left, b.top, b.right, b.bottom)
}
fn area_of(hwnd: usize) -> RECT {
    let mut area = RECT::default();
    unsafe {
        GetWindowRect(hwnd as _, &mut area);
    }
    motion::destination(hwnd as _).unwrap_or(area)
}
fn work_area(area: RECT) -> (usize, RECT) {
    unsafe {
        let monitor = MonitorFromRect(&area, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..std::mem::zeroed()
        };
        GetMonitorInfoW(monitor, &mut info);
        (monitor as usize, info.rcWork)
    }
}

pub(super) fn fields(grid: &PanelGrid) -> Vec<Input> {
    vec![
        Input::Check("Fold all panels".into(), grid.fold),
        Input::Text("Gap between panels (0 to 100)".into(), grid.gap.to_string()),
        Input::Text(
            "Width of the panels (220 to 1200)".into(),
            grid.width.to_string(),
        ),
        Input::Choice(
            "Number of columns".into(),
            std::iter::once("As many as needed".into())
                .chain((1..=MOST_COLUMNS).map(|number| number.to_string()))
                .collect(),
            grid.columns.min(MOST_COLUMNS),
        ),
        Input::Choice(
            "Order".into(),
            vec!["Below each other".into(), "Beside each other".into()],
            usize::from(grid.by_row),
        ),
        Input::Choice(
            "Start in the corner".into(),
            CORNERS.map(String::from).into(),
            grid.corner(),
        ),
        Input::Check(
            "Keep the grid when panels are added or moved".into(),
            grid.keep,
        ),
        Input::Action("Bring back the places from before".into(), UNDO),
    ]
}
/// The grid that the fields of the page describe.
pub(super) fn read(values: &[String]) -> Result<PanelGrid, String> {
    let number = |index: usize, range: &std::ops::RangeInclusive<i32>| {
        values[index]
            .trim()
            .parse::<i32>()
            .ok()
            .filter(|value| range.contains(value))
    };
    let choice = |index: usize| values[index].parse::<usize>().unwrap_or(0);
    let mut grid = PanelGrid {
        fold: values[0] == "1",
        gap: number(1, &GAPS).ok_or("The gap must be a number from 0 to 100.")?,
        width: number(2, &WIDTHS).ok_or("The width must be a number from 220 to 1200.")?,
        columns: choice(3),
        by_row: choice(4) == 1,
        keep: values[6] == "1",
        ..PanelGrid::default()
    };
    grid.set_corner(choice(5));
    Ok(grid)
}

impl App {
    fn keeps_grid(&self) -> bool {
        self.settings.panel_grid.as_ref().is_some_and(|g| g.keep)
    }
    /// Puts the panels back into the grid shortly after a change.
    pub(super) fn follow_grid(&self) {
        if self.keeps_grid() && !self.arranging.busy {
            unsafe {
                SetTimer(self.main, GRID_TIMER, 200, None);
            }
        }
    }
    pub(super) fn grid_due(&mut self) {
        unsafe {
            KillTimer(self.main, GRID_TIMER);
        }
        if !self.keeps_grid() {
            return;
        }
        let mut gui = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..unsafe { std::mem::zeroed() }
        };
        unsafe {
            GetGUIThreadInfo(0, &mut gui);
        }
        // Nothing moves while the user holds or looks into a panel.
        if gui.flags & GUI_INMOVESIZE != 0
            || self.displays_changing
            || self.windows.values().any(|w| w.hover_restore.is_some())
        {
            unsafe {
                SetTimer(self.main, GRID_TIMER, 500, None);
            }
            return;
        }
        self.place_in_grid();
    }

    /// Where the panel lies when it is folded, also while it is open.
    fn folded_area(&self, hwnd: usize) -> RECT {
        let area = area_of(hwnd);
        let window = &self.windows[&hwnd];
        window
            .hover_restore
            .or_else(|| {
                window
                    .folded
                    .filter(|(_, open)| same(*open, area))
                    .map(|(folded, _)| folded)
            })
            .unwrap_or(area)
    }
    fn open_height(&self, hwnd: usize, index: usize) -> i32 {
        (self.settings.windows[index].expanded_height as i32).max(chrome::scale(hwnd as _, 220))
    }
    /// Adds panels that are new to the order of the grid.
    fn complete_order(&mut self, grid: &PanelGrid, start_again: bool) {
        let mut order = if start_again {
            Vec::new()
        } else {
            grid.order.clone()
        };
        let known = |id: &str| self.settings.windows.iter().any(|p| p.panel_id == id);
        order.retain(|id| known(id));
        let mut added: std::collections::BTreeMap<usize, (RECT, i32, Vec<(String, RECT)>)> =
            Default::default();
        for (hwnd, window) in &self.windows {
            if !order.contains(&window.id) {
                let area = self.folded_area(*hwnd);
                let (monitor, work) = work_area(area);
                let header = chrome::scale(*hwnd as _, PANEL_HEADER_HEIGHT);
                added
                    .entry(monitor)
                    .or_insert((work, header, Vec::new()))
                    .2
                    .push((window.id.clone(), area));
            }
        }
        for (work, header, mut panels) in added.into_values() {
            sort_by_place(&mut panels, work, grid, header);
            order.extend(panels.into_iter().map(|(id, _)| id));
        }
        if let Some(grid) = &mut self.settings.panel_grid {
            grid.order = order;
        }
    }
    /// The visible panels of every monitor with their cells.
    fn groups(&self, grid: &PanelGrid) -> Vec<Group> {
        let mut groups: std::collections::BTreeMap<usize, Group> = Default::default();
        for id in &grid.order {
            let Some((&hwnd, _)) = self.windows.iter().find(|(_, window)| &window.id == id) else {
                continue;
            };
            let Some(index) = self.panel_index(hwnd) else {
                continue;
            };
            if self.settings.windows[index].hidden() {
                continue;
            }
            let (monitor, work) = work_area(area_of(hwnd));
            groups
                .entry(monitor)
                .or_insert(Group {
                    work,
                    panels: Vec::new(),
                    cells: Vec::new(),
                })
                .panels
                .push((hwnd, index));
        }
        let mut groups: Vec<_> = groups.into_values().collect();
        for group in &mut groups {
            let heights: Vec<_> = group
                .panels
                .iter()
                .map(|(hwnd, index)| {
                    // An open panel covers its neighbors until it is folded again.
                    if grid.fold || self.settings.windows[*index].is_collapsed {
                        chrome::scale(*hwnd as _, PANEL_HEADER_HEIGHT)
                    } else {
                        self.open_height(*hwnd, *index)
                    }
                })
                .collect();
            let first = group.panels[0].0;
            group.cells = cells(
                group.work,
                grid,
                |value| chrome::scale(first as _, value),
                &heights,
            );
        }
        groups
    }
    fn in_cell(&self, hwnd: usize, index: usize, cell: RECT, work: RECT) -> RECT {
        if self.settings.windows[index].is_collapsed {
            cell
        } else {
            resized_panel_bounds(cell, self.open_height(hwnd, index), work)
        }
    }

    /// Moves the panels into the grid. Returns how many are in it and how many
    /// did not fit.
    fn place_in_grid(&mut self) -> (usize, usize) {
        let Some(grid) = self.settings.panel_grid.clone() else {
            return (0, 0);
        };
        self.complete_order(&grid, false);
        let grid = self.settings.panel_grid.clone().unwrap();
        let (mut placed, mut left_over, mut moved) = (0, 0, false);
        for group in self.groups(&grid) {
            for ((hwnd, index), cell) in group.panels.into_iter().zip(group.cells) {
                let Some(cell) = cell else {
                    left_over += 1;
                    continue;
                };
                placed += 1;
                let collapsed = self.settings.windows[index].is_collapsed;
                let target = self.in_cell(hwnd, index, cell, group.work);
                self.windows.get_mut(&hwnd).unwrap().folded =
                    (!collapsed).then_some((cell, target));
                if !same(area_of(hwnd), target) {
                    motion::resize(hwnd as _, target, collapsed);
                    layout(hwnd as _);
                    moved = true;
                }
            }
        }
        if moved {
            self.arranging.busy = true;
            self.capture_geometry();
            self.changed();
            self.arranging.busy = false;
        }
        (placed, left_over)
    }
    /// Arranges all visible panels now and returns what to tell the user.
    pub(super) fn arrange(&mut self, mut grid: PanelGrid) -> String {
        if self.settings.windows.iter().all(Panel::hidden) {
            return crate::locale::text("There is no visible panel.");
        }
        if self.hidden {
            self.toggle();
        }
        for hwnd in self.windows.keys().copied().collect::<Vec<_>>() {
            self.restore_hover(hwnd);
        }
        self.capture_geometry();
        // Changing the grid keeps the order. After moving panels by hand, their
        // places count.
        let untouched = !self.arranging.before.is_empty() || self.keeps_grid();
        if self.arranging.before.is_empty() {
            self.arranging.before = self
                .windows
                .iter()
                .filter_map(|(hwnd, window)| {
                    let panel = &self.settings.windows[self.panel_index(*hwnd)?];
                    Some(Before {
                        id: window.id.clone(),
                        bounds: area_of(*hwnd),
                        collapsed: panel.is_collapsed,
                    })
                })
                .collect();
        }
        if let Some(earlier) = self.settings.panel_grid.take() {
            grid.order = earlier.order;
        }
        self.settings.panel_grid = Some(grid.clone());
        self.complete_order(&grid, !untouched);
        if grid.fold {
            for hwnd in self.windows.keys().copied().collect::<Vec<_>>() {
                let index = self.panel_index(hwnd);
                if let Some(panel) = index.map(|index| &self.settings.windows[index]) {
                    if !panel.hidden() && !panel.is_collapsed {
                        self.arranging.busy = true;
                        self.set_panel_collapsed(hwnd, true);
                        self.arranging.busy = false;
                    }
                }
            }
        }
        let (placed, left_over) = self.place_in_grid();
        self.arranging.busy = true;
        self.changed();
        self.arranging.busy = false;
        if left_over == 0 {
            crate::locale::text("Panels in the grid: {count}")
        } else {
            crate::locale::text("In the grid: {count}. No room on the screen: {left}.")
                .replace("{left}", &left_over.to_string())
        }
        .replace("{count}", &placed.to_string())
    }
    /// Brings the panels back to where they were and stops keeping the grid.
    fn undo_arranging(&mut self) -> bool {
        let before = std::mem::take(&mut self.arranging.before);
        if before.is_empty() {
            return false;
        }
        if let Some(grid) = &mut self.settings.panel_grid {
            grid.keep = false;
        }
        for hwnd in self.windows.keys().copied().collect::<Vec<_>>() {
            self.restore_hover(hwnd);
            let window = self.windows.get_mut(&hwnd).unwrap();
            let Some(place) = before.iter().find(|place| place.id == window.id) else {
                continue;
            };
            window.folded = None;
            let Some(index) = self.panel_index(hwnd) else {
                continue;
            };
            self.settings.windows[index].is_collapsed = place.collapsed;
            motion::resize(
                hwnd as _,
                displays::fit_to_monitor(place.bounds),
                place.collapsed,
            );
            layout(hwnd as _);
        }
        self.capture_geometry();
        self.changed();
        true
    }
    /// The user has moved or resized a panel.
    pub(super) fn panel_moved(&mut self, hwnd: usize) {
        if !self.keeps_grid() {
            self.arranging.before.clear();
            return;
        }
        let Some(index) = self.panel_index(hwnd) else {
            return;
        };
        let grid = self.settings.panel_grid.clone().unwrap();
        self.complete_order(&grid, false);
        let mut grid = self.settings.panel_grid.clone().unwrap();
        let area = area_of(hwnd);
        for group in self.groups(&grid) {
            let Some(current) = group.panels.iter().position(|(panel, _)| *panel == hwnd) else {
                continue;
            };
            // Moving counts, resizing does not.
            let nearest = group
                .cells
                .iter()
                .enumerate()
                .filter_map(|(at, cell)| {
                    let cell = self.in_cell(hwnd, index, (*cell)?, group.work);
                    let (x, y) = (
                        i64::from(cell.left - area.left),
                        i64::from(cell.top - area.top),
                    );
                    Some((x * x + y * y, at != current, at))
                })
                .min();
            let Some((_, _, target)) = nearest else {
                return;
            };
            let mut ids: Vec<_> = group
                .panels
                .iter()
                .map(|(panel, _)| self.windows[panel].id.clone())
                .collect();
            let places: Vec<_> = ids
                .iter()
                .map(|id| grid.order.iter().position(|known| known == id).unwrap())
                .collect();
            let id = ids.remove(current);
            ids.insert(target, id);
            for (place, id) in places.into_iter().zip(ids) {
                grid.order[place] = id;
            }
            self.settings.panel_grid = Some(grid);
            return;
        }
    }

    /// The command of the tray menu. Without a grid it asks for one first.
    pub(super) fn arrange_again(&mut self) -> Result<(), String> {
        match self.settings.panel_grid.clone() {
            Some(grid) => {
                self.arrange(grid);
                Ok(())
            }
            None => {
                unsafe {
                    ShowWindow(self.main, SW_SHOW);
                    SetForegroundWindow(self.main);
                }
                self.open_preference(ARRANGE)
            }
        }
    }
    pub(super) fn save_grid(&mut self, answer: form::Answer) -> Result<(), String> {
        let status = if answer.action == Some(UNDO) {
            let undone = self.undo_arranging();
            // The grid is no longer kept, which the page has to show.
            unsafe {
                DestroyWindow(control(self.main, dashboard::form_id(ARRANGE)));
            }
            self.open_preference(ARRANGE)?;
            crate::locale::text(if undone {
                "The panels are back in their places."
            } else {
                "There are no earlier places to bring back."
            })
        } else {
            self.arrange(read(&answer.values)?)
        };
        form::status(control(self.main, dashboard::form_id(ARRANGE)), &status);
        Ok(())
    }
}
