//! Background pictures of panels. A worker prepares the pixels in the size of the
//! panel; painting only copies them, so hovering and scrolling cost the same as before.
use super::*;
use crate::{
    model::Picture,
    picture::{self, View},
    shell::Bitmap,
};
use std::{
    path::Path,
    sync::mpsc::{Receiver, Sender, channel},
};

pub const READY: u32 = WM_APP + 95;
/// A larger panel gets a smaller picture that is stretched while painting.
const MAX_PIXELS: f64 = 8_000_000.0;

struct Shown {
    view: View,
    size: (i32, i32),
    bitmap: Bitmap,
}
struct Entry {
    view: View,
    shown: Option<Shown>,
    waiting: bool,
    failed: bool,
}
enum Job {
    Render(usize, View, (i32, i32)),
    Keep(usize, PathBuf, PathBuf),
}
enum Answer {
    Rendered(usize, View, (i32, i32), Option<Bitmap>),
    Kept(PathBuf, PathBuf),
}
struct Loader {
    jobs: Sender<Job>,
    answers: Receiver<Answer>,
}
impl Loader {
    fn start() -> Option<Self> {
        let (jobs, work) = channel();
        let (results, answers) = channel();
        std::thread::Builder::new()
            .name("DesktopPlus pictures".into())
            .spawn(move || {
                use windows_sys::Win32::System::Com::*;
                unsafe {
                    CoInitializeEx(null(), COINIT_MULTITHREADED as u32);
                }
                for job in work {
                    let (window, answer, message) = match job {
                        Job::Render(window, view, size) => {
                            // A damaged file must not take the program down.
                            let bitmap = std::panic::catch_unwind(|| {
                                picture::render(&view, size.0 as u32, size.1 as u32)
                            })
                            .unwrap_or_default();
                            (window, Answer::Rendered(window, view, size, bitmap), READY)
                        }
                        Job::Keep(window, from, folder) => match picture::keep(&from, &folder) {
                            Some(to) => (window, Answer::Kept(from, to), crate::worker::WAKE),
                            None => continue,
                        },
                    };
                    if results.send(answer).is_err() {
                        break;
                    }
                    unsafe {
                        PostMessageW(window as _, message, 0, 0);
                    }
                }
                unsafe {
                    CoUninitialize();
                }
            })
            .ok()?;
        Some(Self { jobs, answers })
    }
}
thread_local! {
    static ENTRIES: RefCell<HashMap<usize, Entry>> = RefCell::new(HashMap::new());
    static LOADER: RefCell<Option<Loader>> = const { RefCell::new(None) };
    static KEPT: RefCell<Vec<(PathBuf, PathBuf)>> = const { RefCell::new(Vec::new()) };
}
fn send(job: Job) -> bool {
    LOADER.with(|loader| {
        let mut loader = loader.borrow_mut();
        if loader.is_none() {
            *loader = Loader::start();
        }
        loader
            .as_ref()
            .is_some_and(|loader| loader.jobs.send(job).is_ok())
    })
}

/// Sets or removes the picture. The palette of the window must be current.
pub fn set(hwnd: HWND, picture: Option<&Picture>) {
    let Some(picture) = picture.filter(|picture| picture.shown()) else {
        release(hwnd);
        return;
    };
    let view = View {
        path: Path::new(&picture.path).into(),
        mode: picture.mode,
        dim: picture.dim.into(),
        zoom: picture.zoom.into(),
        left: picture.left.into(),
        top: picture.top.into(),
        background: with_palette(hwnd, |p| p.background),
        dpi: unsafe { GetDpiForWindow(hwnd) }.max(96),
    };
    ENTRIES.with(|entries| {
        let mut entries = entries.borrow_mut();
        let entry = entries.entry(hwnd as usize).or_insert_with(|| Entry {
            view: view.clone(),
            shown: None,
            waiting: false,
            failed: false,
        });
        if entry.view != view {
            // The previous picture stays until the new one is ready.
            entry.view = view;
            entry.failed = false;
        }
    });
}
pub fn release(hwnd: HWND) {
    ENTRIES.with(|entries| entries.borrow_mut().remove(&(hwnd as usize)));
}
/// Tries pictures again that could not be read, for example after connecting a drive.
pub fn retry() {
    let failed: Vec<_> = ENTRIES.with(|entries| {
        entries
            .borrow_mut()
            .iter_mut()
            .filter_map(|(hwnd, entry)| std::mem::take(&mut entry.failed).then_some(*hwnd))
            .collect()
    });
    for hwnd in failed {
        redraw(hwnd as _);
    }
}
pub fn failed(hwnd: HWND) -> bool {
    ENTRIES.with(|entries| {
        entries
            .borrow()
            .get(&(hwnd as usize))
            .is_some_and(|entry| entry.failed)
    })
}
fn redraw(hwnd: HWND) {
    unsafe {
        RedrawWindow(
            hwnd,
            null(),
            null_mut(),
            RDW_INVALIDATE | RDW_FRAME | RDW_ALLCHILDREN | RDW_NOERASE,
        );
    }
}
/// Takes over everything the worker has finished.
pub fn receive() {
    let answers: Vec<_> = LOADER.with(|loader| {
        loader
            .borrow()
            .as_ref()
            .map(|loader| loader.answers.try_iter().collect())
            .unwrap_or_default()
    });
    for answer in answers {
        match answer {
            Answer::Kept(from, to) => KEPT.with(|kept| kept.borrow_mut().push((from, to))),
            Answer::Rendered(hwnd, view, size, bitmap) => {
                let known = ENTRIES.with(|entries| {
                    let mut entries = entries.borrow_mut();
                    let Some(entry) = entries.get_mut(&hwnd) else {
                        return false;
                    };
                    entry.waiting = false;
                    match bitmap {
                        Some(bitmap) => entry.shown = Some(Shown { view, size, bitmap }),
                        // An answer for an earlier choice says nothing about this one.
                        None if entry.view == view => {
                            entry.failed = true;
                            entry.shown = None;
                        }
                        None => {}
                    }
                    true
                });
                if known {
                    redraw(hwnd as _);
                }
            }
        }
    }
}
/// Copies a picture into the folder. The window is woken when `kept` has news.
pub fn keep(window: HWND, path: PathBuf, folder: PathBuf) {
    send(Job::Keep(window as usize, path, folder));
}
pub fn kept() -> Vec<(PathBuf, PathBuf)> {
    receive();
    KEPT.with(|kept| std::mem::take(&mut *kept.borrow_mut()))
}

/// The panel below its header, in client pixels. While a panel opens or closes
/// this is its full size, so the picture stays at rest.
fn area(owner: HWND) -> RECT {
    let mut area = RECT::default();
    unsafe {
        GetClientRect(owner, &mut area);
        if let Some(height) = motion::content_height(owner) {
            let mut outer = RECT::default();
            GetWindowRect(owner, &mut outer);
            area.bottom = height - ((outer.bottom - outer.top) - area.bottom);
        }
    }
    area.top = chrome::scale(owner, chrome::header_height(owner)).min(area.bottom);
    area
}
/// Asks for the picture if the one at hand does not fit the panel.
pub fn request(owner: HWND) {
    let wanted = ENTRIES.with(|entries| {
        entries
            .borrow()
            .get(&(owner as usize))
            .filter(|entry| !entry.waiting && !entry.failed)
            .is_some()
    });
    if !wanted {
        return;
    }
    let area = area(owner);
    let (width, height) = (area.right - area.left, area.bottom - area.top);
    if width <= 0 || height <= 0 {
        return;
    }
    let factor = (MAX_PIXELS / (width as f64 * height as f64))
        .sqrt()
        .min(1.0);
    let edge = |value: i32| ((value as f64 * factor) as i32).max(1);
    let size = (edge(width), edge(height));
    ENTRIES.with(|entries| {
        if let Some(entry) = entries.borrow_mut().get_mut(&(owner as usize)) {
            if !entry
                .shown
                .as_ref()
                .is_some_and(|shown| shown.size == size && shown.view == entry.view)
            {
                entry.waiting = send(Job::Render(owner as usize, entry.view.clone(), size));
                entry.failed = !entry.waiting;
            }
        }
    });
}

/// Secondary text needs more contrast on a picture.
pub fn muted(owner: HWND, p: &Palette) -> u32 {
    let shown = ENTRIES.with(|entries| {
        entries
            .borrow()
            .get(&(owner as usize))
            .is_some_and(|entry| entry.shown.is_some())
    });
    if shown {
        blend(p.muted, p.text, 70)
    } else {
        p.muted
    }
}

/// Fills a part of a panel's window or of one of its controls. `origin` is the
/// place of the coordinates of `dc` within the panel.
pub fn fill_from(owner: HWND, origin: POINT, dc: HDC, rect: &RECT, background: u32) {
    chrome::fill(dc, rect, background);
    ENTRIES.with(|entries| {
        let entries = entries.borrow();
        let Some(shown) = entries
            .get(&(owner as usize))
            .and_then(|entry| entry.shown.as_ref())
        else {
            return;
        };
        let mut place = area(owner);
        let mut part = RECT::default();
        unsafe {
            OffsetRect(&mut place, -origin.x, -origin.y);
            if IntersectRect(&mut part, &place, rect) == 0 {
                return;
            }
            let memory = CreateCompatibleDC(dc);
            if memory.is_null() {
                return;
            }
            let previous = SelectObject(memory, shown.bitmap.0 as _);
            let (width, height) = (place.right - place.left, place.bottom - place.top);
            if (width, height) == shown.size {
                BitBlt(
                    dc,
                    part.left,
                    part.top,
                    part.right - part.left,
                    part.bottom - part.top,
                    memory,
                    part.left - place.left,
                    part.top - place.top,
                    SRCCOPY,
                );
            } else {
                // Only until the worker has the new size, or for enormous panels.
                let saved = SaveDC(dc);
                IntersectClipRect(dc, part.left, part.top, part.right, part.bottom);
                SetStretchBltMode(dc, COLORONCOLOR);
                StretchBlt(
                    dc,
                    place.left,
                    place.top,
                    width,
                    height,
                    memory,
                    0,
                    0,
                    shown.size.0,
                    shown.size.1,
                    SRCCOPY,
                );
                RestoreDC(dc, saved);
            }
            SelectObject(memory, previous);
            DeleteDC(memory);
        }
    });
}
/// Fills a part of the client area of `window`, which is the panel or a control.
pub fn fill(owner: HWND, window: HWND, dc: HDC, rect: &RECT, background: u32) {
    let mut origin = POINT::default();
    if owner != window {
        unsafe {
            MapWindowPoints(window, owner, &mut origin, 1);
        }
    }
    fill_from(owner, origin, dc, rect, background);
}
/// The same for the whole window of a control, including its scroll bars.
pub fn fill_frame(owner: HWND, window: HWND, dc: HDC, rect: &RECT, background: u32) {
    let mut bounds = RECT::default();
    let mut origin = POINT::default();
    unsafe {
        GetWindowRect(window, &mut bounds);
        origin.x = bounds.left;
        origin.y = bounds.top;
        ScreenToClient(owner, &mut origin);
    }
    fill_from(owner, origin, dc, rect, background);
}

/// Lets the worker finish, as the message loop of the program does.
#[cfg(test)]
pub fn settle(hwnd: HWND) {
    let started = std::time::Instant::now();
    loop {
        request(hwnd);
        let waiting = ENTRIES.with(|entries| {
            entries
                .borrow()
                .get(&(hwnd as usize))
                .is_some_and(|entry| entry.waiting)
        });
        if !waiting {
            return;
        }
        assert!(started.elapsed().as_secs() < 20, "No picture arrived");
        std::thread::sleep(std::time::Duration::from_millis(5));
        receive();
    }
}
