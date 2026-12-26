//! Notices a double-click on the empty desktop.
//!
//! The desktop belongs to Explorer, so its clicks do not arrive here. Windows sends a
//! copy of the mouse input to a hidden window of its own thread. Unlike a mouse hook
//! this can neither delay nor swallow a click. It is only switched on while a panel is
//! held open.

use super::*;
use windows_sys::Win32::UI::Input::*;

/// Arrives at the main window.
pub const DOUBLE_CLICK: u32 = WM_APP + 96;
const WATCH: u32 = WM_APP + 97;

/// Runs one thread from the first use to the end of the program.
#[derive(Default)]
pub struct Clicks {
    window: usize,
    watching: bool,
}
impl Clicks {
    pub fn watch(&mut self, main: HWND, wanted: bool) {
        if self.watching == wanted {
            return;
        }
        self.watching = wanted;
        if cfg!(test) {
            return;
        }
        if self.window == 0 {
            self.window = start(main as usize);
        }
        unsafe {
            PostMessageW(self.window as _, WATCH, usize::from(wanted), 0);
        }
    }
    #[cfg(test)]
    pub fn watching(&self) -> bool {
        self.watching
    }
}
fn start(main: usize) -> usize {
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    let thread = std::thread::Builder::new()
        .name("DesktopPlus desktop clicks".into())
        .spawn(move || unsafe {
            let class = wide("DesktopPlus.Rust.DesktopClicks");
            let instance = GetModuleHandleW(null());
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance,
                lpszClassName: class.as_ptr(),
                ..std::mem::zeroed()
            });
            let window = CreateWindowExW(
                0,
                class.as_ptr(),
                null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                instance,
                null(),
            );
            MAIN.set(main);
            let _ = sender.send(window as usize);
            let mut message = MSG::default();
            while !window.is_null() && GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
                DispatchMessageW(&message);
            }
        });
    if thread.is_err() {
        return 0;
    }
    receiver.recv().unwrap_or_default()
}
thread_local! {
    static MAIN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static PAIR: std::cell::Cell<Pair> = const { std::cell::Cell::new(Pair(None)) };
}
unsafe extern "system" fn proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match message {
            WATCH => {
                PAIR.set(Pair(None));
                let device = RAWINPUTDEVICE {
                    usUsagePage: 1, // Generic desktop controls
                    usUsage: 2,     // Mouse
                    dwFlags: if w != 0 {
                        RIDEV_INPUTSINK
                    } else {
                        RIDEV_REMOVE
                    },
                    hwndTarget: if w != 0 { hwnd } else { null_mut() },
                };
                RegisterRawInputDevices(&device, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32);
                return 0;
            }
            WM_INPUT if pressed(l) => {
                let mut pointer = POINT::default();
                GetCursorPos(&mut pointer);
                let mut pair = PAIR.get();
                let double = pair.press(
                    GetMessageTime() as u32,
                    pointer,
                    empty_desktop(pointer),
                    GetDoubleClickTime(),
                    (
                        GetSystemMetrics(SM_CXDOUBLECLK),
                        GetSystemMetrics(SM_CYDOUBLECLK),
                    ),
                );
                PAIR.set(pair);
                if double {
                    PostMessageW(MAIN.get() as _, DOUBLE_CLICK, 0, 0);
                }
            }
            _ => {}
        }
        DefWindowProcW(hwnd, message, w, l)
    }
}
/// Whether the input is a press of the main mouse button.
unsafe fn pressed(input: LPARAM) -> bool {
    unsafe {
        let mut raw = RAWINPUT::default();
        let mut size = std::mem::size_of::<RAWINPUT>() as u32;
        let read = GetRawInputData(
            input as _,
            RID_INPUT,
            (&raw mut raw).cast(),
            &mut size,
            std::mem::size_of::<RAWINPUTHEADER>() as u32,
        );
        if read == u32::MAX || raw.header.dwType != RIM_TYPEMOUSE {
            return false;
        }
        // The buttons arrive as they are on the device.
        let button = if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
            RI_MOUSE_RIGHT_BUTTON_DOWN
        } else {
            RI_MOUSE_LEFT_BUTTON_DOWN
        };
        u32::from(raw.data.mouse.Anonymous.Anonymous.usButtonFlags) & button as u32 != 0
    }
}
/// The first of two clicks, if it was on the empty desktop.
#[derive(Clone, Copy)]
struct Pair(Option<(u32, POINT)>);
impl Pair {
    fn press(
        &mut self,
        time: u32,
        at: POINT,
        empty: bool,
        interval: u32,
        (width, height): (i32, i32),
    ) -> bool {
        let first = self.0.take();
        if !empty {
            return false;
        }
        if first.is_some_and(|(before, place)| {
            time.wrapping_sub(before) <= interval
                && (at.x - place.x).abs() * 2 <= width
                && (at.y - place.y).abs() * 2 <= height
        }) {
            return true;
        }
        self.0 = Some((time, at));
        false
    }
}
/// Whether the point is on the desktop and no icon is selected there. A click on an
/// icon selects it, so the second click of a double-click on an icon finds one.
fn empty_desktop(point: POINT) -> bool {
    unsafe {
        let under = WindowFromPoint(point);
        let root = GetAncestor(under, GA_ROOT);
        if !matches!(class(root).as_str(), "Progman" | "WorkerW") {
            return false;
        }
        let list = if class(under) == "SysListView32" {
            under
        } else {
            let view = if class(under) == "SHELLDLL_DefView" {
                under
            } else {
                FindWindowExW(root, null_mut(), wide("SHELLDLL_DefView").as_ptr(), null())
            };
            if view.is_null() {
                null_mut()
            } else {
                FindWindowExW(view, null_mut(), wide("SysListView32").as_ptr(), null())
            }
        };
        if list.is_null() || IsWindowVisible(list) == 0 {
            return true;
        }
        let mut selected = 0;
        SendMessageTimeoutW(
            list,
            LVM_GETSELECTEDCOUNT,
            0,
            0,
            SMTO_ABORTIFHUNG,
            200,
            &mut selected,
        ) != 0
            && selected == 0
    }
}
fn class(hwnd: HWND) -> String {
    let mut name = [0; 64];
    let length = unsafe { GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32) };
    String::from_utf16_lossy(&name[..length.max(0) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_two_quick_clicks_on_the_empty_desktop_count() {
        let at = |x, y| POINT { x, y };
        let run = |clicks: &[(u32, POINT, bool)]| {
            let mut pair = Pair(None);
            clicks
                .iter()
                .map(|(time, point, empty)| pair.press(*time, *point, *empty, 500, (4, 4)))
                .collect::<Vec<_>>()
        };
        let place = at(100, 100);
        assert_eq!(
            run(&[(0, place, true), (300, at(101, 99), true)]),
            [false, true]
        );
        // The third click starts a new pair.
        assert_eq!(
            run(&[(0, place, true), (200, place, true), (400, place, true)]),
            [false, true, false]
        );
        // Too slow, too far away, or an icon is selected.
        assert_eq!(
            run(&[(0, place, true), (501, place, true), (900, place, true)]),
            [false, false, true]
        );
        assert_eq!(
            run(&[(0, place, true), (100, at(103, 100), true)]),
            [false, false]
        );
        assert_eq!(
            run(&[(0, place, true), (100, place, false)]),
            [false, false]
        );
        assert_eq!(
            run(&[(0, place, false), (100, place, true)]),
            [false, false]
        );
        // The time of Windows starts again after 49 days.
        assert_eq!(
            run(&[(u32::MAX - 50, place, true), (50, place, true)]),
            [false, true]
        );
    }
}
