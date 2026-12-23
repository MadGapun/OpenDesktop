//! The page of the assistant. It shows one question at a time, then a summary.
//! What the questions are and what the answers change is decided in `app/assistant_flows.rs`.
use super::*;

const CHOICES: u16 = 600;
const MAXIMUM: usize = 12;
const MORE: u16 = 612;
const ROWS: u16 = 620;
const ROW_COUNT: usize = 10;
const BACK: u16 = 640;
const NEXT: u16 = 641;
const WHY: i32 = 650;

pub enum Action {
    Pick(String),
    Browse,
    Back,
    Next,
    /// Answer one question of the summary again.
    Change(usize),
}
#[derive(Clone, Default)]
pub struct Choice {
    pub value: String,
    pub title: String,
    pub hint: String,
    pub icon: &'static str,
    pub colors: Option<[u32; 5]>,
}
#[derive(Clone, Default)]
pub struct Page {
    /// Number of this question and of all questions, if it is one.
    pub progress: Option<(usize, usize)>,
    pub title: String,
    pub hint: String,
    pub why: String,
    pub choices: Vec<Choice>,
    pub selected: Vec<String>,
    /// The choices only explain something.
    pub plain: bool,
    /// Adds a card for picking any folder.
    pub browse: bool,
    /// Questions with their answers, for the summary.
    pub rows: Vec<(String, String)>,
    pub back: String,
    pub next: String,
    pub ready: bool,
}
struct State {
    page: Page,
    first: usize,
}

fn state(hwnd: HWND) -> *mut State {
    if hwnd.is_null() {
        return null_mut();
    }
    unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut State }
}
pub fn page(main: HWND) -> HWND {
    control(main, dashboard::form_id(ASSISTANT))
}

pub fn embed(owner: HWND) -> Result<HWND, String> {
    unsafe {
        let class = wide("DesktopPlus.Rust.Assistant");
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
            wide(crate::locale::text("Assistant")).as_ptr(),
            WS_CHILD | WS_CLIPCHILDREN,
            0,
            0,
            1,
            1,
            owner,
            dashboard::form_id(ASSISTANT) as usize as _,
            instance,
            null(),
        );
        if hwnd.is_null() {
            return Err(shell::error_text());
        }
        SetWindowLongPtrW(
            hwnd,
            GWLP_USERDATA,
            Box::into_raw(Box::new(State {
                page: Page::default(),
                first: 0,
            })) as isize,
        );
        child(hwnd, "STATIC", "", TITLE, 0);
        for id in [SUBTITLE, WHY] {
            let text = child(hwnd, "STATIC", "", id, 0);
            SetWindowSubclass(text, Some(text_proc), 14, 0);
        }
        for id in (CHOICES..CHOICES + MAXIMUM as u16)
            .chain([MORE])
            .chain(ROWS..ROWS + ROW_COUNT as u16)
            .chain([BACK, NEXT])
        {
            button(hwnd, "", id);
        }
        Ok(hwnd)
    }
}

pub fn show(hwnd: HWND, page: Page) {
    let pointer = state(hwnd);
    if pointer.is_null() {
        return;
    }
    let same = unsafe { &(*pointer).page }.title == page.title;
    let focused = guide::focused_button(hwnd);
    unsafe {
        if !same {
            (*pointer).first = 0;
        }
        (*pointer).page = page;
    }
    arrange(hwnd);
    // A new question starts at its first card. A click keeps its place.
    if let Some(id) = focused {
        let handle = control(hwnd, id as i32);
        let usable = unsafe { IsWindowVisible(handle) != 0 && IsWindowEnabled(handle) != 0 };
        if !same || !usable {
            focus(hwnd);
        }
    }
}
pub fn focus(hwnd: HWND) {
    let pointer = state(hwnd);
    if pointer.is_null() {
        return;
    }
    let page = unsafe { &(*pointer).page };
    let id = if page.choices.is_empty() || page.plain {
        NEXT
    } else {
        // The preselected answer.
        let visible = page.choices.iter().skip(unsafe { (*pointer).first });
        CHOICES
            + visible
                .take(MAXIMUM)
                .position(|choice| page.selected.contains(&choice.value))
                .filter(|index| unsafe {
                    IsWindowVisible(control(hwnd, i32::from(CHOICES) + *index as i32)) != 0
                })
                .unwrap_or(0) as u16
    };
    unsafe {
        SetFocus(control(hwnd, id as i32));
    }
}
pub fn restyle(hwnd: HWND) {
    if !state(hwnd).is_null() {
        chrome::restyle(hwnd);
        arrange(hwnd);
    }
}

struct Places {
    /// Number of choices on this screen and whether a card for more is needed.
    shown: usize,
    more: bool,
    columns: i32,
    card: i32,
    gap: i32,
    content: i32,
    why: i32,
    width: i32,
    height: i32,
}
/// How many cards fit decides how many are shown, so nothing is ever cut off.
fn places(hwnd: HWND, page: &Page, first: usize) -> Places {
    let mut rect = RECT::default();
    unsafe {
        GetClientRect(hwnd, &mut rect);
    }
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96) as i32;
    let (width, height) = (rect.right * 96 / dpi, rect.bottom * 96 / dpi);
    let compact = height < 520;
    let columns = if page.plain {
        1
    } else if page.choices.first().is_some_and(|c| c.colors.is_some()) && width >= 700 {
        3
    } else {
        2
    };
    let card = if page.plain {
        // Explanations need two lines, results only a title.
        if page.choices.iter().all(|choice| choice.hint.is_empty()) {
            48
        } else {
            80
        }
    } else if compact {
        58
    } else {
        // Two lines of explanation, also with a larger font.
        76
    };
    let gap = if compact { 7 } else { 12 };
    let content = if compact { 104 } else { 142 };
    // Without an explanation the cards may use its room.
    let why = height
        - match page.why.is_empty() {
            true => 64,
            _ => 124,
        };
    let total = page.choices.len() + usize::from(page.browse);
    let capacity = |card: i32| {
        let rows = ((why - content + gap) / (card + gap)).max(1);
        ((rows * columns) as usize).min(MAXIMUM)
    };
    // A few cards may be higher, so that every explanation has two lines.
    let explained = page.choices.iter().any(|choice| !choice.hint.is_empty());
    let card = if !page.plain && explained && total <= capacity(82) {
        82
    } else {
        card
    };
    let capacity = capacity(card);
    let more = total > capacity;
    let shown = if more { capacity - 1 } else { capacity }.min(total - first.min(total));
    Places {
        shown,
        more,
        columns,
        card,
        gap,
        content,
        why,
        width,
        height,
    }
}

fn arrange(hwnd: HWND) {
    let pointer = state(hwnd);
    if pointer.is_null() {
        return;
    }
    // Setting texts sends messages to this window, so work with a copy.
    let page = unsafe { &(*pointer).page }.clone();
    let mut first = unsafe { (*pointer).first };
    let mut place = places(hwnd, &page, first);
    if !place.more && first > 0 {
        first = 0;
        unsafe {
            (*pointer).first = 0;
        }
        place = places(hwnd, &page, first);
    }
    let tr = crate::locale::text;
    let compact = place.height < 520;
    let body = (place.width - 48).max(1);
    let title = if compact { 20 } else { 52 };
    move_control(hwnd, TITLE, 24, title, body, 40);
    move_control(
        hwnd,
        SUBTITLE,
        25,
        title + 40,
        body - 1,
        if compact { 42 } else { 50 },
    );
    move_control(hwnd, WHY, 42, place.why + 8, body - 30, 62);
    set_text(control(hwnd, TITLE), &page.title);
    set_text(control(hwnd, SUBTITLE), &page.hint);
    set_text(control(hwnd, WHY), &page.why);
    show_control(hwnd, WHY, !page.why.is_empty());
    let cell = (body - (place.columns - 1) * place.gap) / place.columns;
    let position = |id: u16, index: i32| {
        move_control(
            hwnd,
            id as i32,
            24 + index % place.columns * (cell + place.gap),
            place.content + index / place.columns * (place.card + place.gap),
            cell,
            place.card,
        );
    };
    for index in 0..MAXIMUM {
        let id = CHOICES + index as u16;
        let visible = page.rows.is_empty() && index < place.shown;
        if visible {
            let mut caption = match page.choices.get(first + index) {
                Some(choice) => format!("{}\n{}", choice.title, choice.hint),
                None => format!("{}\n{}", tr("Another folder"), tr("Pick one yourself")),
            };
            if page
                .choices
                .get(first + index)
                .is_some_and(|choice| page.selected.contains(&choice.value))
            {
                caption = format!("{caption}\n{}", tr("Selected"));
            }
            set_text(control(hwnd, id as i32), &caption);
            position(id, index as i32);
            unsafe {
                EnableWindow(control(hwnd, id as i32), i32::from(!page.plain));
            }
        }
        show_control(hwnd, id as i32, visible);
    }
    let more = page.rows.is_empty() && place.more;
    if more {
        set_text(
            control(hwnd, MORE as i32),
            &format!("{}\n{}", tr("Show more"), tr("There are more choices")),
        );
        position(MORE, place.shown as i32);
    }
    show_control(hwnd, MORE as i32, more);
    // Many answers go side by side where the window is too low for them.
    let room = place.why - place.content;
    let count = page.rows.len().max(1) as i32;
    let sides = if count > 5 && count * 34 > room { 2 } else { 1 };
    let row = (room / ((count + sides - 1) / sides) - 4).clamp(30, 46);
    let row_width = (body - (sides - 1) * place.gap) / sides;
    for index in 0..ROW_COUNT {
        let id = (ROWS + index as u16) as i32;
        if let Some((label, value)) = page.rows.get(index) {
            set_text(control(hwnd, id), &format!("{label}\n{value}"));
            move_control(
                hwnd,
                id,
                24 + index as i32 % sides * (row_width + place.gap),
                place.content + index as i32 / sides * (row + 4),
                row_width,
                row,
            );
        }
        show_control(hwnd, id, index < page.rows.len());
    }
    let footer = place.height - 52;
    set_text(control(hwnd, BACK as i32), &page.back);
    set_text(control(hwnd, NEXT as i32), &page.next);
    show_control(hwnd, BACK as i32, !page.back.is_empty());
    move_control(hwnd, BACK as i32, 24, footer, 200, 38);
    move_control(hwnd, NEXT as i32, place.width - 224, footer, 200, 38);
    unsafe {
        EnableWindow(control(hwnd, NEXT as i32), i32::from(page.ready));
        RedrawWindow(hwnd, null(), null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN);
    }
}

fn paint(hwnd: HWND, dc: HDC, bounds: RECT) {
    let state = unsafe { &*state(hwnd) };
    let page = &state.page;
    let place = places(hwnd, page, state.first);
    let s = |value| chrome::scale(hwnd, value);
    let area = |x: i32, y: i32, w: i32, h: i32| RECT {
        left: s(x),
        top: s(y),
        right: s(x + w),
        bottom: s(y + h),
    };
    let body = place.width - 48;
    with_palette(hwnd, |p| {
        chrome::fill(dc, &bounds, p.background);
        if let Some((number, total)) = page.progress {
            chrome::rounded(dc, &area(24, 4, body, 4), s(4), p.border, p.border);
            chrome::rounded(
                dc,
                &area(24, 4, body * number as i32 / total.max(1) as i32, 4),
                s(4),
                p.accent,
                p.accent,
            );
            if place.height >= 520 {
                chrome::label(
                    dc,
                    &crate::locale::text(if page.plain {
                        "Part {number} of {total}"
                    } else {
                        "Question {number} of {total}"
                    })
                    .replace("{number}", &number.to_string())
                    .replace("{total}", &total.to_string()),
                    area(24, 14, body, 24),
                    chrome::font(hwnd, 0),
                    p.muted,
                    DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
            }
        }
        if !page.why.is_empty() {
            chrome::fill(dc, &area(24, place.why + 4, 3, 48), p.accent);
        }
        // A small panel in the chosen colors, if there is room for it.
        let colors = page
            .choices
            .iter()
            .find(|choice| page.selected.contains(&choice.value))
            .and_then(|choice| choice.colors);
        let cards = (place.shown + usize::from(place.more)) as i32;
        let rows = (cards + place.columns - 1) / place.columns;
        let top = place.content + rows * (place.card + place.gap);
        let height = (place.why - top - 8).min(150);
        if let Some([background, header, text, muted, accent]) = colors.filter(|_| height >= 66) {
            let width = body.min(360);
            chrome::rounded(
                dc,
                &area(24, top, width, height),
                s(14),
                background,
                p.border,
            );
            chrome::fill(dc, &area(26, top + 6, width - 4, 28), header);
            chrome::fill(dc, &area(26, top + 34, width - 4, 2), accent);
            let line = |value: &str, y: i32, color| {
                chrome::label(
                    dc,
                    &crate::locale::text(value),
                    area(38, y, width - 28, 24),
                    chrome::font(hwnd, 0),
                    color,
                    DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
            };
            line("Documents", top + 8, text);
            line("Letters, tables, notes", top + 39, muted);
        }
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
    chrome::paint(
        hwnd,
        (message == WM_PRINTCLIENT).then_some(w as HDC),
        |dc, bounds| guide::paint_text(hwnd, dc, bounds),
    );
    0
}

fn draw_button(draw: &DRAWITEMSTRUCT) {
    let hwnd = unsafe { GetParent(draw.hwndItem) };
    let id = draw.CtlID as u16;
    let hot = chrome::is_hot(draw.hwndItem);
    let pressed = draw.itemState & ODS_SELECTED != 0;
    if matches!(id, BACK | NEXT) {
        guide::footer_button(draw, id == NEXT);
        return;
    }
    if id >= ROWS {
        draw_row(draw, hwnd, hot || pressed);
        return;
    }
    let state = unsafe { &*state(hwnd) };
    let choice = (id < MORE)
        .then(|| {
            state
                .page
                .choices
                .get(state.first + (id - CHOICES) as usize)
        })
        .flatten();
    guide::paint_card(
        draw.hwndItem,
        draw.hDC,
        draw.rcItem,
        &guide::Card {
            icon: match choice {
                Some(choice) => choice.icon,
                None if id == MORE => "\u{e712}",
                None => "\u{e838}",
            },
            hot,
            pressed,
            selected: !state.page.plain
                && choice.is_some_and(|choice| state.page.selected.contains(&choice.value)),
            colors: choice
                .and_then(|choice| choice.colors)
                .map(|colors| (colors[0], colors[4])),
            ..guide::Card::default()
        },
    );
}
fn draw_row(draw: &DRAWITEMSTRUCT, hwnd: HWND, hot: bool) {
    let caption = text(draw.hwndItem);
    let (label, value) = caption.split_once('\n').unwrap_or((&caption, ""));
    let s = |value| chrome::scale(hwnd, value);
    with_palette(hwnd, |p| {
        chrome::fill(draw.hDC, &draw.rcItem, p.background);
        let mut area = draw.rcItem;
        unsafe {
            InflateRect(&mut area, -1, -1);
        }
        chrome::rounded(
            draw.hDC,
            &area,
            s(12),
            if hot { p.hover } else { p.surface },
            if hot || chrome::keyboard_focus(draw.hwndItem) {
                p.accent
            } else {
                p.border
            },
        );
        let change = crate::locale::text("Change");
        let width = area.right - area.left;
        let split = area.left + width * 36 / 100;
        // A narrow row is for its answer. It can still be clicked.
        let narrow = width < s(400);
        let end = area.right - s(if narrow { 6 } else { 100 });
        let flags = DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS;
        for (value, left, right, font, color, flags) in [
            (label, area.left + s(14), split - s(8), 0, p.muted, flags),
            (value, split, end - s(8), 1, p.text, flags),
            (
                if narrow { "" } else { &change },
                end,
                area.right - s(14),
                0,
                p.accent,
                flags | DT_RIGHT,
            ),
        ] {
            chrome::label(
                draw.hDC,
                value,
                RECT {
                    left,
                    right,
                    ..area
                },
                chrome::font(hwnd, font),
                color,
                flags,
            );
        }
    });
}

/// Windows reports a quick second click on the same spot as a double click.
/// "Next" stays at its place, so going on quickly must not lose every second
/// click. Answers are not taken back by it, and a summary is never confirmed.
pub(super) fn counts_as_click(hwnd: HWND, id: u16, code: u32) -> bool {
    code == BN_CLICKED
        || code == BN_DOUBLECLICKED
            && (matches!(id, BACK | MORE)
                || id == NEXT && unsafe { &*state(hwnd) }.page.rows.is_empty())
}
fn action(hwnd: HWND, id: u16) -> Option<Action> {
    let state = unsafe { &*state(hwnd) };
    match id {
        BACK => Some(Action::Back),
        NEXT => Some(Action::Next),
        id if (CHOICES..MORE).contains(&id) && !state.page.plain => {
            let index = state.first + (id - CHOICES) as usize;
            match state.page.choices.get(index) {
                Some(choice) => Some(Action::Pick(choice.value.clone())),
                None if state.page.browse && index == state.page.choices.len() => {
                    Some(Action::Browse)
                }
                None => None,
            }
        }
        id if (ROWS..ROWS + state.page.rows.len() as u16).contains(&id) => {
            Some(Action::Change((id - ROWS) as usize))
        }
        _ => None,
    }
}
fn next_choices(hwnd: HWND) {
    let pointer = state(hwnd);
    let state = unsafe { &mut *pointer };
    let shown = places(hwnd, &state.page, state.first).shown;
    state.first += shown.max(1);
    if state.first >= state.page.choices.len() + usize::from(state.page.browse) {
        state.first = 0;
    }
    arrange(hwnd);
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
            arrange(hwnd);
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
                |dc, bounds| paint(hwnd, dc, bounds),
            );
            return 0;
        }
        WM_COMMAND if counts_as_click(hwnd, w as u16, (w >> 16) as u32) => {
            let mut id = w as u16;
            if id == IDOK as u16 {
                match guide::focused_button(hwnd) {
                    Some(focused) => id = focused,
                    None => return 0,
                }
            }
            if id == MORE {
                next_choices(hwnd);
            } else if let Some(action) = action(hwnd, id) {
                emit(Event::Assistant(action));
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
