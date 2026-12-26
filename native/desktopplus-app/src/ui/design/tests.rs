use super::*;

struct Studio(HWND);
impl Studio {
    fn new() -> Self {
        let mut settings = Settings::default();
        settings
            .windows
            .push(crate::model::Panel::folder(&std::env::temp_dir()));
        settings
            .presets
            .push(serde_json::json!({ "Name": "Forest", "Settings": {} }));
        Self(create(null_mut(), &settings, None, false).unwrap())
    }
    fn field(&self, key: &str) -> HWND {
        let data = unsafe { &*state(self.0) };
        let i = (0..data.draft.values.len())
            .find(|i| data.draft.editor.key(*i) == key)
            .unwrap();
        control(control(self.0, BODY), 1000 + i as i32)
    }
    /// Handles the messages that wait for the studio.
    fn settle(&self) {
        unsafe {
            let mut message = MSG::default();
            while PeekMessageW(&mut message, self.0, 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&message);
            }
        }
    }
}
impl Drop for Studio {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}

#[test]
fn native_fields_preview_save_and_inheritance_use_the_same_values() {
    let studio = Studio::new();
    set_text(studio.field("background"), "#123456");
    set_text(studio.field("opacity"), "45");
    update_preview(studio.0);
    assert_eq!(
        with_palette(control(studio.0, PREVIEW), |p| p.background),
        color("#123456", 0)
    );
    assert_ne!(
        unsafe {
            &(*state(studio.0))
                .draft
                .settings
                .appearance
                .background_color
        },
        "#123456"
    );
    unsafe {
        SendMessageW(control(studio.0, SCOPE), CB_SETCURSEL, 1, 0);
        command(studio.0, SCOPE as usize | ((CBN_SELCHANGE as usize) << 16));
    }
    studio.settle();
    assert_eq!(text(studio.field("background")), "");
    assert_eq!(
        with_palette(control(studio.0, PREVIEW), |p| p.background),
        color("#123456", 0)
    );
    set_text(studio.field("accent"), "#EFABCD");
    let size_id = unsafe { GetDlgCtrlID(studio.field("item_size")) };
    unsafe {
        let slider = control(control(studio.0, BODY), size_id + 3000);
        SendMessageW(slider, TBM_SETPOS, 1, 37);
        SendMessageW(
            control(studio.0, BODY),
            WM_HSCROLL,
            TB_THUMBTRACK as usize,
            slider as isize,
        );
    }
    assert_eq!(text(studio.field("item_size")), "18.5");
    update_preview(studio.0);
    assert_eq!(with_palette(control(studio.0, PREVIEW), |p| p.size), 18.5);
    let result = saved(studio.0).unwrap();
    let theme = result.panel_theme(&result.windows[0]);
    assert_eq!(theme.background_color, "#123456");
    assert_eq!(theme.accent_color, "#EFABCD");
    assert_eq!(theme.glass_opacity, 45);
    assert_eq!(theme.item_font_size, 18.5);
    assert!(
        result.windows[0]
            .appearance_overrides
            .background_color
            .is_none()
    );
    unsafe {
        SendMessageW(control(studio.0, PREVIEW_MODE), CB_SETCURSEL, 3, 0);
        command(
            studio.0,
            PREVIEW_MODE as usize | ((CBN_SELCHANGE as usize) << 16),
        );
        assert_eq!(
            SendMessageW(control(control(studio.0, PREVIEW), LIST), LVM_GETVIEW, 0, 0),
            LV_VIEW_ICON as isize
        );
    }
    set_text(studio.field("accent"), "#GGGGGG");
    update_preview(studio.0);
    assert_eq!(unsafe { IsWindowEnabled(control(studio.0, IDOK)) }, 0);
    assert_eq!(
        with_palette(control(studio.0, PREVIEW), |p| p.accent),
        color("#EFABCD", 0)
    );
    assert!(saved(studio.0).is_err());
}

/// Draws a window as Windows does for a print request and returns its pixels.
fn printed(hwnd: HWND) -> (i32, i32, Vec<u32>) {
    unsafe {
        let mut bounds = RECT::default();
        GetClientRect(hwnd, &mut bounds);
        let (width, height) = (bounds.right, bounds.bottom);
        let dc = CreateCompatibleDC(null_mut());
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: 40,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
        let old = SelectObject(dc, bitmap);
        SendMessageW(hwnd, WM_PRINTCLIENT, dc as usize, PRF_CLIENT as isize);
        GdiFlush();
        let result = std::slice::from_raw_parts(pixels as *const u32, (width * height) as usize)
            .iter()
            .map(|pixel| pixel & 0xffffff)
            .collect();
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        (width, height, result)
    }
}
fn select(studio: &Studio, field: &str, index: usize) {
    unsafe {
        let choice = studio.field(field);
        SendMessageW(choice, CB_SETCURSEL, index, 0);
        command(
            studio.0,
            GetDlgCtrlID(choice) as usize | ((CBN_SELCHANGE as usize) << 16),
        );
    }
}
fn customize_panel(studio: &Studio) {
    unsafe {
        SendMessageW(control(studio.0, SCOPE), CB_SETCURSEL, 1, 0);
        command(studio.0, SCOPE as usize | ((CBN_SELCHANGE as usize) << 16));
    }
    studio.settle();
}
/// Opens the list of a choice and clicks an entry, as with the mouse.
fn click_entry(choice: HWND, index: usize) {
    unsafe {
        SendMessageW(choice, CB_SHOWDROPDOWN, 1, 0);
        let mut info = COMBOBOXINFO {
            cbSize: std::mem::size_of::<COMBOBOXINFO>() as u32,
            ..Default::default()
        };
        assert_ne!(GetComboBoxInfo(choice, &mut info), 0);
        let mut entry = RECT::default();
        SendMessageW(
            info.hwndList,
            LB_GETITEMRECT,
            index,
            (&mut entry as *mut RECT) as isize,
        );
        let x = (entry.left + entry.right) / 2;
        let y = (entry.top + entry.bottom) / 2;
        let point = (y as isize) << 16 | x as isize;
        SendMessageW(info.hwndList, WM_MOUSEMOVE, 0, point);
        SendMessageW(info.hwndList, WM_LBUTTONDOWN, 1, point);
        SendMessageW(info.hwndList, WM_LBUTTONUP, 0, point);
    }
}
fn visible(hwnd: HWND) -> bool {
    unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & WS_VISIBLE != 0 }
}

#[test]
fn a_choice_that_replaces_the_fields_outlives_its_own_message() {
    let studio = Studio::new();
    command(studio.0, 702);
    for round in 0..50 {
        let index = round % PALETTES.len();
        let choice = control(control(studio.0, BODY), PRESET);
        click_entry(choice, index + 1);
        // Windows still works with the choice while it reports the selection.
        assert_ne!(unsafe { IsWindow(choice) }, 0);
        studio.settle();
        assert_eq!(unsafe { IsWindow(choice) }, 0);
        assert_eq!(text(studio.field("background")), PALETTES[index].1[0]);
    }
    for index in [1, 0, 1] {
        let choice = control(studio.0, SCOPE);
        click_entry(choice, index);
        assert_ne!(unsafe { IsWindow(choice) }, 0);
        studio.settle();
        assert_eq!(
            unsafe { (*state(studio.0)).draft.scope },
            index.checked_sub(1)
        );
    }
    let choice = studio.field("preset");
    click_entry(choice, 1);
    assert_ne!(unsafe { IsWindow(choice) }, 0);
    studio.settle();
    assert_eq!(unsafe { IsWindow(choice) }, 0);
    assert_eq!(
        unsafe { SendMessageW(studio.field("preset"), CB_GETCURSEL, 0, 0) },
        1
    );
}

#[test]
fn replaced_fields_appear_only_when_all_of_them_are_in_place() {
    use std::sync::Mutex;
    // What a drawn form would have shown: the form itself, and how far down the
    // choice of the panel and a field in view are.
    static SEEN: Mutex<Option<(bool, i32, i32)>> = Mutex::new(None);
    unsafe extern "system" fn probe(
        hwnd: HWND,
        message: u32,
        w: WPARAM,
        l: LPARAM,
        _: usize,
        field: usize,
    ) -> LRESULT {
        if message == WM_SETREDRAW && w != 0 {
            let top = |parent: HWND, id: i32| {
                let mut bounds = RECT::default();
                unsafe {
                    GetWindowRect(control(parent, id), &mut bounds);
                    MapWindowPoints(null_mut(), parent, (&raw mut bounds).cast(), 2);
                }
                bounds.top
            };
            let studio = unsafe { GetParent(hwnd) };
            *SEEN.lock().unwrap() =
                Some((visible(hwnd), top(studio, SCOPE), top(hwnd, field as i32)));
        }
        unsafe { DefSubclassProc(hwnd, message, w, l) }
    }
    let studio = Studio::new();
    command(studio.0, 700);
    let body = control(studio.0, BODY);
    assert!(visible(body));
    let field = unsafe { GetDlgCtrlID(studio.field("style")) };
    unsafe { SetWindowSubclass(body, Some(probe), 100, field as usize) };
    rebuild(studio.0);
    unsafe { RemoveWindowSubclass(body, Some(probe), 100) };
    // Every control starts in the upper left corner of its window.
    let seen = SEEN.lock().unwrap().take();
    assert!(
        matches!(seen, Some((false, scope, field)) if scope > 0 && field > 0),
        "{seen:?}"
    );
    assert!(visible(body));
}

#[test]
fn the_list_of_a_choice_stays_open_when_its_field_gets_the_focus() {
    let studio = Studio::new();
    let body = control(studio.0, BODY);
    for (page, field) in [(0, "style"), (1, "glass"), (4, "search")] {
        command(studio.0, 700 + page);
        let choice = studio.field(field);
        unsafe {
            SendMessageW(choice, CB_SHOWDROPDOWN, 1, 0);
            assert_ne!(SendMessageW(choice, CB_GETDROPPEDSTATE, 0, 0), 0, "{field}");
            SendMessageW(body, form::REVEAL_FOCUS, choice as usize, 0);
            assert_ne!(SendMessageW(choice, CB_GETDROPPEDSTATE, 0, 0), 0, "{field}");
            SendMessageW(choice, CB_SHOWDROPDOWN, 0, 0);
        }
    }
}

#[test]
fn a_panel_picture_continues_across_all_controls() {
    let folder = crate::picture::tests::folder();
    let path = folder.join("position.bmp");
    // The color of every point tells where it belongs.
    crate::picture::tests::bmp(&path, 256, 256, |x, y| x << 16 | y << 8);
    let studio = Studio::new();
    customize_panel(&studio);
    let preview = control(studio.0, PREVIEW);
    for field in ["picture", "dim", "zoom", "left"] {
        assert!(!visible(studio.field(field)), "{field}");
    }
    select(&studio, "picture_mode", 2);
    assert!(visible(studio.field("picture")) && visible(studio.field("dim")));
    assert!(!visible(studio.field("zoom")) && !visible(studio.field("left")));
    set_text(studio.field("picture"), &path.to_string_lossy());
    set_text(studio.field("dim"), "0");
    update_preview(studio.0);
    backdrop::settle(preview);

    let header = chrome::scale(preview, chrome::header_height(preview));
    let (width, height, _) = printed(preview);
    let expected = |x: i32, y: i32| (x * 256 / width, (y - header) * 256 / (height - header));
    let list = control(preview, LIST);
    let columns = unsafe { SendMessageW(list, LVM_GETHEADER, 0, 0) } as HWND;
    for window in [preview, list, control(preview, STATUS)] {
        let (width, height, pixels) = printed(window);
        let mut origin = POINT::default();
        unsafe { MapWindowPoints(window, preview, &mut origin, 1) };
        // The lower right corner of every control is free of text.
        let (x, y) = (width - 2, height - 1);
        let pixel = pixels[(y * width + x) as usize];
        let found = ((pixel >> 16) as i32, ((pixel >> 8) & 255) as i32);
        let wanted = expected(origin.x + x, origin.y + y);
        assert!(
            (found.0 - wanted.0).abs() <= 3 && (found.1 - wanted.1).abs() <= 3,
            "{window:?}: {pixel:06x}, expected {wanted:?}"
        );
    }
    assert!(!columns.is_null());
    // The header keeps its own color.
    let background = with_palette(preview, |p| p.background);
    let (_, _, pixels) = printed(preview);
    assert_eq!(
        pixels[(2 * width + 2) as usize],
        (background & 255) << 16 | background & 0xff00 | background >> 16
    );

    let result = saved(studio.0).unwrap();
    let picture = result.windows[0].picture.as_ref().unwrap();
    assert_eq!((picture.dim, picture.zoom), (0, 100));
    assert_eq!(
        result.panel_theme(&result.windows[0]).glass_mode,
        crate::model::GlassMode::Solid
    );
    set_text(studio.field("dim"), "91");
    assert!(saved(studio.0).is_err());
    set_text(studio.field("dim"), "");
    // Only the color again. The chosen file is kept for the next time.
    select(&studio, "picture_mode", 0);
    update_preview(studio.0);
    let result = saved(studio.0).unwrap();
    assert_ne!(
        result.panel_theme(&result.windows[0]).glass_mode,
        crate::model::GlassMode::Solid
    );
    assert_eq!(
        result.windows[0].picture.as_ref().unwrap().path,
        path.to_string_lossy()
    );
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn an_unreadable_picture_shows_the_color_and_says_so() {
    let studio = Studio::new();
    customize_panel(&studio);
    let preview = control(studio.0, PREVIEW);
    let plain = printed(preview).2;
    select(&studio, "picture_mode", 1);
    set_text(studio.field("picture"), "C:\\missing\\picture.png");
    update_preview(studio.0);
    backdrop::settle(preview);
    assert!(backdrop::failed(preview));
    assert_eq!(printed(preview).2, plain);
    update_preview(studio.0);
    assert!(
        backdrop::failed(preview),
        "It must not be read again and again"
    );
    assert_eq!(
        text(control(studio.0, FEEDBACK)),
        "This picture cannot be shown. The panel uses its color."
    );
    assert!(saved(studio.0).is_ok());
}

#[test]
#[ignore = "Measurement"]
fn painting_a_picture_costs_about_as_much_as_a_color() {
    let folder = crate::picture::tests::folder();
    let path = folder.join("photo.bmp");
    crate::picture::tests::bmp(&path, 3000, 2000, |x, y| (x * 31) ^ (y * 17));
    let studio = Studio::new();
    customize_panel(&studio);
    let preview = control(studio.0, PREVIEW);
    let measure = || {
        let started = std::time::Instant::now();
        for _ in 0..200 {
            printed(preview);
            printed(control(preview, LIST));
        }
        started.elapsed() / 200
    };
    let color = measure();
    select(&studio, "picture_mode", 1);
    set_text(studio.field("picture"), &path.to_string_lossy());
    update_preview(studio.0);
    backdrop::settle(preview);
    eprintln!("color {color:?}, picture {:?}", measure());
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
#[ignore = "Focused visual review of the design studio only"]
fn render_design_studio() {
    let destination = PathBuf::from(
        std::env::var_os("DESKTOPPLUS_DESIGN_PREVIEW").expect("Set DESKTOPPLUS_DESIGN_PREVIEW"),
    );
    std::fs::create_dir_all(&destination).unwrap();
    crate::locale::configure("de", &destination);
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let studio = Studio::new();
    unsafe {
        ShowWindow(studio.0, SW_SHOWNOACTIVATE);
    }
    for (page, name) in [
        (2, "colors"),
        (3, "typography"),
        (4, "buttons"),
        (1, "glass"),
    ] {
        command(studio.0, 700 + page);
        capture(studio.0, &destination.join(format!("{name}.bmp")));
    }
    unsafe {
        SendMessageW(control(studio.0, PREVIEW_MODE), CB_SETCURSEL, 3, 0);
        command(
            studio.0,
            PREVIEW_MODE as usize | ((CBN_SELCHANGE as usize) << 16),
        );
    }
    capture(studio.0, &destination.join("icons.bmp"));
    unsafe {
        SendMessageW(control(studio.0, PREVIEW_MODE), CB_SETCURSEL, 0, 0);
    }
    command(
        studio.0,
        PREVIEW_MODE as usize | ((CBN_SELCHANGE as usize) << 16),
    );
    unsafe {
        SendMessageW(control(studio.0, SCOPE), CB_SETCURSEL, 1, 0);
        command(studio.0, SCOPE as usize | ((CBN_SELCHANGE as usize) << 16));
    }
    studio.settle();
    command(studio.0, 702);
    capture(studio.0, &destination.join("panel.bmp"));
    if let Some(picture) = std::env::var_os("DESKTOPPLUS_DESIGN_PICTURE") {
        for (mode, name) in [(1, "section"), (2, "stretch"), (3, "tile")] {
            for view in [0, 3] {
                unsafe {
                    SendMessageW(control(studio.0, PREVIEW_MODE), CB_SETCURSEL, view, 0);
                }
                select(&studio, "picture_mode", mode);
                set_text(studio.field("picture"), &picture.to_string_lossy());
                update_preview(studio.0);
                backdrop::settle(control(studio.0, PREVIEW));
                capture(studio.0, &destination.join(format!("{name}{view}.bmp")));
            }
        }
        select(&studio, "picture_mode", 0);
    }
    unsafe {
        SetWindowPos(
            studio.0,
            null_mut(),
            0,
            0,
            chrome::scale(studio.0, 780),
            chrome::scale(studio.0, 640),
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    capture(studio.0, &destination.join("compact.bmp"));
}
fn capture(hwnd: HWND, path: &std::path::Path) {
    unsafe {
        RedrawWindow(
            hwnd,
            null(),
            null_mut(),
            RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_UPDATENOW,
        );
        let mut bounds = RECT::default();
        GetClientRect(hwnd, &mut bounds);
        let width = bounds.right;
        let height = bounds.bottom;
        let dc = CreateCompatibleDC(null_mut());
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: 40,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
        assert!(!bitmap.is_null());
        let old = SelectObject(dc, bitmap);
        let screen = GetDC(hwnd);
        BitBlt(dc, 0, 0, width, height, screen, 0, 0, SRCCOPY);
        ReleaseDC(hwnd, screen);
        GdiFlush();
        let count = (width * height * 4) as usize;
        let mut bytes = Vec::with_capacity(54 + count);
        bytes.extend_from_slice(b"BM");
        bytes.extend_from_slice(&((54 + count) as u32).to_le_bytes());
        bytes.extend_from_slice(&[0; 4]);
        bytes.extend_from_slice(&54u32.to_le_bytes());
        bytes.extend_from_slice(std::slice::from_raw_parts(
            (&info.bmiHeader as *const BITMAPINFOHEADER).cast::<u8>(),
            40,
        ));
        bytes.extend_from_slice(std::slice::from_raw_parts(pixels.cast::<u8>(), count));
        std::fs::write(path, bytes).unwrap();
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
    }
}
