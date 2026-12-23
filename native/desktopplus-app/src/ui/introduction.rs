//! Leads new users from an empty workspace to their first panel, in three steps.
use super::*;

const SKIP: u16 = 500;
const BACK: u16 = 501;
const NEXT: u16 = 502;
const ANOTHER: u16 = 503;
const FINISH: u16 = 504;
const STARTUP: u16 = 505;
const PLACES: u16 = 510;
const NOTE: i32 = 520;
const FIRST_ROW: i32 = 521;
const SECOND_ROW: i32 = 522;
const STEPS: [&str; 3] = ["Choose a folder", "Try it out", "Done"];

/// Every text of this page, so that a test can find missing translations.
#[cfg(test)]
pub const TEXTS: &[&str] = &[
    STEPS[0],
    STEPS[1],
    STEPS[2],
    CHOOSE_TITLE,
    CHOOSE_HINT,
    CHOOSE_NOTE,
    OTHER,
    OTHER_HINT,
    "Documents",
    "Letters, tables, notes",
    "Saved from the internet",
    "Pictures",
    "Photos and images",
    TRY_TITLE,
    TRY_HINT,
    MOVE,
    MOVE_HINT,
    RESIZE,
    RESIZE_HINT,
    DONE_TITLE,
    DONE_HINT,
    REAL,
    REAL_HINT,
    FIND,
    FIND_HINT,
    STARTUP_LABEL,
    STARTUP_HINT,
    "Skip",
    "Choose another folder",
    "Next",
    "Add another panel",
    "Go to overview",
    "Show introduction",
];
const CHOOSE_TITLE: &str = "Your first panel";
const CHOOSE_HINT: &str = "A panel is a small window on your desktop that shows what is in a folder. Which folder would you like to keep in view?";
const CHOOSE_NOTE: &str = "Your files stay where they are. Nothing is moved.";
const OTHER: &str = "Another folder";
const OTHER_HINT: &str = "Pick one yourself";
const TRY_TITLE: &str = "This is your panel";
const TRY_HINT: &str = "“{name}” is now on your desktop. Give it a try:";
const MOVE: &str = "Move it";
const MOVE_HINT: &str = "Drag the panel by the bar at its top.";
const RESIZE: &str = "Change its size";
const RESIZE_HINT: &str = "Drag the corner at the bottom right.";
const DONE_TITLE: &str = "You are all set!";
const DONE_HINT: &str = "Your panel is ready. Good to know:";
const REAL: &str = "It is the real folder";
const REAL_HINT: &str = "Double-click opens a file. If you delete a file here, it is also gone from the folder and lies in the Recycle Bin.";
const FIND: &str = "Finding everything again";
const FIND_HINT: &str = "Hold {shortcut} to bring your panels in front of other windows. The program itself is next to the clock.";
const STARTUP_LABEL: &str = "Start with Windows";
const STARTUP_HINT: &str = "Your panels are then there right after you switch on.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Choose,
    Try,
    Done,
}
pub enum Action {
    /// A suggested folder with its translated name.
    Folder(PathBuf, String),
    Browse,
    Skip,
    Back,
    Next,
    Another,
    Finish,
    Startup(bool),
}
pub struct Place {
    pub caption: &'static str,
    pub hint: &'static str,
    pub icon: &'static str,
    pub path: PathBuf,
}
/// The panel the user tries out, with the position that was last seen.
struct Trial {
    id: String,
    name: String,
    bounds: RECT,
    moved: bool,
    resized: bool,
}
struct State {
    step: Step,
    places: Vec<Place>,
    trial: Option<Trial>,
    shortcut: String,
}

fn state(hwnd: HWND) -> *mut State {
    if hwnd.is_null() {
        return null_mut();
    }
    unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut State }
}
pub fn page(main: HWND) -> HWND {
    control(main, dashboard::form_id(INTRODUCTION))
}

/// Folders that exist on every usual Windows account.
pub fn places() -> Vec<Place> {
    use windows_sys::Win32::UI::Shell::{
        FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Pictures,
    };
    [
        (
            &FOLDERID_Documents,
            "Documents",
            "Letters, tables, notes",
            "\u{e8a5}",
        ),
        (
            &FOLDERID_Downloads,
            "Downloads",
            "Saved from the internet",
            "\u{e896}",
        ),
        (
            &FOLDERID_Pictures,
            "Pictures",
            "Photos and images",
            "\u{eb9f}",
        ),
    ]
    .into_iter()
    .filter_map(|(id, caption, hint, icon)| {
        let path = shell::known_folder(id).filter(|path| path.is_dir())?;
        Some(Place {
            caption,
            hint,
            icon,
            path,
        })
    })
    .collect()
}

pub fn embed(
    owner: HWND,
    places: Vec<Place>,
    shortcut: &str,
    startup: bool,
) -> Result<HWND, String> {
    unsafe {
        let class = wide("DesktopPlus.Rust.Introduction");
        let instance = GetModuleHandleW(null());
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: class.as_ptr(),
            ..std::mem::zeroed()
        });
        let hwnd = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            class.as_ptr(),
            wide(crate::locale::text(CHOOSE_TITLE)).as_ptr(),
            WS_CHILD | WS_CLIPCHILDREN,
            0,
            0,
            1,
            1,
            owner,
            dashboard::form_id(INTRODUCTION) as usize as _,
            instance,
            null(),
        );
        if hwnd.is_null() {
            return Err(shell::error_text());
        }
        let count = places.len() as u16;
        SetWindowLongPtrW(
            hwnd,
            GWLP_USERDATA,
            Box::into_raw(Box::new(State {
                step: Step::Choose,
                places,
                trial: None,
                shortcut: shortcut.to_owned(),
            })) as isize,
        );
        child(hwnd, "STATIC", "", TITLE, 0);
        for id in [SUBTITLE, FIRST_ROW, SECOND_ROW, NOTE] {
            let text = child(hwnd, "STATIC", "", id, 0);
            SetWindowSubclass(text, Some(text_proc), 14, 0);
        }
        // Creation order is the keyboard order: choices first, then the footer.
        for id in PLACES..=PLACES + count {
            button(hwnd, "", id);
        }
        styled::check(hwnd, STARTUP_LABEL, STARTUP as i32, startup);
        for id in [SKIP, BACK, ANOTHER, NEXT, FINISH] {
            button(hwnd, "", id);
        }
        refresh(hwnd);
        Ok(hwnd)
    }
}

/// Starts the second step with the panel that was just created.
pub fn try_panel(hwnd: HWND, id: String, name: String, bounds: RECT) {
    let pointer = state(hwnd);
    if pointer.is_null() {
        return;
    }
    unsafe {
        (*pointer).trial = Some(Trial {
            id,
            name,
            bounds,
            moved: false,
            resized: false,
        });
    }
    show(hwnd, Step::Try);
}
pub fn show(hwnd: HWND, step: Step) {
    let pointer = state(hwnd);
    if pointer.is_null() {
        return;
    }
    let focused = unsafe { IsChild(hwnd, GetFocus()) } != 0;
    unsafe {
        (*pointer).step = step;
        if step == Step::Choose {
            (*pointer).trial = None;
        }
    }
    refresh(hwnd);
    if focused {
        // The control that was used is hidden now and must not keep the focus.
        focus(hwnd);
    }
}
pub fn focus(hwnd: HWND) {
    let pointer = state(hwnd);
    if !pointer.is_null() {
        let id = match unsafe { (*pointer).step } {
            Step::Choose => PLACES,
            Step::Try => NEXT,
            Step::Done => FINISH,
        };
        unsafe {
            SetFocus(control(hwnd, id as i32));
        }
    }
}
pub fn trial_panel(hwnd: HWND) -> Option<String> {
    let pointer = state(hwnd);
    if pointer.is_null() {
        return None;
    }
    unsafe { &(*pointer).trial }
        .as_ref()
        .map(|trial| trial.id.clone())
}
/// Ticks off what the user has tried. A resize from the left or top also
/// changes the position, so it does not count as a move.
pub fn observe(hwnd: HWND, id: &str, bounds: RECT) {
    let pointer = state(hwnd);
    if pointer.is_null() {
        return;
    }
    let Some(trial) = unsafe { &mut (*pointer).trial }
        .as_mut()
        .filter(|trial| trial.id == id)
    else {
        return;
    };
    let old = std::mem::replace(&mut trial.bounds, bounds);
    let size = |r: RECT| (r.right - r.left, r.bottom - r.top);
    if size(old) != size(bounds) {
        trial.resized = true;
    } else if (old.left, old.top) != (bounds.left, bounds.top) {
        trial.moved = true;
    }
    refresh(hwnd);
}
#[cfg(test)]
pub fn ticks(hwnd: HWND) -> (bool, bool) {
    unsafe { &(*state(hwnd)).trial }
        .as_ref()
        .map_or((false, false), |trial| (trial.moved, trial.resized))
}
pub fn set_startup(hwnd: HWND, enabled: bool) {
    if !state(hwnd).is_null() {
        unsafe {
            SendMessageW(
                control(hwnd, STARTUP as i32),
                BM_SETCHECK,
                usize::from(enabled),
                0,
            );
        }
    }
}
pub fn restyle(hwnd: HWND) {
    if !state(hwnd).is_null() {
        chrome::restyle(hwnd);
        layout(hwnd);
    }
}

/// Applies the current step and language to all controls.
pub fn refresh(hwnd: HWND) {
    let pointer = state(hwnd);
    if pointer.is_null() {
        return;
    }
    let tr = crate::locale::text;
    let pair = |title: &str, body: String| format!("{}\n{}", tr(title), body);
    // Setting a text can send messages to this window, so collect them first.
    let (step, texts) = {
        let state = unsafe { &*pointer };
        let name = state.trial.as_ref().map_or("", |trial| trial.name.as_str());
        let mut texts: Vec<(i32, String)> = vec![
            (SKIP as i32, tr("Skip")),
            (BACK as i32, tr("Choose another folder")),
            (NEXT as i32, tr("Next")),
            (ANOTHER as i32, tr("Add another panel")),
            (FINISH as i32, tr("Go to overview")),
            (STARTUP as i32, tr(STARTUP_LABEL)),
        ];
        for (index, place) in state.places.iter().enumerate() {
            texts.push((
                PLACES as i32 + index as i32,
                pair(place.caption, tr(place.hint)),
            ));
        }
        texts.push((
            PLACES as i32 + state.places.len() as i32,
            pair(OTHER, tr(OTHER_HINT)),
        ));
        texts.extend(match state.step {
            Step::Choose => vec![
                (TITLE, tr(CHOOSE_TITLE)),
                (SUBTITLE, tr(CHOOSE_HINT)),
                (NOTE, tr(CHOOSE_NOTE)),
            ],
            Step::Try => vec![
                (TITLE, tr(TRY_TITLE)),
                (SUBTITLE, tr(TRY_HINT).replace("{name}", name)),
                (FIRST_ROW, pair(MOVE, tr(MOVE_HINT))),
                (SECOND_ROW, pair(RESIZE, tr(RESIZE_HINT))),
            ],
            Step::Done => vec![
                (TITLE, tr(DONE_TITLE)),
                (SUBTITLE, tr(DONE_HINT)),
                (FIRST_ROW, pair(REAL, tr(REAL_HINT))),
                (
                    SECOND_ROW,
                    pair(
                        FIND,
                        tr(FIND_HINT)
                            .replace("{shortcut}", &state.shortcut.replace("Ctrl", &tr("Ctrl"))),
                    ),
                ),
                (NOTE, tr(STARTUP_HINT)),
            ],
        });
        (state.step, texts)
    };
    for (id, value) in texts {
        set_text(control(hwnd, id), &value);
    }
    for (id, visible) in [
        (FIRST_ROW, step != Step::Choose),
        (SECOND_ROW, step != Step::Choose),
        (NOTE, step != Step::Try),
        (STARTUP as i32, step == Step::Done),
        (SKIP as i32, step == Step::Choose),
        (BACK as i32, step == Step::Try),
        (NEXT as i32, step == Step::Try),
        (ANOTHER as i32, step == Step::Done),
        (FINISH as i32, step == Step::Done),
    ] {
        show_control(hwnd, id, visible);
    }
    let places = unsafe { &(*pointer).places }.len() as i32;
    for index in 0..=places {
        show_control(hwnd, PLACES as i32 + index, step == Step::Choose);
    }
    layout(hwnd);
    unsafe {
        RedrawWindow(hwnd, null(), null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN);
    }
}

fn layout(hwnd: HWND) {
    let pointer = state(hwnd);
    if pointer.is_null() {
        return;
    }
    let step = unsafe { (*pointer).step };
    let count = unsafe { &(*pointer).places }.len() as i32 + 1;
    let mut rect = RECT::default();
    unsafe {
        GetClientRect(hwnd, &mut rect);
    }
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96) as i32;
    let (width, height) = (rect.right * 96 / dpi, rect.bottom * 96 / dpi);
    let body = (width - 48).max(1);
    // The smallest window leaves about 440 units for this page.
    let compact = height < 520;
    let title = if compact { 40 } else { 58 };
    move_control(hwnd, TITLE, 24, title, body, 42);
    move_control(hwnd, SUBTITLE, 25, title + 44, body - 1, 44);
    let content = title + if compact { 92 } else { 104 };
    let gap = if compact { 8 } else { 14 };
    let mut bottom = content;
    if step == Step::Choose {
        let card = if compact { 68 } else { 84 };
        let cell = (body - gap) / 2;
        for index in 0..count {
            move_control(
                hwnd,
                PLACES as i32 + index,
                24 + (index % 2) * (cell + gap),
                content + (index / 2) * (card + gap),
                cell,
                card,
            );
        }
        bottom += (count + 1) / 2 * (card + gap);
    } else {
        for id in [FIRST_ROW, SECOND_ROW] {
            move_control(hwnd, id, 24, bottom, body, 80);
            bottom += 80 + gap;
        }
    }
    if step == Step::Done {
        move_control(hwnd, STARTUP as i32, 24, bottom, body, 40);
        bottom += 46;
    }
    move_control(hwnd, NOTE, 25, bottom, body - 1, 24);
    let footer = height - 52;
    for id in [SKIP, BACK, ANOTHER] {
        move_control(hwnd, id as i32, 24, footer, 230, 38);
    }
    for id in [NEXT, FINISH] {
        move_control(hwnd, id as i32, width - 204, footer, 180, 38);
    }
    unsafe {
        InvalidateRect(hwnd, null(), 0);
    }
}

fn paint_steps(hwnd: HWND, dc: HDC, bounds: RECT) {
    let current = unsafe { (*state(hwnd)).step } as i32;
    let s = |value| chrome::scale(hwnd, value);
    with_palette(hwnd, |p| {
        chrome::fill(dc, &bounds, p.background);
        let gap = s(10);
        let width = (bounds.right - s(48) - 2 * gap) / 3;
        for (index, caption) in STEPS.iter().enumerate() {
            let index = index as i32;
            let left = s(24) + index * (width + gap);
            let bar = RECT {
                left,
                top: s(4),
                right: left + width,
                bottom: s(8),
            };
            let color = if index <= current { p.accent } else { p.border };
            chrome::rounded(dc, &bar, s(4), color, color);
            chrome::label(
                dc,
                &format!("{}. {}", index + 1, crate::locale::text(caption)),
                RECT {
                    top: s(12),
                    bottom: s(36),
                    ..bar
                },
                chrome::font(hwnd, usize::from(index == current)),
                if index == current { p.accent } else { p.muted },
                DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    });
}

/// A title with an explanation beside an icon. Buttons and plain rows share it.
fn paint_card(hwnd: HWND, dc: HDC, bounds: RECT, icon: &str, state: (bool, bool, bool)) {
    let (hot, pressed, filled) = state;
    let page = unsafe { GetParent(hwnd) };
    let caption = text(hwnd);
    let (title, body) = caption.split_once('\n').unwrap_or((&caption, ""));
    let s = |value| chrome::scale(page, value);
    with_palette(page, |p| {
        chrome::fill(dc, &bounds, p.background);
        let mut area = bounds;
        unsafe {
            InflateRect(&mut area, -1, -1);
        }
        let surface = if pressed {
            p.selected
        } else if hot {
            p.hover
        } else {
            p.surface
        };
        chrome::rounded(
            dc,
            &area,
            s(16),
            surface,
            if hot || chrome::keyboard_focus(hwnd) {
                p.accent
            } else {
                p.border
            },
        );
        let middle = (area.top + area.bottom) / 2;
        let badge = RECT {
            left: area.left + s(14),
            top: middle - s(20),
            right: area.left + s(54),
            bottom: middle + s(20),
        };
        let fill = if filled { p.accent } else { p.selected };
        chrome::rounded(dc, &badge, s(12), fill, fill);
        chrome::label(
            dc,
            icon,
            badge,
            chrome::font(page, 3),
            if filled { p.background } else { p.accent },
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        let left = area.left + s(68);
        let right = area.right - s(12);
        // Center the title together with its one or two lines of explanation.
        let wrap = area.bottom - area.top > s(76) && right - left > s(400);
        let line = s(24);
        let mut needed = RECT {
            right: right - left,
            ..RECT::default()
        };
        if wrap {
            unsafe {
                let old = SelectObject(dc, chrome::font(page, 0));
                DrawTextW(
                    dc,
                    wide(body).as_ptr(),
                    -1,
                    &mut needed,
                    DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX,
                );
                SelectObject(dc, old);
            }
        }
        let height = line + needed.bottom.max(line);
        let top = (middle - height / 2).max(area.top + s(4));
        chrome::label(
            dc,
            title,
            RECT {
                left,
                top,
                right,
                bottom: top + line,
            },
            chrome::font(page, 1),
            p.text,
            DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        chrome::label(
            dc,
            body,
            RECT {
                left,
                top: top + line + s(1),
                right,
                bottom: area.bottom - s(2),
            },
            chrome::font(page, 0),
            p.muted,
            if wrap {
                DT_WORDBREAK
            } else {
                DT_SINGLELINE | DT_END_ELLIPSIS
            },
        );
    });
}

unsafe extern "system" fn text_proc(
    hwnd: HWND,
    message: u32,
    w: WPARAM,
    l: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    if !matches!(message, WM_PAINT | WM_PRINTCLIENT) {
        return unsafe { DefSubclassProc(hwnd, message, w, l) };
    }
    let page = unsafe { GetParent(hwnd) };
    let pointer = state(page);
    let id = unsafe { GetDlgCtrlID(hwnd) };
    chrome::paint(
        hwnd,
        (message == WM_PRINTCLIENT).then_some(w as HDC),
        |dc, bounds| {
            if matches!(id, SUBTITLE | NOTE) || pointer.is_null() {
                with_palette(page, |p| {
                    chrome::fill(dc, &bounds, p.background);
                    chrome::label(
                        dc,
                        &text(hwnd),
                        bounds,
                        chrome::font(page, 0),
                        p.muted,
                        DT_WORDBREAK,
                    );
                });
                return;
            }
            let state = unsafe { &*pointer };
            let first = id == FIRST_ROW;
            let done = state.step == Step::Try
                && state
                    .trial
                    .as_ref()
                    .is_some_and(|trial| if first { trial.moved } else { trial.resized });
            let icon = match (state.step, first) {
                (Step::Try, _) if done => "\u{e73e}",
                (Step::Try, true) => "\u{e7c2}",
                (Step::Try, false) => "\u{e740}",
                (_, true) => "\u{e8b7}",
                (_, false) => "\u{e721}",
            };
            paint_card(hwnd, dc, bounds, icon, (false, false, done));
        },
    );
    0
}

fn draw_button(draw: &DRAWITEMSTRUCT) {
    let hwnd = unsafe { GetParent(draw.hwndItem) };
    let id = draw.CtlID as u16;
    let hot = chrome::is_hot(draw.hwndItem);
    let pressed = draw.itemState & ODS_SELECTED != 0;
    if id >= PLACES {
        let icon = unsafe { &(*state(hwnd)).places }
            .get((id - PLACES) as usize)
            .map_or("\u{e838}", |place| place.icon);
        paint_card(
            draw.hwndItem,
            draw.hDC,
            draw.rcItem,
            icon,
            (hot, pressed, false),
        );
        return;
    }
    let primary = matches!(id, NEXT | FINISH);
    with_palette(hwnd, |p| {
        chrome::fill(draw.hDC, &draw.rcItem, p.background);
        let mut area = draw.rcItem;
        unsafe {
            InflateRect(&mut area, -1, -1);
        }
        let background = match (primary, pressed, hot) {
            (true, true, _) => blend(p.accent, p.background, 30),
            (true, _, true) => blend(p.accent, p.text, 15),
            (true, ..) => p.accent,
            (_, true, _) => p.selected,
            (_, _, true) => p.hover,
            _ => p.surface,
        };
        chrome::rounded(
            draw.hDC,
            &area,
            chrome::scale(hwnd, 12),
            background,
            if chrome::keyboard_focus(draw.hwndItem) {
                p.text
            } else if primary {
                background
            } else {
                p.border
            },
        );
        chrome::label(
            draw.hDC,
            &text(draw.hwndItem),
            area,
            chrome::font(hwnd, usize::from(primary)),
            if primary { p.background } else { p.text },
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
    });
}

fn action(hwnd: HWND, id: u16) -> Option<Action> {
    Some(match id {
        SKIP => Action::Skip,
        BACK => Action::Back,
        NEXT => Action::Next,
        ANOTHER => Action::Another,
        FINISH => Action::Finish,
        STARTUP => Action::Startup(unsafe {
            SendMessageW(control(hwnd, STARTUP as i32), BM_GETCHECK, 0, 0) != 0
        }),
        _ => {
            let places = unsafe { &(*state(hwnd)).places };
            let index = id.checked_sub(PLACES)? as usize;
            match places.get(index) {
                Some(place) => {
                    Action::Folder(place.path.clone(), crate::locale::text(place.caption))
                }
                None if index == places.len() => Action::Browse,
                None => return None,
            }
        }
    })
}

unsafe extern "system" fn proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let pointer = state(hwnd);
    if pointer.is_null() {
        return unsafe { DefWindowProcW(hwnd, message, w, l) };
    }
    match message {
        WM_NCDESTROY => unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(pointer));
            chrome::release(hwnd);
        },
        WM_SIZE => {
            layout(hwnd);
            return 0;
        }
        WM_DPICHANGED_AFTERPARENT => {
            restyle(hwnd);
            return 0;
        }
        WM_ERASEBKGND => return 1,
        WM_PAINT | WM_PRINTCLIENT => {
            chrome::paint(
                hwnd,
                (message == WM_PRINTCLIENT).then_some(w as HDC),
                |dc, bounds| paint_steps(hwnd, dc, bounds),
            );
            return 0;
        }
        WM_COMMAND if (w >> 16) as u32 == BN_CLICKED => {
            let mut id = w as u16;
            if id == IDOK as u16 {
                // Enter activates the focused control.
                let focused = unsafe { GetFocus() };
                if unsafe { IsChild(hwnd, focused) } == 0 {
                    return 0;
                }
                id = unsafe { GetDlgCtrlID(focused) } as u16;
                if id == STARTUP {
                    return 0;
                }
            }
            if let Some(action) = action(hwnd, id) {
                emit(Event::Introduction(action));
            }
            return 0;
        }
        WM_DRAWITEM if l != 0 => {
            chrome::draw_item(unsafe { &*(l as *const DRAWITEMSTRUCT) }, draw_button);
            return 1;
        }
        WM_CTLCOLORSTATIC => return unsafe { window_proc(hwnd, message, w, l) },
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, message, w, l) }
}
