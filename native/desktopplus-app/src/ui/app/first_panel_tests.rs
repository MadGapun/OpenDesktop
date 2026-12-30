use super::*;
use crate::ui::app::preferences::tests::Workspace;

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}
fn overlap(a: RECT, b: RECT) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
}
fn visible(workspace: &Workspace, id: i32) -> bool {
    let handle = control(introduction::page(workspace.0.main), id);
    unsafe { GetWindowLongPtrW(handle, GWL_STYLE) as u32 & WS_VISIBLE != 0 }
}
/// Panels use the window class that the program registers at its start.
fn register_panels() {
    unsafe {
        let class = wide(CLASS);
        RegisterClassW(&WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(window_proc),
            hInstance: GetModuleHandleW(null()),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: class.as_ptr(),
            ..std::mem::zeroed()
        });
    }
}
fn title(workspace: &Workspace) -> String {
    text(control(introduction::page(workspace.0.main), TITLE))
}
fn press(workspace: &mut Workspace, id: u16) {
    unsafe {
        SendMessageW(
            introduction::page(workspace.0.main),
            WM_COMMAND,
            id as usize,
            0,
        );
    }
    workspace.events();
}

#[test]
fn panel_and_main_window_never_overlap_on_usual_screens() {
    for (work, main) in [
        // Full HD with room on the right, room on the left, and no room.
        (rect(0, 0, 1920, 1040), rect(100, 100, 1120, 820)),
        (rect(0, 0, 1920, 1040), rect(880, 100, 1900, 820)),
        (rect(0, 0, 1920, 1040), rect(450, 100, 1470, 820)),
        // A small notebook, and a second monitor left of the first one.
        (rect(0, 0, 1366, 728), rect(180, 60, 1200, 700)),
        (rect(-1920, 0, 0, 1040), rect(-1500, 100, -480, 820)),
    ] {
        let (window, panel) = place_beside(main, work, (440, 400), 820, 12);
        assert!(!overlap(window, panel), "screen {}", work.right);
        for area in [window, panel] {
            assert!(area.left >= work.left && area.right <= work.right);
        }
        assert!(panel.top >= work.top && panel.bottom <= work.bottom);
        assert!(window.right - window.left >= 820);
        assert!(panel.right - panel.left >= 330);
    }
    // Too small for both: the panel stays completely visible.
    let (_, panel) = place_beside(
        rect(0, 0, 820, 500),
        rect(0, 0, 1024, 560),
        (440, 400),
        820,
        12,
    );
    assert!(panel.right <= 1024 && panel.left >= 0);
}

#[test]
fn only_an_empty_workspace_is_introduced() {
    let mut workspace = Workspace::new();
    assert!(workspace.0.introduction_due());
    workspace
        .0
        .settings
        .windows
        .push(Panel::folder(Path::new("C:\\")));
    assert!(!workspace.0.introduction_due());
    workspace.0.settings.windows.clear();
    workspace
        .0
        .settings
        .layouts
        .push(crate::model::Layout::default());
    assert!(!workspace.0.introduction_due());
}

#[test]
fn skipping_is_remembered_and_the_introduction_can_be_opened_again() {
    let mut workspace = Workspace::new();
    let main = workspace.0.main;
    workspace.0.command(main as usize, OVERVIEW).unwrap();
    assert_eq!(dashboard::active(main), INTRODUCTION);
    assert_eq!(title(&workspace), "Dein erstes Panel");
    press(&mut workspace, 500);
    assert_eq!(dashboard::active(main), OVERVIEW);
    assert!(introduction::page(main).is_null());
    assert!(workspace.0.settings.windows.is_empty());
    let saved = serde_json::to_string(&workspace.0.settings).unwrap();
    let loaded = crate::config::parse(&saved).unwrap();
    assert_eq!(loaded.extra[FINISHED], serde_json::Value::Bool(true));
    workspace.0.command(main as usize, OVERVIEW).unwrap();
    assert_eq!(dashboard::active(main), OVERVIEW);
    workspace.0.command(main as usize, INTRODUCTION).unwrap();
    assert_eq!(dashboard::active(main), INTRODUCTION);
    workspace.0.open_preference(SHORTCUTS).unwrap();
    assert!(introduction::page(main).is_null());
}

#[test]
fn choosing_a_folder_creates_a_panel_and_trying_it_ticks_the_steps() {
    register_panels();
    let directory = std::env::temp_dir().join(crate::model::new_id());
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(directory.join("letter.txt"), "text").unwrap();
    let mut workspace = Workspace::new();
    let main = workspace.0.main;
    workspace.0.open_introduction().unwrap();
    let choose = |workspace: &mut Workspace| {
        workspace
            .0
            .introduction_action(Action::Folder(directory.clone(), "Dokumente".into()))
            .unwrap();
        assert_eq!(workspace.0.settings.windows.len(), 1);
        *workspace.0.windows.keys().next().unwrap()
    };
    let first = choose(&mut workspace);
    assert_eq!(workspace.0.settings.windows[0].panel_title, "Dokumente");
    assert_eq!(title(&workspace), "Das ist dein Panel");
    // Choosing another folder removes only the panel, never the files.
    press(&mut workspace, 501);
    assert!(workspace.0.settings.windows.is_empty());
    assert_eq!(unsafe { IsWindow(first as _) }, 0);
    assert!(directory.join("letter.txt").is_file());
    assert_eq!(title(&workspace), "Dein erstes Panel");

    let hwnd = choose(&mut workspace);
    let ticks = |workspace: &Workspace| introduction::ticks(introduction::page(workspace.0.main));
    assert_eq!(ticks(&workspace), (false, false));
    let mut area = RECT::default();
    let shift = |area: RECT, x: i32, width: i32| unsafe {
        SetWindowPos(
            hwnd as _,
            null_mut(),
            area.left + x,
            area.top,
            area.right - area.left + width,
            area.bottom - area.top,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    };
    unsafe { GetWindowRect(hwnd as _, &mut area) };
    shift(area, 20, 0);
    workspace.0.event(Event::Geometry(hwnd)).unwrap();
    assert_eq!(ticks(&workspace), (true, false));
    unsafe { GetWindowRect(hwnd as _, &mut area) };
    shift(area, 0, -30);
    workspace.0.event(Event::Geometry(hwnd)).unwrap();
    assert_eq!(ticks(&workspace), (true, true));

    press(&mut workspace, 502);
    assert_eq!(title(&workspace), "Geschafft!");
    assert!(visible(&workspace, 505) && !visible(&workspace, 502));
    assert!(
        text(control(introduction::page(main), 522)).contains("Strg + Alt + F"),
        "the shortcut is shown in German"
    );
    assert!(!workspace.0.settings.desktop_auto_sort.auto_sort_enabled);
    press(&mut workspace, 504);
    assert_eq!(dashboard::active(main), OVERVIEW);
    assert_eq!(workspace.0.settings.windows.len(), 1);
    unsafe { DestroyWindow(hwnd as _) };
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn every_text_is_translated_and_follows_a_language_change() {
    let mut workspace = Workspace::new();
    workspace.0.open_introduction().unwrap();
    for (code, expected) in [
        ("en", "Your first panel"),
        ("lv", "Tavs pirmais panelis"),
        ("de", "Dein erstes Panel"),
    ] {
        workspace.0.settings.language = code.into();
        workspace.0.relabel();
        assert_eq!(title(&workspace), expected);
        if code != "en" {
            for source in introduction::TEXTS {
                assert_ne!(&crate::locale::text(source), source, "{code}");
            }
        }
    }
}

#[test]
fn everything_fits_into_the_smallest_window() {
    let mut workspace = Workspace::new();
    let main = workspace.0.main;
    workspace.0.open_introduction().unwrap();
    let scale = |value| chrome::scale(main, value);
    unsafe {
        SetWindowPos(
            main,
            null_mut(),
            0,
            0,
            scale(820),
            scale(500),
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    let page = introduction::page(main);
    for step in [Step::Choose, Step::Try, Step::Done] {
        introduction::show(page, step);
        let mut client = RECT::default();
        unsafe { GetClientRect(page, &mut client) };
        let mut areas: Vec<(i32, RECT)> = Vec::new();
        let mut child = unsafe { GetWindow(page, GW_CHILD) };
        while !child.is_null() {
            let id = unsafe { GetDlgCtrlID(child) };
            if visible(&workspace, id) {
                let mut area = RECT::default();
                unsafe {
                    GetWindowRect(child, &mut area);
                    MapWindowPoints(null_mut(), page, (&mut area as *mut RECT).cast(), 2);
                }
                assert!(area.bottom <= client.bottom && area.right <= client.right);
                for (other, previous) in &areas {
                    assert!(!overlap(area, *previous), "{step:?}: {id} covers {other}");
                }
                areas.push((id, area));
            }
            child = unsafe { GetWindow(child, GW_HWNDNEXT) };
        }
        assert!(areas.len() >= 5, "{step:?}");
    }
}

/// Pictures for the documentation and for a visual check of this page only.
#[test]
#[ignore = "Focused visual review of the introduction only"]
fn preview_introduction() {
    register_panels();
    let destination = PathBuf::from(std::env::var_os("DESKTOPPLUS_INTRODUCTION_PREVIEW").unwrap());
    std::fs::create_dir_all(&destination).unwrap();
    let directory = std::env::temp_dir().join(crate::model::new_id());
    std::fs::create_dir_all(&directory).unwrap();
    for name in [
        "Haushaltsplan 2027.xlsx",
        "Reiseplan Norwegen.docx",
        "Einkaufsliste.txt",
        "Garantie Waschmaschine.pdf",
        "Rezept Apfelkuchen.docx",
    ] {
        std::fs::write(directory.join(name), vec![0; 24000]).unwrap();
    }
    for (code, name) in [
        ("de", "Dokumente"),
        ("en", "Documents"),
        ("lv", "Dokumenti"),
    ] {
        let mut workspace = Workspace::new();
        workspace.0.settings.language = code.into();
        workspace.0.relabel();
        workspace.0.open_introduction().unwrap();
        let main = workspace.0.main;
        unsafe { ShowWindow(main, SW_SHOW) };
        let capture = |workspace: &mut Workspace, number: usize| {
            let started = Instant::now();
            while started.elapsed().as_millis() < 1200 {
                let mut message = MSG::default();
                while unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) } != 0 {
                    unsafe {
                        TranslateMessage(&message);
                        DispatchMessageW(&message);
                    }
                }
                workspace.events();
                workspace.0.outputs();
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            let mut area = RECT::default();
            unsafe { GetWindowRect(main, &mut area) };
            for hwnd in workspace.0.windows.keys() {
                let mut panel = RECT::default();
                unsafe { GetWindowRect(*hwnd as _, &mut panel) };
                area = rect(
                    area.left.min(panel.left),
                    area.top.min(panel.top),
                    area.right.max(panel.right),
                    area.bottom.max(panel.bottom),
                );
            }
            unsafe {
                crate::ui::app::preferences::tests::capture_area(
                    area,
                    &destination.join(format!("{code}-{number}.bmp")),
                );
            }
        };
        capture(&mut workspace, 1);
        workspace
            .0
            .introduction_action(Action::Folder(directory.clone(), name.into()))
            .unwrap();
        let hwnd = *workspace.0.windows.keys().next().unwrap();
        unsafe {
            let mut area = RECT::default();
            GetWindowRect(hwnd as _, &mut area);
            SetWindowPos(
                hwnd as _,
                null_mut(),
                area.left,
                area.top + 20,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        workspace.0.event(Event::Geometry(hwnd)).unwrap();
        capture(&mut workspace, 2);
        press(&mut workspace, 502);
        capture(&mut workspace, 3);
        unsafe { DestroyWindow(hwnd as _) };
    }
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn another_panel_does_not_cover_the_first() {
    let work = rect(0, 0, 1920, 1032);
    let window = rect(100, 100, 1120, 820);
    let first = rect(1132, 148, 1572, 548);
    assert_eq!(
        rect_of(clear_place(first, window, work, 12, &[])),
        rect_of(first)
    );
    let second = clear_place(first, window, work, 12, &[first]);
    assert!(!overlap(second, first) && !overlap(second, window));
    // No room is left: the titles stay in reach.
    let work = rect(0, 0, 1024, 720);
    let first = rect(660, 48, 1012, 448);
    let taken = [first, rect(12, 12, 640, 708)];
    let second = clear_place(first, taken[1], work, 12, &taken);
    assert!(second.left < first.left && second.top > first.top);
    assert!(second.left >= 0 && second.bottom <= 720);
}
fn rect_of(area: RECT) -> [i32; 4] {
    [area.left, area.top, area.right, area.bottom]
}
