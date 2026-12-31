use super::*;
use crate::ui::app::preferences::tests::Workspace;

fn written(app: &App, file: &str, values: [&str; 3]) -> PathBuf {
    let path = app.store.data.join(file);
    let languages = locale::languages(&app.language_folder());
    app.write_language(&path, &languages, &values.map(str::to_owned))
        .unwrap();
    path
}
#[test]
fn a_language_is_exported_translated_imported_and_continued() {
    let mut workspace = Workspace::new();
    let app = &mut workspace.0;
    let path = written(app, "empty.json", [" Français ", " fr ", "0"]);
    let translated = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\"Save\": \"\"", "\"Save\": \"Enregistrer\"");
    std::fs::write(&path, translated).unwrap();
    let summary = app.use_language(locale::read(&path).unwrap()).unwrap();
    assert_eq!(app.settings.language, "fr");
    assert_eq!(locale::text("Save"), "Enregistrer");
    assert!(summary.starts_with("1 texts are translated, "), "{summary}");
    assert_eq!(summary.lines().count(), 1);

    // The own language is suggested and continues with the finished texts.
    let languages = locale::languages(&app.language_folder());
    assert_eq!(languages.last().unwrap().1, "Français");
    let values: Vec<_> = fields(&languages, "fr")
        .into_iter()
        .map(|field| match field {
            Input::Text(_, value) => value,
            Input::Choice(_, choices, index) => {
                assert_eq!(choices[index], "Français");
                index.to_string()
            }
            _ => unreachable!(),
        })
        .collect();
    validate(&values).unwrap();
    app.write_language(&path, &languages, &values).unwrap();
    let continued = std::fs::read_to_string(&path).unwrap();
    assert!(continued.contains("\"Save\": \"Enregistrer\""));
    assert!(continued.contains("\"Cancel\": \"\""));
    // Included languages do not suggest their own code.
    assert!(matches!(&fields(&languages, "de")[..],
        [Input::Text(_, name), Input::Text(_, code), Input::Choice(_, _, 0)]
        if name.is_empty() && code.is_empty()));
}
#[test]
fn refused_language_files_change_nothing() {
    let mut workspace = Workspace::new();
    let app = &mut workspace.0;
    let path = app.store.data.join("bad.json");
    std::fs::create_dir_all(&app.store.data).unwrap();
    for content in [
        "{\n  \"format\": 2,\n  \"code\": \"fr\"\n  \"name\": \"x\"\n}",
        r#"{"format": 2, "code": "DE", "translations": {"Save": "Sichern"}}"#,
        r#"{"code": "lv", "translations": {"AutoSortRuleShortcuts": "x"}}"#,
    ] {
        std::fs::write(&path, content).unwrap();
        assert!(app.import_language(&path).is_err());
        assert_eq!(app.settings.language, "de");
        assert_eq!(locale::text("Save"), "Speichern");
        assert!(!app.language_folder().exists());
    }
    for (name, code) in [
        ("", "fr"),
        ("x", ""),
        ("x", "f r"),
        ("x", "de"),
        ("x", "LV"),
    ] {
        assert!(validate(&[name.into(), code.into(), "0".into()]).is_err());
    }
    // An export to a place that cannot be written is reported.
    let folder = app.store.data.join("folder.json");
    std::fs::create_dir_all(&folder).unwrap();
    assert!(
        app.write_language(&folder, &[], &["x".into(), "fr".into(), "0".into()])
            .is_err()
    );
}

/// The width of one line in the font of the forms.
fn width(page: HWND, caption: &str) -> i32 {
    let mut needed = RECT::default();
    unsafe {
        let dc = GetDC(page);
        let old = SelectObject(dc, chrome::font(page, 0) as _);
        let text = wide(caption);
        DrawTextW(
            dc,
            text.as_ptr(),
            -1,
            &mut needed,
            DT_CALCRECT | DT_SINGLELINE,
        );
        SelectObject(dc, old);
        ReleaseDC(page, dc);
    }
    needed.right
}
#[test]
fn new_pages_and_the_export_fit_the_smallest_window() {
    let mut workspace = Workspace::new();
    let main = workspace.0.main;
    unsafe {
        SetWindowPos(main, null_mut(), 0, 0, 820, 500, SWP_NOMOVE | SWP_NOZORDER);
    }
    for language in ["en", "de", "lv"] {
        workspace.0.settings.language = language.into();
        workspace.0.relabel();
        for command in [GENERAL, ARRANGE] {
            workspace.0.command(main as usize, command).unwrap();
        }
        let page = control(main, dashboard::form_id(GENERAL));
        let mut body = RECT::default();
        unsafe {
            GetClientRect(control(page, 801), &mut body);
        }
        for (source, control) in [
            ("Import language file…", 0),
            ("Export language file…", 0),
            ("Double-click on the empty desktop folds opened panels", 60),
            ("Name of the language, for example Français", 0),
            ("Short code, for example fr or de-own", 0),
        ] {
            let caption = locale::text(source);
            assert!(
                width(page, &caption) < body.right - 40 - control,
                "{caption}"
            );
        }
        for field in arrange::fields(&Grid::default()) {
            let (Input::Text(source, _)
            | Input::Folder(source, _)
            | Input::Check(source, _)
            | Input::Choice(source, ..)
            | Input::Action(source, _)
            | Input::Note(source)
            | Input::Hint(source)) = field;
            let caption = locale::text(&source);
            assert!(width(page, &caption) < body.right - 40, "{caption}");
        }
    }
}

/// General, Arrange panels and the export, in every language.
#[test]
#[ignore = "Focused visual review of the new pages only"]
fn preview_languages_and_grid() {
    let destination = PathBuf::from(std::env::var_os("DESKTOPPLUS_PREVIEW").unwrap());
    let mut workspace = Workspace::new();
    let main = workspace.0.main;
    let capture = |hwnd: HWND, name: String| unsafe {
        let mut bounds = RECT::default();
        GetWindowRect(hwnd, &mut bounds);
        crate::ui::app::preferences::tests::capture_area(bounds, &destination.join(name));
    };
    for (language, width, height) in [("de", 1020, 720), ("en", 1020, 720), ("lv", 820, 500)] {
        workspace.0.settings.language = language.into();
        workspace.0.relabel();
        unsafe {
            SetWindowPos(main, HWND_TOP, 0, 0, width, height, SWP_SHOWWINDOW);
        }
        for (command, name) in [
            (OVERVIEW, "overview"),
            (GENERAL, "general"),
            (ARRANGE, "arrange"),
        ] {
            workspace.0.command(main as usize, command).unwrap();
            let started = Instant::now();
            while started.elapsed().as_millis() < 500 {
                unsafe {
                    let mut message = MSG::default();
                    while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
                        TranslateMessage(&message);
                        DispatchMessageW(&message);
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            capture(main, format!("{name}-{language}.bmp"));
        }
        unsafe extern "system" fn capture_dialog(owner: HWND, _: u32, timer: usize, _: u32) {
            unsafe {
                let dialog = GetActiveWindow();
                if text(dialog) != locale::text("Export language file") {
                    return;
                }
                let path = PathBuf::from(std::env::var_os("DESKTOPPLUS_PREVIEW").unwrap());
                let mut bounds = RECT::default();
                GetWindowRect(dialog, &mut bounds);
                let language: String = locale::text("Export")
                    .chars()
                    .filter(char::is_ascii)
                    .collect();
                let name = format!("export-{language}.bmp");
                crate::ui::app::preferences::tests::capture_area(bounds, &path.join(name));
                KillTimer(owner, timer);
                PostMessageW(dialog, WM_COMMAND, IDCANCEL as usize, 0);
            }
        }
        unsafe {
            SetTimer(main, 77, 600, Some(capture_dialog));
        }
        workspace.0.export_language().unwrap();
    }
}
