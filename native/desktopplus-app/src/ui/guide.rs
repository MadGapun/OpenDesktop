//! Cards, buttons and texts shared by the introduction and the assistant.
use super::*;

#[derive(Default)]
pub struct Card {
    pub icon: &'static str,
    pub hot: bool,
    pub pressed: bool,
    pub done: bool,
    pub selected: bool,
    /// Background and accent of a color sample.
    pub colors: Option<(u32, u32)>,
}

/// Enter activates the focused control of a page.
pub fn focused_button(page: HWND) -> Option<u16> {
    let focused = unsafe { GetFocus() };
    (unsafe { IsChild(page, focused) } != 0).then(|| unsafe { GetDlgCtrlID(focused) } as u16)
}

pub fn paint_text(hwnd: HWND, dc: HDC, bounds: RECT) {
    let page = unsafe { GetParent(hwnd) };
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
}

/// A title with an explanation beside an icon. Buttons and plain rows share it.
pub fn paint_card(hwnd: HWND, dc: HDC, bounds: RECT, card: &Card) {
    let page = unsafe { GetParent(hwnd) };
    let caption = text(hwnd);
    // A third line only tells screen readers that the card is selected.
    let mut lines = caption.split('\n');
    let title = lines.next().unwrap_or_default();
    let body = lines.next().unwrap_or_default();
    let s = |value| chrome::scale(page, value);
    with_palette(page, |p| {
        chrome::fill(dc, &bounds, p.background);
        let mut area = bounds;
        unsafe {
            InflateRect(&mut area, -1, -1);
        }
        let surface = if card.pressed || card.selected {
            p.selected
        } else if card.hot {
            p.hover
        } else {
            p.surface
        };
        chrome::rounded(
            dc,
            &area,
            s(16),
            surface,
            if card.hot || card.selected || chrome::keyboard_focus(hwnd) {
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
        let check = card.done || card.selected;
        if let Some((background, accent)) = card.colors {
            // A sample of the colors, with a tick on the chosen one.
            chrome::rounded(dc, &badge, s(12), background, p.border);
            let spot = RECT {
                left: badge.left + s(10),
                top: badge.top + s(10),
                right: badge.right - s(10),
                bottom: badge.bottom - s(10),
            };
            chrome::rounded(dc, &spot, s(20), accent, accent);
        } else {
            let fill = if check { p.accent } else { p.selected };
            chrome::rounded(dc, &badge, s(12), fill, fill);
            chrome::label(
                dc,
                if check { "\u{e73e}" } else { card.icon },
                badge,
                chrome::font(page, 3),
                if check { p.background } else { p.accent },
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
        }
        let left = area.left + s(68);
        let right = area.right - s(12);
        // Center the title together with its one or two lines of explanation.
        let wrap = area.bottom - area.top >= s(68) && body.contains(' ');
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
        let height = if body.is_empty() {
            line
        } else {
            line + needed.bottom.max(line)
        };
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
                DT_WORDBREAK | DT_END_ELLIPSIS
            } else {
                DT_SINGLELINE | DT_END_ELLIPSIS
            },
        );
    });
}

pub fn footer_button(draw: &DRAWITEMSTRUCT, primary: bool) {
    let hwnd = unsafe { GetParent(draw.hwndItem) };
    let hot = chrome::is_hot(draw.hwndItem);
    let pressed = draw.itemState & ODS_SELECTED != 0;
    let disabled = draw.itemState & ODS_DISABLED != 0;
    with_palette(hwnd, |p| {
        chrome::fill(draw.hDC, &draw.rcItem, p.background);
        let mut area = draw.rcItem;
        unsafe {
            InflateRect(&mut area, -1, -1);
        }
        let background = match (primary && !disabled, pressed, hot) {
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
            } else if primary && !disabled {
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
            if disabled {
                p.muted
            } else if primary {
                p.background
            } else {
                p.text
            },
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
    });
}
