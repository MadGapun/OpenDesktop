use super::*;
use windows_sys::Win32::Foundation::LPARAM;

/// Describes the connected monitors by position, size and scaling.
fn arrangement() -> String {
    unsafe extern "system" fn add(
        monitor: HMONITOR,
        _: HDC,
        bounds: *mut RECT,
        list: LPARAM,
    ) -> windows_sys::core::BOOL {
        let list = unsafe { &mut *(list as *mut Vec<String>) };
        let bounds = unsafe { &*bounds };
        let (mut dpi, mut vertical) = (0, 0);
        unsafe {
            GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut vertical);
        }
        list.push(format!(
            "{}x{}@{},{}:{dpi}",
            bounds.right - bounds.left,
            bounds.bottom - bounds.top,
            bounds.left,
            bounds.top
        ));
        1
    }
    let mut list: Vec<String> = Vec::new();
    unsafe {
        EnumDisplayMonitors(
            null_mut(),
            null(),
            Some(add),
            &mut list as *mut Vec<String> as LPARAM,
        );
    }
    list.sort();
    list.join(" ")
}

pub(super) fn fit_to_monitor(bounds: RECT) -> RECT {
    unsafe {
        let mut monitor = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..std::mem::zeroed()
        };
        if GetMonitorInfoW(
            MonitorFromRect(&bounds, MONITOR_DEFAULTTONEAREST),
            &mut monitor,
        ) == 0
        {
            return bounds;
        }
        fit_panel_bounds(bounds, monitor.rcWork)
    }
}

impl App {
    /// Before panels are opened: takes the places that belong to the monitors.
    pub(super) fn use_displays(&mut self) -> bool {
        self.settings.use_displays(&arrangement())
    }
    /// While monitors change, Windows moves panels away. Those places are not
    /// what the user chose and must not be remembered.
    pub(super) fn displays_settled(&mut self) -> bool {
        if !self.displays_changing
            && self
                .settings
                .panel_places
                .first()
                .is_some_and(|places| places.displays != arrangement())
        {
            self.displays_changing();
        }
        !self.displays_changing
    }
    pub(super) fn displays_changing(&mut self) {
        self.displays_changing = true;
        unsafe {
            // Several changes follow each other when a dock is connected.
            SetTimer(self.main, DISPLAY_TIMER, 1000, None);
        }
    }
    pub(super) fn arrange_displays(&mut self) {
        unsafe {
            let mut gui = GUITHREADINFO {
                cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
                ..std::mem::zeroed()
            };
            GetGUIThreadInfo(0, &mut gui);
            if gui.flags & GUI_INMOVESIZE != 0 {
                return;
            }
            KillTimer(self.main, DISPLAY_TIMER);
        }
        let known = self.use_displays();
        for hwnd in self.windows.keys().copied().collect::<Vec<_>>() {
            self.restore_hover(hwnd);
            let window = self.windows.get_mut(&hwnd).unwrap();
            window.folded_place = None;
            // The saved place is its own one, not the place it was pushed to.
            let known = known || window.pushed.take().is_some();
            let Some(index) = self.panel_index(hwnd) else {
                continue;
            };
            let panel = &self.settings.windows[index];
            // The first move can change the scaling, and with it the size.
            for _ in 0..2 {
                let mut bounds = RECT::default();
                unsafe {
                    GetWindowRect(hwnd as _, &mut bounds);
                }
                if known {
                    let height = if panel.is_collapsed {
                        chrome::scale(hwnd as _, PANEL_HEADER_HEIGHT)
                    } else {
                        panel.expanded_height as i32
                    };
                    bounds = RECT {
                        left: panel.left as i32,
                        top: panel.top as i32,
                        right: (panel.left + panel.width) as i32,
                        bottom: panel.top as i32 + height,
                    };
                }
                bounds = fit_to_monitor(bounds);
                unsafe {
                    SetWindowPos(
                        hwnd as _,
                        null_mut(),
                        bounds.left,
                        bounds.top,
                        bounds.right - bounds.left,
                        bounds.bottom - bounds.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            }
        }
        self.displays_changing = false;
        self.capture_geometry();
        self.changed();
    }
}
