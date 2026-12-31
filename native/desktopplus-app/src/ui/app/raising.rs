//! Keeping the panels in front of the windows of other programs. A short press of
//! the keys leaves them there, holding the keys shows them only for that time.
use super::*;
use std::time::Duration;

/// Keys that are released within this time were pressed, not held.
const SHORT_PRESS: Duration = Duration::from_millis(500);

impl App {
    /// The keys were pressed. They do not repeat while they are held.
    pub(super) fn foreground_keys(&mut self) {
        if self.foreground {
            self.set_foreground(false);
            return;
        }
        self.activate_foreground_panel();
        self.set_foreground(true);
        self.foreground_pressed = Some(Instant::now());
    }
    /// The command in the menu beside the clock.
    pub(super) fn bring_to_front(&mut self) {
        self.set_foreground(false);
        self.activate_foreground_panel();
        // The menu belongs to the main window, which nobody wants to return to.
        self.foreground_restore = None;
        self.set_foreground(true);
    }
    /// Runs all the time while the panels are in front.
    pub(super) fn watch_foreground(&mut self) {
        if !self.foreground {
            return;
        }
        if let Some(pressed) = self.foreground_pressed {
            if hotkey_held(&self.settings.global_shortcuts.foreground_panels_hotkey) {
                return;
            }
            if pressed.elapsed() < SHORT_PRESS {
                self.foreground_pressed = None;
            } else {
                self.set_foreground(false);
            }
            return;
        }
        // While a mouse button is down, a file from the other window may be on its
        // way to a panel.
        let dragging = [VK_LBUTTON, VK_RBUTTON]
            .iter()
            .any(|button| unsafe { GetAsyncKeyState(*button as i32) } < 0);
        if !dragging && self.left_for(unsafe { GetForegroundWindow() }) {
            self.set_foreground(false);
        }
    }
    /// Whether the person went on to another program or to the main window. Panels
    /// in front would cover it. Menus and questions of a panel belong to the panel.
    pub(super) fn left_for(&self, window: HWND) -> bool {
        // For a moment no window is active, for example while one closes.
        if window.is_null() {
            return false;
        }
        let mut process = 0;
        unsafe {
            GetWindowThreadProcessId(window, &mut process);
            process != std::process::id() || GetAncestor(window, GA_ROOTOWNER) == self.main
        }
    }
}
