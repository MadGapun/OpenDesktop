//! Panels that are snapped or arranged below an open one make room for it. `crate::push`
//! decides how far they move, this part knows the windows. Such a place is only
//! shown: whatever is saved gets the panel's own place, and it returns there.
use super::*;
use crate::push;

#[cfg(test)]
#[path = "pushing_tests.rs"]
mod tests;

#[derive(Clone, Copy)]
pub(super) struct Pushed {
    distance: i32,
    /// The upper left corner on the screen. Anywhere else, the panel was moved.
    pub(super) shown: (i32, i32),
    /// The upper left corner of its own place.
    pub(super) own: (i32, i32),
}

struct Placed {
    hwnd: usize,
    index: usize,
    monitor: HMONITOR,
    work: RECT,
    tolerance: i32,
    /// Its own folded place.
    folded: RECT,
    /// Where it is on the screen now. While it is unfolded under the pointer, this is
    /// the folded place there.
    shown: RECT,
    open: bool,
    /// How far it is moved down at the moment.
    distance: i32,
}
impl Placed {
    fn height(&self) -> i32 {
        self.shown.bottom - self.shown.top
    }
    fn bounds(&self, distance: i32) -> RECT {
        let folded = lowered(self.folded, distance);
        if self.open {
            resized_panel_bounds(folded, self.height(), self.work)
        } else {
            folded
        }
    }
    fn lower_edge(&self, distance: i32) -> Option<i32> {
        let folded = lowered(self.folded, distance);
        let fits = if self.open && distance != self.distance {
            folded.top + self.height() <= self.work.bottom
        } else {
            // One that was opened down there moves up as far as necessary, like
            // every panel near the bottom.
            folded.bottom <= self.work.bottom
        };
        (distance == 0 || fits).then(|| self.bounds(distance).bottom)
    }
}
fn lowered(area: RECT, distance: i32) -> RECT {
    RECT {
        top: area.top + distance,
        bottom: area.bottom + distance,
        ..area
    }
}

impl App {
    /// Where an open panel is folded, on the screen.
    fn folded_strip(&self, hwnd: usize, shown: RECT) -> RECT {
        let top = match self.windows[&hwnd].folded_place {
            Some((folded, opened)) if (opened.left, opened.top) == (shown.left, shown.top) => {
                folded.top
            }
            _ => shown.top,
        };
        RECT {
            top,
            bottom: top + chrome::scale(hwnd as _, PANEL_HEADER_HEIGHT),
            ..shown
        }
    }
    fn placed(&self) -> Vec<Placed> {
        self.windows
            .iter()
            .filter_map(|(hwnd, window)| {
                let index = self.panel_index(*hwnd)?;
                let open = !self.settings.windows[index].is_collapsed;
                let mut shown = RECT::default();
                unsafe {
                    GetWindowRect(*hwnd as _, &mut shown);
                }
                let shown = window
                    .hover_restore
                    .or_else(|| motion::destination(*hwnd as _))
                    .unwrap_or(shown);
                let distance = window
                    .pushed
                    .filter(|pushed| pushed.shown == (shown.left, shown.top))
                    .map_or(0, |pushed| pushed.distance);
                let strip = if open {
                    self.folded_strip(*hwnd, shown)
                } else {
                    shown
                };
                let folded = lowered(strip, -distance);
                let mut info = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..unsafe { std::mem::zeroed() }
                };
                let monitor = unsafe { MonitorFromRect(&folded, MONITOR_DEFAULTTONEAREST) };
                if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
                    return None;
                }
                Some(Placed {
                    hwnd: *hwnd,
                    index,
                    monitor,
                    work: info.rcWork,
                    tolerance: chrome::scale(*hwnd as _, 2),
                    folded,
                    shown,
                    open,
                    distance,
                })
            })
            .collect()
    }
    /// Moves the panels below an open one down, and back when it is folded, hidden,
    /// moved or removed. A grid that is kept with open panels makes room on its own.
    pub(super) fn push_panels(&mut self) {
        unsafe {
            KillTimer(self.main, PUSH_TIMER);
        }
        if !self.displays_settled() {
            return;
        }
        let placed = self.placed();
        let grid = self
            .settings
            .grid
            .as_ref()
            .is_some_and(|grid| grid.active && !grid.fold);
        let visible: Vec<_> = placed
            .iter()
            .filter(|panel| !grid && !self.settings.windows[panel.index].hidden())
            .collect();
        let panels: Vec<_> = visible
            .iter()
            .map(|panel| push::Panel {
                folded: (
                    panel.folded.left,
                    panel.folded.top,
                    panel.folded.right,
                    panel.folded.bottom,
                ),
                monitor: panel.monitor as usize,
                covers: panel.open
                    && !panel_options::Options::read(&self.settings.windows[panel.index]).push,
                gap: self.grid_gap(panel.monitor),
            })
            .collect();
        let tolerance = visible.iter().map(|panel| panel.tolerance).max();
        let distances: HashMap<usize, i32> = visible
            .iter()
            .map(|panel| panel.hwnd)
            .zip(push::distances(
                &panels,
                tolerance.unwrap_or(0),
                |index, distance| visible[index].lower_edge(distance),
            ))
            .collect();
        let distance = |panel: &Placed| distances.get(&panel.hwnd).copied().unwrap_or(0);
        // The second click of a double-click must still hit the title.
        let pause = u128::from(unsafe { GetDoubleClickTime() });
        if let Some(clicked) = placed
            .iter()
            .filter(|panel| distance(panel) != panel.distance)
            .filter_map(|panel| self.windows[&panel.hwnd].clicked)
            .map(|at| at.elapsed().as_millis())
            .filter(|elapsed| *elapsed <= pause)
            .min()
        {
            unsafe {
                SetTimer(self.main, PUSH_TIMER, (pause - clicked) as u32 + 20, None);
            }
            return;
        }
        for panel in placed {
            let distance = distance(&panel);
            self.show_at(&panel, distance);
        }
    }
    fn show_at(&mut self, panel: &Placed, distance: i32) {
        let own = panel.bounds(0);
        let mut shown = panel.shown;
        if distance != panel.distance {
            shown = panel.bounds(distance);
            self.restore_hover(panel.hwnd);
            self.windows.get_mut(&panel.hwnd).unwrap().folded_place =
                panel.open.then(|| (lowered(panel.folded, distance), shown));
            motion::resize(panel.hwnd as _, shown, !panel.open);
            layout(panel.hwnd as _);
        }
        self.windows.get_mut(&panel.hwnd).unwrap().pushed = (distance != 0).then_some(Pushed {
            distance,
            shown: (shown.left, shown.top),
            own: (own.left, own.top),
        });
        if distance != 0 || panel.distance != 0 {
            let settings = &mut self.settings.windows[panel.index];
            settings.left = own.left as f64;
            settings.top = own.top as f64;
        }
    }
    /// Where a panel lies that is not pushed, and otherwise its own place.
    pub(super) fn own_area(&self, hwnd: usize, shown: RECT) -> RECT {
        match self.windows[&hwnd].pushed {
            Some(pushed) if pushed.shown == (shown.left, shown.top) => {
                let (left, top) = pushed.own;
                RECT {
                    left,
                    top,
                    right: left + shown.right - shown.left,
                    bottom: top + shown.bottom - shown.top,
                }
            }
            _ => shown,
        }
    }
    /// Where a panel dropped at `area` would lie if no other one were pushed. The grid
    /// only knows those places, but the user aims at what is on the screen.
    pub(super) fn dropped_place(&self, hwnd: usize, area: RECT) -> (i32, i32) {
        let half = (area.right - area.left) / 2;
        let column: Vec<_> = self
            .placed()
            .into_iter()
            .filter(|other| {
                let overlap = area.right.min(other.shown.right) - area.left.max(other.shown.left);
                other.hwnd != hwnd
                    && !self.settings.windows[other.index].hidden()
                    && overlap >= half
            })
            .collect();
        let nearest = column.iter().min_by_key(|other| {
            let shown = other.shown;
            let away = (shown.top - area.top).max(area.top - shown.bottom).max(0);
            (away, -shown.top)
        });
        match nearest {
            Some(nearest) if column.iter().any(|other| other.distance != 0) => {
                // Anywhere on an open panel means the cell below its title.
                let cell =
                    nearest.folded.bottom - nearest.folded.top + self.grid_gap(nearest.monitor);
                let offset = (area.top - nearest.shown.top).min(cell);
                (area.left, nearest.folded.top + offset)
            }
            _ => (area.left, area.top),
        }
    }
    /// Puts all pushed panels back at once, before the panels are arranged or the
    /// program ends.
    pub(super) fn bring_back_pushed(&mut self) {
        for panel in self.placed() {
            if panel.distance != 0 {
                self.show_at(&panel, 0);
                motion::cancel_resize(panel.hwnd as _);
            }
        }
    }
    /// A panel got a new size and lies at `now` for it. If it is pushed, it still is.
    pub(super) fn fitted(&mut self, hwnd: usize, before: RECT, now: RECT) {
        let strip = self.folded_strip(hwnd, before);
        let window = self.windows.get_mut(&hwnd).unwrap();
        if let Some(pushed) = &mut window.pushed {
            if pushed.shown == (before.left, before.top) {
                pushed.shown = (now.left, now.top);
                window.folded_place = Some((strip, now));
            }
        }
    }
}
