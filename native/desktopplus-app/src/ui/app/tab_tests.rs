use super::preferences::tests::Workspace;
use super::*;

/// One panel with a tab for each name. Every tab shows a real folder with a file.
fn panel_with_tabs(names: &[&str]) -> (Workspace, PathBuf, usize) {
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
    let directory = std::env::temp_dir().join(crate::model::new_id());
    let tabs = names
        .iter()
        .map(|name| {
            let folder = directory.join(name);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("letter.txt"), "text").unwrap();
            Tab::folder(&folder)
        })
        .collect();
    let mut panel = Panel {
        panel_title: "Tabs".into(),
        tabs: Some(tabs),
        ..Panel::default()
    };
    panel.normalize();
    let mut workspace = Workspace::new();
    workspace.0.settings.windows.push(panel.clone());
    workspace.0.open_panel(&panel).unwrap();
    let hwnd = *workspace.0.windows.keys().next().unwrap();
    (workspace, directory, hwnd)
}
fn folders(panel: &Panel) -> Vec<String> {
    let tabs = panel.tabs.as_ref().unwrap();
    tabs.iter()
        .map(|tab| {
            let name = Path::new(&tab.folder_path).file_name().unwrap();
            name.to_string_lossy().into_owned()
        })
        .collect()
}

#[test]
fn tabs_move_leave_and_close_without_touching_their_folders() {
    let (mut workspace, directory, hwnd) = panel_with_tabs(&["A", "B", "C"]);
    let app = &mut workspace.0;
    app.tab_command(hwnd, TAB_RIGHT).unwrap();
    assert_eq!(folders(&app.settings.windows[0]), ["B", "A", "C"]);
    assert_eq!(app.settings.windows[0].active_tab_index, 1);
    app.tab_command(hwnd, TAB_LEFT).unwrap();
    assert_eq!(folders(&app.settings.windows[0]), ["A", "B", "C"]);
    // There is nothing to the left of the first tab.
    app.tab_command(hwnd, TAB_LEFT).unwrap();
    assert_eq!(folders(&app.settings.windows[0]), ["A", "B", "C"]);

    app.tab_command(hwnd, DETACH_TAB).unwrap();
    assert_eq!(app.windows.len(), 2);
    assert_eq!(folders(&app.settings.windows[0]), ["B", "C"]);
    assert_eq!(folders(&app.settings.windows[1]), ["A"]);

    app.tab_command(hwnd, CLOSE_TAB).unwrap();
    assert_eq!(folders(&app.settings.windows[0]), ["C"]);
    // The last tab stays, removing the panel is a command of its own.
    app.tab_command(hwnd, CLOSE_TAB).unwrap();
    assert_eq!(folders(&app.settings.windows[0]), ["C"]);

    for name in ["A", "B", "C"] {
        assert!(directory.join(name).join("letter.txt").is_file());
    }
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn a_saved_layout_brings_back_panels_tabs_and_colors() {
    let (mut workspace, directory, hwnd) = panel_with_tabs(&["A", "B"]);
    let app = &mut workspace.0;
    app.settings.appearance.accent_color = "#12AB34".into();
    app.save_layout("Work".into());

    app.command(hwnd, REMOVE_PANEL).unwrap();
    app.settings.appearance.accent_color = "#FFFFFF".into();
    assert!(app.windows.is_empty() && app.settings.windows.is_empty());

    let layout = app.settings.layouts[0].clone();
    app.apply_layout(layout).unwrap();
    assert_eq!(app.windows.len(), 1);
    assert_eq!(app.settings.windows[0].panel_title, "Tabs");
    assert_eq!(folders(&app.settings.windows[0]), ["A", "B"]);
    assert_eq!(app.settings.appearance.accent_color, "#12AB34");
    assert_eq!(app.settings.layouts.len(), 1);
    std::fs::remove_dir_all(directory).unwrap();
}
