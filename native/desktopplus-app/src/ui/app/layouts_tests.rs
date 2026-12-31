use super::*;
use crate::ui::app::preferences::tests::Workspace;

fn folder(title: &str) -> Panel {
    let mut panel = Panel::folder(&std::env::temp_dir());
    panel.panel_title = title.into();
    panel.normalize();
    panel
}
fn show(app: &mut App, panels: &[Panel]) {
    app.settings.windows = panels.to_vec();
    app.reopen().unwrap();
}
fn titles(app: &App) -> Vec<&str> {
    let mut titles: Vec<_> = app
        .settings
        .windows
        .iter()
        .map(|panel| panel.panel_title.as_str())
        .collect();
    titles.sort();
    titles
}
/// Two layouts, the second one is shown.
fn two_layouts() -> Workspace {
    unsafe {
        OleInitialize(null());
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
    let app = &mut workspace.0;
    app.introduction_finished();
    show(app, &[folder("Akten")]);
    app.save_layout("Arbeit".into());
    show(app, &[folder("Fotos")]);
    app.save_layout("Privat".into());
    workspace
}
fn backups(app: &App) -> usize {
    backup::list(&app.store.data.join("Backups")).map_or(0, |files| files.len())
}

#[test]
fn the_next_layout_follows_in_a_circle_and_keeps_changes() {
    let mut workspace = two_layouts();
    let app = &mut workspace.0;
    assert_eq!(app.settings.active_layout, "Privat");
    app.settings.windows.push(folder("Musik"));
    app.event(Event::Hotkey(NEXT_HOTKEY)).unwrap();
    assert_eq!(titles(app), ["Akten"]);
    assert_eq!(app.settings.active_layout, "Arbeit");
    app.event(Event::Hotkey(NEXT_HOTKEY)).unwrap();
    assert_eq!(titles(app), ["Fotos", "Musik"]);
    // Nothing was lost, so frequent switching does not push out older backups.
    assert_eq!(backups(app), 0);
    assert_eq!(app.settings.layouts.len(), 2);
}

#[test]
fn a_layout_answers_to_its_own_keys_and_its_name() {
    let mut workspace = two_layouts();
    let app = &mut workspace.0;
    app.event(Event::Hotkey(FIRST_HOTKEY)).unwrap();
    assert_eq!(titles(app), ["Akten"]);
    // The same keys again change nothing, but bring hidden panels back.
    app.settings.windows.push(folder("Neu"));
    app.toggle();
    app.event(Event::Hotkey(FIRST_HOTKEY)).unwrap();
    assert_eq!(titles(app), ["Akten", "Neu"]);
    assert!(!app.hidden);
    app.event(Event::Layout("PRIVAT".into())).unwrap();
    assert_eq!(titles(app), ["Fotos"]);
    // A layout that was deleted since then.
    app.event(Event::Hotkey(FIRST_HOTKEY + 7)).unwrap();
    let error = app.event(Event::Layout("Weg".into())).unwrap_err();
    assert!(error.contains("Weg"), "{error}");
    assert_eq!(titles(app), ["Fotos"]);
}

#[test]
fn panels_without_a_layout_are_kept_in_a_backup() {
    let mut workspace = two_layouts();
    let app = &mut workspace.0;
    app.remove_layout(1);
    assert_eq!(app.settings.active_layout, "");
    assert_eq!(titles(app), ["Fotos"]);
    app.event(Event::Hotkey(NEXT_HOTKEY)).unwrap();
    assert_eq!(titles(app), ["Akten"]);
    assert_eq!(backups(app), 1);
    // Loading the shown layout again brings back its saved state.
    app.settings.windows.clear();
    app.load_layout(0).unwrap();
    assert_eq!(titles(app), ["Akten"]);
    assert_eq!(backups(app), 2);
}

#[test]
fn a_layout_remembers_its_places_for_every_arrangement_of_monitors() {
    let mut workspace = two_layouts();
    let app = &mut workspace.0;
    let id = app.settings.windows[0].panel_id.clone();
    let mut other = app.settings.panel_places[0].clone();
    other.displays = "another monitor".into();
    other.panels.get_mut(&id).unwrap().left = 77.0;
    app.settings.panel_places.push(other);
    app.next_layout().unwrap();
    app.next_layout().unwrap();
    assert!(app.settings.use_displays("another monitor"));
    let panel = app.settings.windows.iter().find(|p| p.panel_id == id);
    assert_eq!(panel.unwrap().left, 77.0);
}

fn workspace_field(app: &App, index: usize) -> HWND {
    let page = control(app.main, dashboard::form_id(SHORTCUTS));
    control(control(page, 801), 1000 + index as i32)
}

#[test]
fn keys_are_saved_with_the_layout_and_survive_saving_it_again() {
    let mut workspace = two_layouts();
    let app = &mut workspace.0;
    assert_eq!(hotkeys(&Settings::default()), []);
    assert_eq!(
        hotkeys(&app.settings),
        [(NEXT_HOTKEY, "Ctrl + Alt + L".to_owned())]
    );
    app.open_preference(SHORTCUTS).unwrap();
    let values: Vec<String> = [
        "Strg + Alt + H",
        "",
        "Strg + Alt + F",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "strg+alt+2",
    ]
    .map(String::from)
    .to_vec();
    // The places in the page are the ones that are read.
    for (index, shown) in [
        (0, "Ctrl + Alt + H"),
        (2, "Ctrl + Alt + F"),
        (NEXT_KEYS, "Ctrl + Alt + L"),
    ] {
        let field = workspace_field(app, index);
        assert_eq!(saved_shortcut(&text(field)), shown);
    }
    let answer = form::Answer {
        values: values.clone(),
        action: None,
    };
    app.save_preference(SHORTCUTS, answer).unwrap();
    let expected = [(FIRST_HOTKEY + 1, "Ctrl + Alt + 2".to_owned())];
    assert_eq!(hotkeys(&app.settings), expected);
    app.save_layout("privat".into());
    assert_eq!(app.settings.layouts.len(), 2);
    assert_eq!(hotkeys(&app.settings), expected);
    app.store.save(&app.settings).unwrap();
    let saved = app.store.load(false).unwrap();
    assert_eq!(hotkeys(&saved), expected);
    assert_eq!(saved.active_layout, "privat");
    // The same keys twice would leave one of them without effect.
    let mut twice = values;
    twice[SHORTCUT_FIELDS] = "Ctrl + Alt + H".into();
    let answer = form::Answer {
        values: twice,
        action: None,
    };
    assert!(app.save_preference(SHORTCUTS, answer).is_err());
    assert_eq!(hotkeys(&app.settings), expected);
}

#[test]
fn a_shortcut_on_the_desktop_names_its_layout() {
    let mut workspace = two_layouts();
    let app = &mut workspace.0;
    let desktop = app.store.data.join("Desktop");
    std::fs::create_dir_all(&desktop).unwrap();
    app.put_on_desktop(0, &desktop).unwrap();
    let link = desktop.join("Layout Arbeit.lnk");
    let target = shell::shortcut_target(&link).unwrap();
    assert!(
        target
            .arguments
            .starts_with("--layout \"Arbeit\" --settings ")
    );
    // Neither sorting nor the assistant takes it off the desktop.
    assert!(shell::switches_layout(&link));
    // Again is fine, but nothing else is overwritten.
    app.put_on_desktop(0, &desktop).unwrap();
    std::fs::write(desktop.join("Layout Privat.lnk"), "x").unwrap();
    assert!(app.put_on_desktop(1, &desktop).is_err());
    assert_eq!(shortcut_name("Layout 1"), "Layout 1");
    assert_eq!(shortcut_name("A/B: \"C\""), "Layout A_B_ _C_");
}

#[test]
fn names_reach_the_program_unchanged() {
    for (name, expected) in [
        ("Arbeit", "\"Arbeit\""),
        ("Zu Hause", "\"Zu Hause\""),
        ("Ein \"Name\"", "\"Ein \\\"Name\\\"\""),
        ("C:\\", "\"C:\\\\\""),
        ("a\\b", "\"a\\b\""),
    ] {
        assert_eq!(shell::quoted(name), expected);
    }
    let workspace = two_layouts();
    assert!(ask_for(workspace.0.main, "Büro ✓"));
    let event = EVENTS.with(|events| events.borrow_mut().pop_back());
    assert!(matches!(event, Some(Event::Layout(name)) if name == "Büro ✓"));
}

#[test]
fn items_from_the_desktop_stay_with_their_layout() {
    let mut workspace = two_layouts();
    let app = &mut workspace.0;
    app.settings.use_storage(&app.store.data.join("Storage"));
    let kept = desktop_items::folder(&app.settings).join("Editor.lnk");
    std::fs::create_dir_all(kept.parent().unwrap()).unwrap();
    std::fs::write(&kept, "x").unwrap();
    let mut list = Panel {
        panel_title: "Programme".into(),
        panel_type: "List".into(),
        pinned_items: vec![kept.to_string_lossy().into_owned()],
        ..Panel::default()
    };
    list.normalize();
    app.settings.windows.push(list);
    app.kept_items = desktop_items::listed(&app.settings);
    assert_eq!(app.kept_items.len(), 1);
    app.next_layout().unwrap();
    assert_eq!(titles(app), ["Akten"]);
    // Nothing is left to return, neither now nor at the next start.
    assert!(app.kept_items.is_empty());
    assert!(desktop_items::unlisted(&app.settings).is_empty());
    app.next_layout().unwrap();
    assert_eq!(titles(app), ["Fotos", "Programme"]);
    // Without its layout nothing shows the item any more.
    app.next_layout().unwrap();
    app.settings.layouts.remove(1);
    assert_eq!(desktop_items::unlisted(&app.settings), [kept]);
}
