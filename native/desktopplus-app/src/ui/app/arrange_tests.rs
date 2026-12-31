use super::*;
use crate::ui::app::preferences::tests::Workspace;

/// Three open panels at uneven places. Hidden windows of the test program.
fn furnished() -> (Workspace, Vec<usize>) {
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
    let mut workspace = Workspace::new();
    // Creates the windows without showing them on the desktop.
    workspace.0.hidden = true;
    let handles = (0..3).map(|index| add(&mut workspace.0, index)).collect();
    workspace.0.capture_geometry();
    (workspace, handles)
}
fn add(app: &mut App, index: usize) -> usize {
    let mut panel = Panel {
        panel_title: format!("Panel {index}"),
        panel_type: "List".into(),
        left: 60.0 + 250.0 * index as f64,
        top: 90.0 + 37.0 * index as f64,
        width: 400.0,
        height: 300.0,
        expanded_height: 300.0,
        ..Panel::default()
    };
    panel.normalize();
    app.settings.windows.push(panel.clone());
    app.open_panel(&panel).unwrap();
    window(app, &panel.panel_id)
}
fn window(app: &App, id: &str) -> usize {
    *app.windows.iter().find(|(_, w)| w.id == id).unwrap().0
}
fn bounds(hwnd: usize) -> (i32, i32, i32, i32) {
    let mut area = RECT::default();
    unsafe { GetWindowRect(hwnd as _, &mut area) };
    let area = motion::destination(hwnd as _).unwrap_or(area);
    (area.left, area.top, area.right, area.bottom)
}
fn all(handles: &[usize]) -> Vec<(i32, i32, i32, i32)> {
    handles.iter().map(|hwnd| bounds(*hwnd)).collect()
}
/// The cells of one column that starts at the top left.
fn cells(count: i32) -> Vec<(i32, i32, i32, i32)> {
    let monitor = describe(monitor_of(&RECT::default())).unwrap();
    let s = |value: i32| value * monitor.dpi as i32 / 96;
    let (left, top) = (monitor.work.left + s(8), monitor.work.top + s(8));
    (0..count)
        .map(|index| {
            let top = top + index * (s(PANEL_HEADER_HEIGHT) + s(8));
            (left, top, left + s(300), top + s(PANEL_HEADER_HEIGHT))
        })
        .collect()
}
fn left_grid(app: &mut App) {
    app.settings.grid = Some(Grid {
        corner: Corner::TopLeft,
        ..Grid::default()
    });
}
fn settle(app: &mut App, handles: &[usize]) {
    app.event(Event::Timer(GRID_TIMER)).unwrap();
    for hwnd in handles {
        motion::cancel_resize(*hwnd as _);
    }
}
fn move_to(app: &mut App, hwnd: usize, left: i32, top: i32) {
    unsafe {
        SetWindowPos(
            hwnd as _,
            null_mut(),
            left,
            top,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    app.event(Event::Geometry(hwnd)).unwrap();
}

#[test]
fn arranging_folds_all_panels_and_doing_it_again_changes_nothing() {
    let (mut workspace, handles) = furnished();
    let app = &mut workspace.0;
    let before = all(&handles);
    left_grid(app);
    assert_eq!(app.arrange_panels(), Ok(0));
    assert_eq!(all(&handles), cells(3));
    assert!(app.settings.windows.iter().all(|panel| panel.is_collapsed));
    settle(app, &handles);
    let settings = serde_json::to_value(&app.settings).unwrap();
    assert_eq!(app.arrange_panels(), Ok(0));
    settle(app, &handles);
    assert_eq!(all(&handles), cells(3));
    assert_eq!(settings, serde_json::to_value(&app.settings).unwrap());
    // One command brings back the places and unfolds the panels again.
    app.command(app.main as usize, EARLIER_PLACES).unwrap();
    assert_eq!(all(&handles), before);
    assert!(app.settings.windows.iter().all(|panel| !panel.is_collapsed));
    settle(app, &handles);
    assert_eq!(all(&handles), before);
    assert!(app.restore_places().is_err());
}

#[test]
fn open_panels_keep_their_height_without_overlap() {
    let (mut workspace, handles) = furnished();
    let app = &mut workspace.0;
    app.set_panel_collapsed(handles[1], true);
    left_grid(app);
    app.settings.grid.as_mut().unwrap().fold = false;
    app.arrange_panels().unwrap();
    let height = |area: (i32, i32, i32, i32)| area.3 - area.1;
    let places = all(&handles);
    assert_eq!((height(places[0]), height(places[2])), (300, 300));
    let gap = places[1].1 - places[0].3;
    assert_eq!(gap, places[2].1 - places[1].3);
    assert!(gap > 0 && places.iter().all(|place| place.0 == places[0].0));
    // Unfolding the middle one moves the last one down.
    app.set_panel_collapsed(handles[1], false);
    settle(app, &handles);
    let places = all(&handles);
    assert_eq!(height(places[1]), 300);
    let overlapping = |a: &(i32, i32, i32, i32), b: &(i32, i32, i32, i32)| {
        a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
    };
    assert!(!overlapping(&places[0], &places[1]) && !overlapping(&places[1], &places[2]));
    assert!(!overlapping(&places[0], &places[2]));
}

#[test]
fn a_panel_opened_near_the_bottom_folds_back_into_its_cell() {
    let (mut workspace, handles) = furnished();
    let app = &mut workspace.0;
    left_grid(app);
    let grid = app.settings.grid.as_mut().unwrap();
    grid.corner = Corner::BottomLeft;
    app.arrange_panels().unwrap();
    settle(app, &handles);
    for keep in [true, false] {
        // Also without the grid, a panel returns to where it was folded.
        app.settings.grid.as_mut().unwrap().active = keep;
        for hwnd in &handles {
            let cell = bounds(*hwnd);
            app.set_panel_collapsed(*hwnd, false);
            settle(app, &handles);
            assert!(bounds(*hwnd).1 < cell.1, "it moves up to be visible");
            app.capture_geometry();
            app.set_panel_collapsed(*hwnd, true);
            assert_eq!(bounds(*hwnd), cell);
            settle(app, &handles);
            assert_eq!(bounds(*hwnd), cell);
        }
    }
    // A panel that was moved while it was open stays where it was put.
    app.set_panel_collapsed(handles[0], false);
    settle(app, &handles);
    move_to(app, handles[0], 500, 200);
    app.set_panel_collapsed(handles[0], true);
    assert_eq!((bounds(handles[0]).0, bounds(handles[0]).1), (500, 200));
}

#[test]
fn unfolding_under_the_pointer_does_not_move_the_grid() {
    let (mut workspace, handles) = furnished();
    let app = &mut workspace.0;
    for panel in &mut app.settings.windows {
        panel_options::Options {
            hover: true,
            ..Default::default()
        }
        .write(panel);
    }
    left_grid(app);
    app.settings.grid.as_mut().unwrap().corner = Corner::BottomLeft;
    app.arrange_panels().unwrap();
    settle(app, &handles);
    let cells = all(&handles);
    let hover = |app: &mut App, inside| {
        let area = bounds(handles[1]);
        let area = RECT {
            left: area.0,
            top: area.1,
            right: area.2,
            bottom: area.3,
        };
        app.hover_at(handles[1], inside, area);
    };
    hover(app, false);
    hover(app, true);
    assert_ne!(bounds(handles[1]), cells[1]);
    app.changed();
    app.event(Event::Timer(GRID_TIMER)).unwrap();
    assert_ne!(bounds(handles[1]), cells[1], "it stays open");
    assert_eq!(
        (bounds(handles[0]), bounds(handles[2])),
        (cells[0], cells[2])
    );
    hover(app, false);
    settle(app, &handles);
    assert_eq!(all(&handles), cells);
}

#[test]
fn others_follow_when_panels_are_hidden_shown_added_and_removed() {
    let (mut workspace, mut handles) = furnished();
    let app = &mut workspace.0;
    left_grid(app);
    app.arrange_panels().unwrap();
    app.set_panel_visibility(&[1], false);
    settle(app, &handles);
    let cell = cells(4);
    assert_eq!((bounds(handles[0]), bounds(handles[2])), (cell[0], cell[1]));
    // The hidden panel has kept its position in the order.
    app.settings.windows[1].is_hidden = false;
    app.changed();
    settle(app, &handles);
    assert_eq!(all(&handles), cell[..3]);
    // A new panel comes last. It stays open and folds into its cell.
    handles.push(add(app, 3));
    app.changed();
    settle(app, &handles);
    assert_eq!(all(&handles[..3]), cell[..3]);
    app.set_panel_collapsed(handles[3], true);
    settle(app, &handles);
    assert_eq!(all(&handles), cell);
    app.command(handles[0], REMOVE_PANEL).unwrap();
    handles.remove(0);
    settle(app, &handles);
    assert_eq!(all(&handles), cell[..3]);
}

#[test]
fn a_dragged_panel_takes_the_nearest_cell() {
    let (mut workspace, handles) = furnished();
    let app = &mut workspace.0;
    left_grid(app);
    app.arrange_panels().unwrap();
    settle(app, &handles);
    let cell = cells(3);
    move_to(app, handles[2], cell[0].0 + 9, cell[0].1 - 5);
    settle(app, &handles);
    assert_eq!(
        (bounds(handles[2]), bounds(handles[0]), bounds(handles[1])),
        (cell[0], cell[1], cell[2])
    );
    // A click on the title without moving leaves everything as it is.
    app.event(Event::Geometry(handles[0])).unwrap();
    settle(app, &handles);
    assert_eq!(bounds(handles[0]), cell[1]);
    // Without keeping the grid, panels stay where they are dropped.
    app.settings.grid.as_mut().unwrap().active = false;
    move_to(app, handles[2], 700, 300);
    settle(app, &handles);
    assert_eq!((bounds(handles[2]).0, bounds(handles[2]).1), (700, 300));
}

#[test]
fn layouts_bring_their_own_grid_or_none() {
    let (mut workspace, handles) = furnished();
    let app = &mut workspace.0;
    let places = |app: &App| -> Vec<_> {
        let panels = app.settings.windows.iter();
        panels
            .map(|panel| bounds(window(app, &panel.panel_id)))
            .collect()
    };
    let free = places(app);
    app.save_layout("Free".into());
    left_grid(app);
    app.arrange_panels().unwrap();
    settle(app, &handles);
    app.save_layout("Grid".into());
    // Settings survive saving and loading, and so do layouts.
    app.store.save(&app.settings).unwrap();
    let saved = app.store.load(false).unwrap();
    assert_eq!(saved.grid, app.settings.grid);
    assert!(saved.layouts[0].grid.is_none() && saved.layouts[1].grid.is_some());

    app.apply_layout(saved.layouts[0].clone()).unwrap();
    app.event(Event::Timer(GRID_TIMER)).unwrap();
    assert_eq!(places(app), free);
    let grid = app.settings.grid.clone().unwrap();
    assert!(!grid.active && grid.keep && grid.corner == Corner::TopLeft);

    app.apply_layout(saved.layouts[1].clone()).unwrap();
    app.event(Event::Timer(GRID_TIMER)).unwrap();
    assert_eq!(places(app), cells(3));
    assert!(app.settings.grid.as_ref().unwrap().active);
}

#[test]
fn settings_without_a_grid_and_restore_points_stay_as_they_are() {
    let plain = serde_json::to_value(Settings::default()).unwrap();
    assert!(plain.get("PanelGrid").is_none());
    let settings: Settings = serde_json::from_value(plain).unwrap();
    assert!(settings.grid.is_none());
    let current = Settings {
        grid: Some(Grid {
            gap: 20,
            active: true,
            ..Grid::default()
        }),
        ..Settings::default()
    };
    let restored = backup::restored_settings(settings, Some(&current));
    let grid = restored.grid.unwrap();
    assert!(!grid.active && grid.gap == 20);
}

#[test]
fn nothing_is_arranged_without_visible_panels_or_while_monitors_change() {
    let (mut workspace, handles) = furnished();
    let app = &mut workspace.0;
    let before = all(&handles);
    app.displays_changing = true;
    assert!(app.arrange_panels().is_err());
    app.displays_changing = false;
    for panel in &mut app.settings.windows {
        panel.is_hidden = true;
    }
    assert!(app.arrange_panels().is_err());
    assert_eq!(all(&handles), before);
}

#[test]
fn the_page_arranges_checks_its_values_and_fits_in_every_language() {
    let (mut workspace, handles) = furnished();
    let main = workspace.0.main;
    unsafe {
        SetWindowPos(main, null_mut(), 0, 0, 820, 500, SWP_NOMOVE | SWP_NOZORDER);
    }
    for language in ["en", "de", "lv"] {
        workspace.0.settings.language = language.into();
        workspace.0.relabel();
        workspace.0.command(main as usize, OVERVIEW).unwrap();
        // The buttons of the overview.
        check_caption(main, ARRANGE as i32, 62);
        workspace.0.command(main as usize, ARRANGE).unwrap();
        assert_eq!(dashboard::active(main), ARRANGE);
        let page = control(main, dashboard::form_id(ARRANGE));
        let body = control(page, 801);
        check_caption(page, IDOK, 24);
        for index in 0..8 {
            if !matches!(index, 0 | 6 | 7) {
                assert!(crate::locale::known(&source(index)), "{language} {index}");
                check_caption(body, 2000 + index, 0);
            } else {
                check_caption(body, 1000 + index, 60);
            }
        }
        // The lines that explain the shortcuts.
        workspace.0.command(main as usize, SHORTCUTS).unwrap();
        let shortcuts = control(control(main, dashboard::form_id(SHORTCUTS)), 801);
        for index in [1, 3, 4, 5, 7] {
            check_caption(shortcuts, 1000 + index, 0);
        }
        workspace.0.command(main as usize, ARRANGE).unwrap();
        for text in [
            "The grid is being kept.",
            "The grid is not being kept at the moment.",
            "The panels are arranged.",
            "The panels are arranged. {count} did not fit and stayed where they were.",
            "The panels are back where they were before.",
            "There are no places from before.",
            "There are no visible panels to arrange.",
            "The monitors are just changing. Please try again in a moment.",
            "Enter a gap from 0 to 100.",
            "Enter a panel width from 220 to 1200.",
        ] {
            assert!(crate::locale::known(text), "{language}: {text}");
            form::status(page, text);
            check_caption(page, 802, 0);
        }
        for (gap, width) in [("101", "300"), ("8", "219"), ("x", "300")] {
            set_text(control(body, 1001), gap);
            set_text(control(body, 1002), width);
            unsafe { SendMessageW(page, WM_COMMAND, IDOK as usize, 0) };
            workspace.events();
            assert!(workspace.0.settings.grid.is_none());
        }
        set_text(control(body, 1001), "8");
        set_text(control(body, 1002), "300");
    }
    let page = control(main, dashboard::form_id(ARRANGE));
    unsafe { SendMessageW(page, WM_COMMAND, IDOK as usize, 0) };
    workspace.events();
    // The page stays open and says how it went.
    assert_eq!(dashboard::active(main), ARRANGE);
    assert_eq!(text(control(page, 802)), arranged(0));
    let app = &mut workspace.0;
    assert!(app.settings.grid.as_ref().unwrap().active);
    assert!(app.settings.windows.iter().all(|panel| panel.is_collapsed));
    settle(app, &handles);
}
fn source(index: i32) -> String {
    match &fields(&Grid::default())[index as usize] {
        Input::Text(label, _) | Input::Choice(label, ..) => label.clone(),
        _ => unreachable!(),
    }
}
/// The caption is not cut off. `space` is what icon and margins take.
fn check_caption(parent: HWND, id: i32, space: i32) {
    let handle = control(parent, id);
    assert!(!handle.is_null(), "{id}");
    let mut area = RECT::default();
    unsafe {
        GetClientRect(handle, &mut area);
        let mut needed = RECT {
            right: area.right - chrome::scale(parent, space),
            ..RECT::default()
        };
        let room = needed.right;
        let dc = GetDC(handle);
        let old = SelectObject(dc, chrome::font(parent, 0));
        DrawTextW(
            dc,
            wide(text(handle)).as_ptr(),
            -1,
            &mut needed,
            DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX,
        );
        SelectObject(dc, old);
        ReleaseDC(handle, dc);
        assert!(
            needed.right <= room && needed.bottom <= area.bottom,
            "{id} is cut off: {}",
            text(handle)
        );
    }
}
