use super::*;
use crate::ui::app::preferences::tests::{Workspace, capture_area};

fn area(hwnd: HWND, parent: HWND) -> RECT {
    let mut area = RECT::default();
    unsafe {
        GetWindowRect(hwnd, &mut area);
        MapWindowPoints(null_mut(), parent, (&raw mut area).cast(), 2);
    }
    area
}
fn client(hwnd: HWND) -> RECT {
    let mut area = RECT::default();
    unsafe {
        GetClientRect(hwnd, &mut area);
    }
    area
}
fn shown(hwnd: HWND) -> bool {
    unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & WS_VISIBLE != 0 }
}

#[test]
fn page_is_translated_and_fits_the_smallest_window() {
    let mut workspace = Workspace::new();
    let main = workspace.0.main;
    unsafe {
        SetWindowPos(main, null_mut(), 0, 0, 820, 500, SWP_NOMOVE | SWP_NOZORDER);
    }
    for language in ["en", "de", "lv"] {
        workspace.0.settings.language = language.into();
        workspace.0.relabel();
        workspace.0.command(main as usize, HELP).unwrap();
        assert_eq!(dashboard::active(main), HELP);
        let page = control(main, dashboard::form_id(HELP));
        // There is nothing to save here.
        assert!(!shown(control(page, IDOK)) && !shown(control(page, IDCANCEL)));
        let body = control(page, 801);
        let width = client(body).right;
        for (index, field) in fields().iter().enumerate() {
            let (Input::Action(source, _) | Input::Note(source)) = field else {
                panic!("The page only explains and opens something");
            };
            let hwnd = control(body, 1000 + index as i32);
            let caption = text(hwnd);
            assert_eq!(caption, crate::locale::text(source));
            assert!(language == "en" || &caption != source, "{source}");
            let mut needed = RECT::default();
            unsafe {
                let dc = GetDC(hwnd);
                let old = SelectObject(dc, chrome::font(page, 0) as _);
                DrawTextW(
                    dc,
                    wide(&caption).as_ptr(),
                    -1,
                    &mut needed,
                    DT_CALCRECT | DT_SINGLELINE,
                );
                SelectObject(dc, old);
                ReleaseDC(hwnd, dc);
            }
            assert!(needed.right < width, "{language}: {caption}");
        }
        // Every entry of the sidebar stays inside the window and apart.
        let mut bottom = 0;
        for (id, _) in dashboard::NAVIGATION {
            let area = area(control(main, *id as i32), main);
            assert!(area.top >= bottom, "{id} covers the entry above");
            bottom = area.bottom;
        }
        assert!(bottom <= client(main).bottom);
    }
}

#[test]
fn every_button_of_the_page_does_something() {
    for field in fields() {
        if let Input::Action(label, action) = field {
            assert!(
                matches!(action, GUIDE | REPORT) || address(action).is_some(),
                "{label}"
            );
        }
    }
}

#[test]
fn the_guide_opens_at_pages_that_exist() {
    let wiki = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/wiki");
    assert_eq!(guide_page(None).german, "Dateien");
    assert_eq!(guide_page(None).english, "Files");
    assert_eq!(guide_page(Some(HELP)).german, "");
    for page in [
        None,
        Some(OVERVIEW),
        Some(INTRODUCTION),
        Some(ASSISTANT),
        Some(AUTO_SORT),
        Some(GENERAL),
        Some(THEMES),
        Some(SHORTCUTS),
        Some(HELP),
    ] {
        let GuidePage { german, english } = guide_page(page);
        // The start page of the wiki has no name in its address.
        let german = if german.is_empty() { "Home" } else { german };
        let text = |name: &str| {
            std::fs::read_to_string(wiki.join(format!("{name}.md")))
                .unwrap_or_else(|error| panic!("{name}: {error}"))
        };
        // Both pages are about the same: each one links to the other.
        assert!(text(german).contains(&format!("[[English version|{english}]]")));
        assert!(text(english).contains(&format!("[[Deutsche Fassung|{german}]]")));
    }
}

#[test]
fn only_the_first_press_of_f1_opens_the_guide() {
    let mut message = MSG {
        message: WM_KEYDOWN,
        wParam: VK_F1 as usize,
        ..Default::default()
    };
    assert!(is_help_key(&message));
    message.lParam = 1 << 30;
    assert!(!is_help_key(&message));
    message.lParam = 0;
    message.wParam = VK_F2 as usize;
    assert!(!is_help_key(&message));
}

/// Only the page "Help and about", in every language and in the smallest window.
#[test]
#[ignore = "Focused visual check of the help page"]
fn preview_help_page() {
    let destination = PathBuf::from(std::env::var_os("DESKTOPPLUS_PREVIEW").unwrap());
    let mut workspace = Workspace::new();
    let main = workspace.0.main;
    for (language, width, height) in [("de", 1020, 720), ("en", 1020, 720), ("lv", 820, 500)] {
        workspace.0.settings.language = language.into();
        workspace.0.relabel();
        workspace.0.command(main as usize, HELP).unwrap();
        unsafe {
            SetWindowPos(main, HWND_TOP, 0, 0, width, height, SWP_SHOWWINDOW);
        }
        let started = Instant::now();
        while started.elapsed().as_millis() < 600 {
            unsafe {
                let mut message = MSG::default();
                while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let mut bounds = RECT::default();
        unsafe {
            GetWindowRect(main, &mut bounds);
            capture_area(bounds, &destination.join(format!("help-{language}.bmp")));
        }
    }
}
