use super::*;

/// Panels that expand under the pointer are only kept open until the program ends.
pub(super) fn start_folded(settings: &mut Settings) {
    for panel in &mut settings.windows {
        if !panel.is_collapsed && panel_options::Options::read(panel).hover {
            panel.is_collapsed = true;
            panel.height = f64::from(PANEL_HEADER_HEIGHT);
        }
    }
}

/// All windows from front to back. Asking for one neighbor after the other would
/// end too early when a program closes a window in the meantime.
pub(super) fn all_windows() -> Vec<HWND> {
    unsafe extern "system" fn add(
        window: HWND,
        list: windows_sys::Win32::Foundation::LPARAM,
    ) -> windows_sys::core::BOOL {
        unsafe { &mut *(list as *mut Vec<HWND>) }.push(window);
        1
    }
    let mut list: Vec<HWND> = Vec::new();
    unsafe {
        EnumWindows(Some(add), &mut list as *mut Vec<HWND> as _);
    }
    list
}

impl App {
    pub(super) fn header_double_click(&mut self, hwnd: usize) -> Result<(), String> {
        let Some(index) = self.panel_index(hwnd) else {
            return Ok(());
        };
        let options = panel_options::Options::read(&self.settings.windows[index]);
        if options.collapse == "button" {
            return Ok(());
        }
        if !options.hover {
            return self.command(hwnd, COLLAPSE);
        }
        // Its first click has already opened or folded the panel.
        let clicked = self.windows[&hwnd].clicked.is_some_and(|at| {
            at.elapsed().as_millis() <= u128::from(unsafe { GetDoubleClickTime() })
        });
        if !clicked {
            self.header_click(hwnd, false);
            self.windows.get_mut(&hwnd).unwrap().clicked = None;
        }
        Ok(())
    }
    /// Panels that expand under the pointer: a click on the title opens the panel and
    /// folds the others opened this way, the next click folds it. With Ctrl the others
    /// stay open. If only the button may fold the panel, a click just keeps it open.
    pub(super) fn header_click(&mut self, hwnd: usize, more: bool) {
        let Some(index) = self.panel_index(hwnd) else {
            return;
        };
        let options = panel_options::Options::read(&self.settings.windows[index]);
        if !options.hover {
            return;
        }
        self.windows.get_mut(&hwnd).unwrap().clicked = Some(Instant::now());
        if self.settings.windows[index].is_collapsed {
            if !self.hold_open(hwnd, false) {
                self.set_panel_collapsed(hwnd, false);
            }
            if !more {
                self.fold_kept_open(Some(hwnd));
            }
        } else if options.collapse != "button" {
            self.set_panel_collapsed(hwnd, true);
        }
        self.changed();
    }
    /// The panels that expand under the pointer and were opened with a click.
    fn kept_open(&self) -> Vec<usize> {
        self.stacked()
            .into_iter()
            .filter(|hwnd| {
                self.panel_index(*hwnd).is_some_and(|index| {
                    let panel = &self.settings.windows[index];
                    !panel.is_collapsed && panel_options::Options::read(panel).hover
                })
            })
            .collect()
    }
    pub(super) fn fold_kept_open(&mut self, except: Option<usize>) {
        for hwnd in self.kept_open() {
            if Some(hwnd) != except {
                self.set_panel_collapsed(hwnd, true);
            }
        }
    }
    /// Clicks on the desktop only matter while there is something to fold.
    pub(super) fn watch_desktop(&mut self) {
        let wanted = self.settings.fold_on_desktop_double_click && !self.kept_open().is_empty();
        self.desktop_clicks.watch(self.main, wanted);
    }
    /// Panels opened with a click are folded at the next start, in their own place and
    /// not where opening near the bottom has moved them.
    pub(super) fn fold_for_next_start(&mut self) {
        self.bring_back_pushed();
        for hwnd in self.kept_open() {
            let index = self.panel_index(hwnd).unwrap();
            let panel = &mut self.settings.windows[index];
            if let Some((folded, opened)) = self.windows[&hwnd].folded_place {
                if (panel.left, panel.top) == (opened.left as f64, opened.top as f64) {
                    panel.top = folded.top as f64;
                }
            }
        }
        start_folded(&mut self.settings);
        self.settings.remember_places();
    }
    /// Whether the user has just put the panel somewhere else. A click on the title
    /// or a new size also ends such an operation, but moves nothing.
    pub(super) fn was_moved(&self, hwnd: usize) -> bool {
        let (Some(window), Some(index)) = (self.windows.get(&hwnd), self.panel_index(hwnd)) else {
            return false;
        };
        let panel = &self.settings.windows[index];
        let before = match window.hover_restore {
            Some(folded) => arrange::opened_bounds(folded, panel.expanded_height.max(220.0) as i32),
            None => {
                let (left, top) = window
                    .pushed
                    .map_or((panel.left as i32, panel.top as i32), |pushed| pushed.shown);
                RECT {
                    left,
                    top,
                    right: left + panel.width as i32,
                    bottom: top + panel.height as i32,
                }
            }
        };
        let mut now = RECT::default();
        unsafe {
            GetWindowRect(hwnd as _, &mut now);
            let size = |area: &RECT| (area.right - area.left, area.bottom - area.top);
            (now.left, now.top) != (before.left, before.top)
                // Another monitor can also change the size.
                && (size(&now) == size(&before)
                    || MonitorFromRect(&now, MONITOR_DEFAULTTONEAREST)
                        != MonitorFromRect(&before, MONITOR_DEFAULTTONEAREST))
        }
    }
    fn held(&self, hwnd: usize) -> bool {
        self.windows[&hwnd].held
            && self
                .panel_index(hwnd)
                .is_some_and(|index| !self.settings.windows[index].is_collapsed)
    }
    /// A click on the title keeps a panel open that has unfolded under the pointer.
    /// Returns whether it was one.
    pub(super) fn hold_open(&mut self, hwnd: usize, moved: bool) -> bool {
        let Some(index) = self.panel_index(hwnd) else {
            return false;
        };
        let window = self.windows.get_mut(&hwnd).unwrap();
        let Some(folded) = window.hover_restore.take() else {
            return false;
        };
        let mut opened = RECT::default();
        unsafe {
            GetWindowRect(hwnd as _, &mut opened);
        }
        let opened = motion::destination(hwnd as _).unwrap_or(opened);
        window.folded_place = (!moved).then_some((folded, opened));
        window.pushed = window.pushed.filter(|_| !moved);
        if let Some(pushed) = &mut window.pushed {
            pushed.shown = (opened.left, opened.top);
        }
        window.held = true;
        self.settings.windows[index].is_collapsed = false;
        self.bring_before_others(hwnd);
        true
    }
    /// All panels from back to front: the one that unfolded last comes last, and
    /// panels opened with a click are in front of all others.
    pub(super) fn stacked(&self) -> Vec<usize> {
        let mut stacked: Vec<_> = self.windows.keys().copied().collect();
        stacked.sort_by_key(|hwnd| {
            let unfolded = self.windows[hwnd].unfolded;
            (self.held(*hwnd), unfolded, self.panel_index(*hwnd))
        });
        stacked
    }
    /// Puts an unfolding panel in front of the other panels, without a click and
    /// without covering the windows of other programs. Only panels that were opened
    /// with a click stay ahead of one that unfolds under the pointer.
    fn bring_before_others(&mut self, hwnd: usize) {
        self.windows.get_mut(&hwnd).unwrap().unfolded = Some(Instant::now());
        let topmost = |window: HWND| unsafe {
            GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0
        };
        // Another program may close the window that was found as the neighbor.
        for _ in 0..3 {
            let order = all_windows();
            let mut panels = order.iter().enumerate().filter(|(_, window)| {
                self.windows.contains_key(&(**window as usize))
                    && unsafe { IsWindowVisible(**window) } != 0
            });
            let mut front = panels.next();
            let mut ahead = null_mut();
            if !self.windows[&hwnd].held {
                while let Some((_, window)) = front
                    .filter(|(_, window)| **window as usize != hwnd && self.held(**window as usize))
                {
                    ahead = *window;
                    front = panels.next();
                }
            }
            let Some((position, front)) = front else {
                return;
            };
            if *front as usize == hwnd || unsafe { IsWindowVisible(hwnd as _) } == 0 {
                return;
            }
            // Take the place directly in front of the panel that is ahead now.
            let above = position.checked_sub(1).map(|index| order[index]);
            let above = if !ahead.is_null() {
                ahead
            } else if topmost(*front) {
                HWND_TOPMOST
            } else {
                above.filter(|above| !topmost(*above)).unwrap_or(HWND_TOP)
            };
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            if unsafe { SetWindowPos(hwnd as _, above, 0, 0, 0, 0, flags) } != 0 {
                return;
            }
        }
    }
    fn stop_hover_tracking(&self, hwnd: usize) {
        unsafe {
            KillTimer(hwnd as _, HOVER_TIMER);
        }
        VIEWS.with(|views| {
            if let Some(view) = views.borrow_mut().get_mut(&hwnd) {
                view.hover_tracking = false;
            }
        });
    }
    pub(super) fn set_panel_collapsed(&mut self, hwnd: usize, collapsed: bool) {
        let Some(index) = self.panel_index(hwnd) else {
            return;
        };
        self.capture_geometry();
        self.stop_hover_tracking(hwnd);
        self.windows.get_mut(&hwnd).unwrap().held = !collapsed;
        if !collapsed {
            self.bring_before_others(hwnd);
        }
        let panel = &mut self.settings.windows[index];
        let was_collapsed = std::mem::replace(&mut panel.is_collapsed, collapsed);
        let suppress = collapsed && panel_options::Options::read(panel).hover;
        self.windows.get_mut(&hwnd).unwrap().hover_suppressed = suppress;
        unsafe {
            let mut bounds = RECT::default();
            GetWindowRect(hwnd as _, &mut bounds);
            bounds = motion::destination(hwnd as _).unwrap_or(bounds);
            let height = if collapsed {
                chrome::scale(hwnd as _, PANEL_HEADER_HEIGHT)
            } else {
                panel.expanded_height.max(200.0) as i32
            };
            let mut monitor = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..std::mem::zeroed()
            };
            if GetMonitorInfoW(
                MonitorFromRect(&bounds, MONITOR_DEFAULTTONEAREST),
                &mut monitor,
            ) != 0
            {
                let before = bounds;
                let window = self.windows.get_mut(&hwnd).unwrap();
                bounds = match window.folded_place.take() {
                    // Near the bottom, opening has moved the panel up.
                    Some((folded, opened))
                        if collapsed && (opened.left, opened.top) == (before.left, before.top) =>
                    {
                        fit_panel_bounds(
                            RECT {
                                top: folded.top,
                                bottom: folded.top + height,
                                ..before
                            },
                            monitor.rcWork,
                        )
                    }
                    _ => resized_panel_bounds(before, height, monitor.rcWork),
                };
                if was_collapsed && !collapsed {
                    window.folded_place = Some((before, bounds));
                }
            } else {
                bounds.bottom = bounds.top + height;
            }
            if let Some(pushed) = &mut self.windows.get_mut(&hwnd).unwrap().pushed {
                pushed.shown = (bounds.left, bounds.top);
            }
            motion::resize(hwnd as _, bounds, collapsed);
            if suppress {
                // A manual collapse stays closed until the pointer leaves;
                // otherwise the next cursor message would reopen it at once.
                VIEWS.with(|views| {
                    if let Some(view) = views.borrow_mut().get_mut(&hwnd) {
                        view.hover_tracking = true;
                    }
                });
                SetTimer(hwnd as _, HOVER_TIMER, 32, None);
            }
        }
        layout(hwnd as _);
        self.changed();
    }
    pub(super) fn apply_panel_theme(&self, hwnd: usize) {
        let Some(index) = self.panel_index(hwnd) else {
            return;
        };
        let panel = &self.settings.windows[index];
        let theme = self.settings.panel_theme(panel);
        PANEL_PALETTES.with(|palettes| {
            palettes.borrow_mut().insert(hwnd, Palette::new(&theme));
        });
        backdrop::set(hwnd as _, panel.picture.as_ref());
        refresh_theme(hwnd as _);
        glass::apply(hwnd as _, &theme);
    }
    pub(super) fn restore_hover(&mut self, hwnd: usize) {
        motion::cancel_resize(hwnd as _);
        let rect = self
            .windows
            .get_mut(&hwnd)
            .and_then(|window| window.hover_restore.take());
        unsafe {
            KillTimer(hwnd as _, HOVER_TIMER);
        }
        VIEWS.with(|views| {
            if let Some(view) = views.borrow_mut().get_mut(&hwnd) {
                view.hover_tracking = false;
                if rect.is_some() {
                    view.collapsed = true;
                }
            }
        });
        if let Some(rect) = rect {
            unsafe {
                SetWindowPos(
                    hwnd as _,
                    null_mut(),
                    rect.left,
                    rect.top,
                    rect.right - rect.left,
                    rect.bottom - rect.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            layout(hwnd as _);
        }
    }
    pub(super) fn hover(&mut self, hwnd: usize) {
        unsafe {
            if IsWindowEnabled(hwnd as _) == 0 {
                return;
            }
            let mut gui = GUITHREADINFO {
                cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
                ..std::mem::zeroed()
            };
            GetGUIThreadInfo(0, &mut gui);
            if gui.flags & GUI_INMENUMODE != 0 || !GetCapture().is_null() {
                return;
            }
            let mut pointer = POINT::default();
            GetCursorPos(&mut pointer);
            let mut rect = RECT::default();
            GetWindowRect(hwnd as _, &mut rect);
            let under = WindowFromPoint(pointer);
            let inside = PtInRect(&rect, pointer) != 0
                && (under == hwnd as _ || IsChild(hwnd as _, under) != 0);
            self.hover_at(hwnd, inside, rect);
        }
    }
    pub(super) fn hover_at(&mut self, hwnd: usize, inside: bool, rect: RECT) {
        let Some(index) = self.panel_index(hwnd) else {
            return;
        };
        if !panel_options::Options::read(&self.settings.windows[index]).hover {
            let window = self.windows.get_mut(&hwnd).unwrap();
            window.hover_suppressed = false;
            self.restore_hover(hwnd);
            return;
        }
        if !self.settings.windows[index].is_collapsed {
            // Timer events already queued before pinning must not undo it or
            // finish an in-progress expansion early.
            self.stop_hover_tracking(hwnd);
            return;
        }
        unsafe {
            let window = self.windows.get_mut(&hwnd).unwrap();
            if inside {
                if window.hover_suppressed {
                    return;
                }
                if window.hover_restore.is_none() && self.settings.windows[index].is_collapsed {
                    let collapsed = motion::destination(hwnd as _).unwrap_or(rect);
                    window.hover_restore = Some(collapsed);
                    let mut monitor = MONITORINFO {
                        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                        ..std::mem::zeroed()
                    };
                    GetMonitorInfoW(
                        MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST),
                        &mut monitor,
                    );
                    let expanded = resized_panel_bounds(
                        collapsed,
                        self.settings.windows[index].expanded_height.max(220.0) as i32,
                        monitor.rcWork,
                    );
                    self.bring_before_others(hwnd);
                    motion::resize(hwnd as _, expanded, false);
                }
            } else {
                window.hover_suppressed = false;
                if let Some(collapsed) = window.hover_restore.take() {
                    // Start returning on the first leave check, instead of waiting
                    // another 280 ms. Keep tracking so re-entry can reverse smoothly.
                    motion::resize(hwnd as _, collapsed, true);
                } else if !motion::resizing(hwnd as _) {
                    self.restore_hover(hwnd);
                }
            }
        }
    }
    pub(super) fn fit_contents(&mut self, hwnd: usize, fit_width: bool) -> bool {
        self.restore_hover(hwnd);
        let Some(index) = self.panel_index(hwnd) else {
            return false;
        };
        let panel = &mut self.settings.windows[index];
        let view = panel.active().view_mode.as_str();
        let list = control(hwnd as _, LIST);
        let changed;
        unsafe {
            let count = SendMessageW(list, LVM_GETITEMCOUNT, 0, 0) as i32;
            let mut bounds = RECT::default();
            GetWindowRect(hwnd as _, &mut bounds);
            let mut monitor = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..std::mem::zeroed()
            };
            GetMonitorInfoW(
                MonitorFromRect(&bounds, MONITOR_DEFAULTTONEAREST),
                &mut monitor,
            );
            let original = bounds;
            let mut client = RECT::default();
            GetClientRect(list, &mut client);
            let mut list_window = RECT::default();
            GetWindowRect(list, &mut list_window);
            let side_space = (bounds.right - bounds.left) - (client.right - client.left);
            let (cell_width, cell_height) = images::cell(hwnd as _);
            if fit_width {
                let content_width = if view == "details" {
                    (0..10)
                        .map(|i| SendMessageW(list, LVM_GETCOLUMNWIDTH, i, 0) as i32)
                        .sum::<i32>()
                } else if count > 0 {
                    let mut first = RECT {
                        left: LVIR_BOUNDS as i32,
                        ..Default::default()
                    };
                    SendMessageW(list, LVM_GETITEMRECT, 0, &mut first as *mut RECT as isize);
                    let mut columns = 1;
                    for index in 1..count.min(512) {
                        let mut item = RECT {
                            left: LVIR_BOUNDS as i32,
                            ..Default::default()
                        };
                        if SendMessageW(
                            list,
                            LVM_GETITEMRECT,
                            index as usize,
                            &mut item as *mut RECT as isize,
                        ) == 0
                            || item.top != first.top
                        {
                            break;
                        }
                        columns += 1;
                    }
                    first.left
                        + columns * images::minimum_cell(hwnd as _).0
                        + chrome::scale(hwnd as _, 2)
                } else {
                    cell_width
                };
                bounds.right =
                    bounds.left + (content_width + side_space).max(chrome::scale(hwnd as _, 220));
                // Centering the icon grid splits leftover pixels anew for every
                // width, so a fitted panel can differ by a pixel forever.
                if (bounds.right - original.right).abs() <= chrome::scale(hwnd as _, 4) {
                    return false;
                }
            } else {
                let content_height = if view == "details" {
                    let mut row = RECT {
                        left: LVIR_BOUNDS as i32,
                        ..Default::default()
                    };
                    // Rows grow with the font and the icons, so ask the list.
                    let row =
                        if SendMessageW(list, LVM_GETITEMRECT, 0, &mut row as *mut RECT as isize)
                            != 0
                        {
                            row.bottom - row.top
                        } else {
                            chrome::content_scale(hwnd as _, 30)
                        };
                    let mut header = RECT::default();
                    GetWindowRect(SendMessageW(list, LVM_GETHEADER, 0, 0) as HWND, &mut header);
                    count * row + header.bottom - header.top
                } else {
                    let columns = ((client.right - client.left) / cell_width).max(1);
                    ((count + columns - 1) / columns) * cell_height + chrome::scale(hwnd as _, 8)
                };
                let outside = (bounds.bottom - bounds.top) - (client.bottom - client.top);
                bounds.bottom =
                    bounds.top + (content_height + outside).max(chrome::scale(hwnd as _, 160));
                panel.is_collapsed = false;
                VIEWS.with(|v| {
                    if let Some(v) = v.borrow_mut().get_mut(&hwnd) {
                        v.collapsed = false;
                    }
                });
            }
            bounds = fit_panel_bounds(bounds, monitor.rcWork);
            changed = bounds.right - bounds.left != original.right - original.left
                || bounds.bottom - bounds.top != original.bottom - original.top;
            SetWindowPos(
                hwnd as _,
                null_mut(),
                bounds.left,
                bounds.top,
                bounds.right - bounds.left,
                bounds.bottom - bounds.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            self.fitted(hwnd, original, bounds);
        }
        self.capture_geometry();
        self.changed();
        changed
    }
}
