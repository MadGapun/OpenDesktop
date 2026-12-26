use super::*;
use crate::desktop_icons::{Icon, Kind};
use crate::ui::app::preferences::tests::{Workspace, capture_area};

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
/// A workspace with two panels and folders of its own.
fn furnished() -> (Workspace, PathBuf) {
    register_panels();
    let directory = std::env::temp_dir().join(crate::model::new_id());
    let mut workspace = Workspace::new();
    for name in ["Haushalt", "Urlaub", "Garten"] {
        std::fs::create_dir_all(directory.join(name)).unwrap();
    }
    for name in ["Haushalt", "Urlaub"] {
        let panel = Panel::folder(&directory.join(name));
        workspace.0.settings.windows.push(panel.clone());
        workspace.0.open_panel(&panel).unwrap();
    }
    (workspace, directory)
}
fn page(workspace: &Workspace) -> HWND {
    assistant::page(workspace.0.main)
}
fn icon(path: &Path, kind: Kind) -> Icon {
    Icon {
        path: path.to_owned(),
        name: path.file_stem().unwrap().to_string_lossy().into_owned(),
        kind,
        shared: false,
    }
}
/// Replaces what is really on the desktop of this computer.
fn place_icons(workspace: &mut Workspace, icons: Vec<Icon>) {
    let mut session = workspace.0.session();
    session.icons = Some(Rc::new(icons));
    workspace.0.show_session(session);
}
fn sample_icons() -> Vec<Icon> {
    let mut icons: Vec<_> = [
        ("Browser", Kind::Program),
        ("Schach", Kind::Game),
        ("Wetter", Kind::Website),
        ("Einkaufsliste", Kind::File),
        ("Urlaub", Kind::Folder),
    ]
    .map(|(name, kind)| icon(Path::new(&format!("C:\\Missing\\{name}.lnk")), kind))
    .into();
    icons.extend((1..=30).map(|n| {
        icon(
            Path::new(&format!("C:\\Missing\\Programm {n}.lnk")),
            Kind::Program,
        )
    }));
    icons[0].shared = true;
    icons
}
fn title(workspace: &Workspace) -> String {
    text(control(page(workspace), TITLE))
}
fn state(app: &App) -> String {
    serde_json::to_string(&app.settings).unwrap()
}
fn next(workspace: &mut Workspace) {
    workspace.0.assistant_action(Action::Next).unwrap();
}
fn answer(workspace: &mut Workspace, key: &'static str, values: &[&str]) {
    let mut session = workspace.0.session();
    session
        .answers
        .insert(key, values.iter().map(|value| (*value).into()).collect());
    workspace.0.show_session(session);
}
/// Opens a flow, gives the answers and confirms the summary.
fn run(workspace: &mut Workspace, flow: Flow, answers: &[(&'static str, &[&str])]) -> Vec<String> {
    workspace.0.open_assistant(Some(flow)).unwrap();
    for (key, values) in answers {
        answer(workspace, key, values);
    }
    let before = state(&workspace.0);
    let count = workspace.0.questions(&workspace.0.session()).len();
    for _ in 0..count {
        next(workspace);
    }
    assert_eq!(title(workspace), tr("Is everything right?"));
    assert_eq!(
        before,
        state(&workspace.0),
        "{flow:?} changed something early"
    );
    next(workspace);
    workspace.0.session().result.expect("the flow has a result")
}

#[test]
fn every_flow_is_complete_in_every_language_and_fits_the_smallest_window() {
    let (mut workspace, _) = furnished();
    let main = workspace.0.main;
    unsafe {
        SetWindowPos(main, null_mut(), 0, 0, 820, 500, SWP_NOMOVE | SWP_NOZORDER);
    }
    for language in ["en", "de", "lv"] {
        workspace.0.settings.language = language.into();
        workspace.0.relabel();
        workspace.0.open_assistant(None).unwrap();
        let hwnd = page(&workspace);
        check_layout(hwnd);
        for entry in FLOWS {
            workspace.0.open_assistant(Some(entry.flow)).unwrap();
            let hwnd = page(&workspace);
            if entry.flow == Flow::Desktop {
                place_icons(&mut workspace, Vec::new());
                assert_eq!(workspace.0.questions(&workspace.0.session()).len(), 1);
                check_layout(hwnd);
                place_icons(&mut workspace, sample_icons());
                // The most panels that one summary can hold.
                answer(
                    &mut workspace,
                    "groups",
                    &[
                        "programs",
                        "games",
                        "websites",
                        "documents",
                        "work",
                        "private",
                    ],
                );
            }
            let count = workspace.0.questions(&workspace.0.session()).len();
            assert!((1..=9).contains(&count), "{}", entry.id);
            for step in 0..count {
                let question = &workspace.0.questions(&workspace.0.session())[step];
                assert!(!question.title.is_empty() && !question.hint.is_empty());
                // Without saved layouts there is only one thing to do.
                let enough = question.choices.len() > 1 || entry.flow == Flow::Layout;
                assert!(enough, "{} {step}", entry.id);
                assert_eq!(title(&workspace), question.title);
                // Without an answer there is always a usable default, except
                // where a wrong guess would be worse.
                if question.default.is_empty() && !question.plain && !question.optional {
                    assert_eq!(question.key, "kinds");
                    answer(&mut workspace, "kinds", &["builtin-1"]);
                }
                check_layout(hwnd);
                if step + 1 < count || !matches!(entry.flow, Flow::Files | Flow::Help) {
                    next(&mut workspace);
                }
            }
            check_layout(hwnd);
        }
    }
}
/// All visible controls lie inside the page and do not cover each other.
fn check_layout(hwnd: HWND) {
    let mut client = RECT::default();
    unsafe {
        GetClientRect(hwnd, &mut client);
    }
    let mut areas: Vec<(i32, RECT)> = Vec::new();
    for id in [TITLE, SUBTITLE].into_iter().chain(600..=660) {
        let handle = control(hwnd, id);
        if handle.is_null()
            || unsafe { GetWindowLongPtrW(handle, GWL_STYLE) } as u32 & WS_VISIBLE == 0
        {
            continue;
        }
        let mut area = RECT::default();
        unsafe {
            GetWindowRect(handle, &mut area);
            MapWindowPoints(null_mut(), hwnd, (&raw mut area).cast(), 2);
        }
        assert!(
            area.left >= 0 && area.right <= client.right && area.bottom <= client.bottom,
            "{id} leaves the page: {}",
            text(handle)
        );
        if matches!(id, TITLE | SUBTITLE | 650) {
            let mut needed = RECT {
                right: area.right - area.left,
                ..RECT::default()
            };
            unsafe {
                let dc = GetDC(handle);
                let font = chrome::font(hwnd, if id == TITLE { 2 } else { 0 });
                let old = SelectObject(dc, font);
                DrawTextW(
                    dc,
                    wide(text(handle)).as_ptr(),
                    -1,
                    &mut needed,
                    DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX,
                );
                SelectObject(dc, old);
                ReleaseDC(handle, dc);
            }
            assert!(
                needed.bottom <= area.bottom - area.top,
                "{id} is cut off: {}",
                text(handle)
            );
        }
        for (other, taken) in &areas {
            assert!(!overlaps(area, *taken), "{id} covers {other}");
        }
        areas.push((id, area));
    }
    assert!(areas.len() > 3);
}

#[test]
fn setup_creates_the_chosen_panels_and_moves_no_files() {
    register_panels();
    let directory = std::env::temp_dir().join(crate::model::new_id());
    let (first, second) = (directory.join("Haushalt"), directory.join("Urlaub"));
    for path in [&first, &second] {
        std::fs::create_dir_all(path).unwrap();
        std::fs::write(path.join("Liste.txt"), "x").unwrap();
    }
    let mut workspace = Workspace::new();
    let folders = [first.to_str().unwrap(), second.to_str().unwrap()];
    let lines = run(
        &mut workspace,
        Flow::Setup,
        &[
            ("folders", &folders),
            ("view", &["icons"]),
            ("palette", &["Forest"]),
            ("startup", &["yes"]),
        ],
    );
    let settings = &workspace.0.settings;
    assert_eq!(settings.windows.len(), 2);
    assert_eq!(workspace.0.windows.len(), 2);
    for (panel, path) in settings.windows.iter().zip(folders) {
        assert_eq!(panel.active().folder_path, path);
        assert_eq!(panel.active().view_mode, "icons");
        assert!(Path::new(path).join("Liste.txt").exists());
    }
    assert!(settings.start_with_windows);
    // Tidying up stays off unless somebody asks for it.
    assert!(!settings.desktop_auto_sort.auto_sort_enabled && !workspace.0.sorting);
    assert!(!workspace.0.introduction_due());
    assert_eq!(lines.len(), 4, "{lines:?}");
    // Running it again keeps the panels instead of doubling them.
    run(&mut workspace, Flow::Setup, &[("folders", &folders)]);
    assert_eq!(workspace.0.settings.windows.len(), 2);
}

#[test]
fn panels_are_created_adjusted_extended_and_removed() {
    let (mut workspace, directory) = furnished();
    let garden = directory.join("Garten");
    let garden = garden.to_str().unwrap();
    run(&mut workspace, Flow::NewPanel, &[("kind", &["list"])]);
    run(&mut workspace, Flow::NewPanel, &[("kind", &["bin"])]);
    run(
        &mut workspace,
        Flow::NewPanel,
        &[("folder", &[garden]), ("view", &["photos"])],
    );
    let windows = &workspace.0.settings.windows;
    assert_eq!(windows.len(), 5);
    assert!(windows[2].active().pinned());
    assert_eq!(windows[3].active().panel_type, "RecycleBin");
    assert_eq!(windows[4].active().view_mode, "photos");

    let id = windows[0].panel_id.clone();
    let chosen: &[&str] = &[&id];
    run(
        &mut workspace,
        Flow::Panel,
        &[
            ("panel", chosen),
            ("view", &["icons"]),
            ("click", &["single"]),
            ("fold", &["hover"]),
            ("lock", &["yes"]),
        ],
    );
    let panel = &workspace.0.settings.windows[0];
    let options = panel_options::Options::read(panel);
    assert_eq!(panel.active().view_mode, "icons");
    assert!(panel.active().open_items_on_single_click && panel.is_collapsed);
    assert!(options.hover && options.movement == "locked");
    // The current values are preselected, so confirming them changes nothing.
    workspace.0.capture_geometry();
    let before = state(&workspace.0);
    let lines = run(&mut workspace, Flow::Panel, &[("panel", chosen)]);
    assert_eq!(before, state(&workspace.0));
    assert_eq!(lines, [tr("Everything was already set up like this.")]);
    run(
        &mut workspace,
        Flow::Panel,
        &[("panel", chosen), ("fold", &["open"]), ("lock", &["no"])],
    );
    let panel = &workspace.0.settings.windows[0];
    let options = panel_options::Options::read(panel);
    assert!(!panel.is_collapsed && !options.hover && options.movement == "titlebar");

    run(
        &mut workspace,
        Flow::AddTab,
        &[("panel", chosen), ("folder", &[garden])],
    );
    let panel = &workspace.0.settings.windows[0];
    assert_eq!(panel.tabs.as_ref().unwrap().len(), 2);
    assert_eq!(panel.active().folder_path, garden);

    run(&mut workspace, Flow::Visibility, &[("visible", chosen)]);
    let hidden = |app: &App| {
        app.settings
            .windows
            .iter()
            .filter(|panel| panel.hidden())
            .count()
    };
    assert_eq!(hidden(&workspace.0), 4);
    let all: Vec<_> = workspace
        .0
        .settings
        .windows
        .iter()
        .map(|panel| panel.panel_id.clone())
        .collect();
    let all: Vec<_> = all.iter().map(String::as_str).collect();
    run(&mut workspace, Flow::Visibility, &[("visible", &all)]);
    assert_eq!(hidden(&workspace.0), 0);

    run(&mut workspace, Flow::Remove, &[("panel", chosen)]);
    assert_eq!(workspace.0.settings.windows.len(), 4);
    assert_eq!(workspace.0.windows.len(), 4);
    assert!(directory.join("Haushalt").is_dir());
}

#[test]
fn program_settings_follow_the_answers() {
    let (mut workspace, _) = furnished();
    run(
        &mut workspace,
        Flow::Look,
        &[
            ("palette", &["Daylight"]),
            ("glass", &["3"]),
            ("size", &["18"]),
            ("corners", &["no"]),
        ],
    );
    let theme = &workspace.0.settings.appearance;
    assert!(theme.glass_mode == GlassMode::Solid && theme.item_font_size == 18.0);
    assert!(!theme.rounded_corners);
    run(
        &mut workspace,
        Flow::Shortcuts,
        &[
            ("hide", &["Ctrl + Alt + D"]),
            ("front", &["Ctrl + Alt + V"]),
        ],
    );
    let shortcuts = &workspace.0.settings.global_shortcuts;
    assert_eq!(shortcuts.hide_panels_hotkey, "Ctrl + Alt + D");
    assert_eq!(shortcuts.foreground_panels_hotkey, "Ctrl + Alt + V");
    run(
        &mut workspace,
        Flow::Start,
        &[
            ("startup", &["no"]),
            ("close", &["Minimize"]),
            ("updates", &["no"]),
        ],
    );
    let settings = &workspace.0.settings;
    assert!(!settings.start_with_windows && !settings.auto_check_updates);
    assert_eq!(settings.close_behavior, "Minimize");

    let rules = workspace.0.settings.desktop_auto_sort.rules.len();
    let target = workspace.0.settings.windows[1].panel_title.clone();
    run(
        &mut workspace,
        Flow::Rule,
        &[
            ("kinds", &["builtin-1", "builtin-2"]),
            ("target", &[&target]),
        ],
    );
    let sorting = &workspace.0.settings.desktop_auto_sort;
    assert_eq!(sorting.rules.len(), rules + 1);
    let rule = crate::sort::matching_rule(&sorting.rules, Path::new("a.jpg"), false).unwrap();
    assert_eq!(rule.target_panel_name, target);
    assert!(rule.extensions.iter().any(|value| value.contains("jpg")));
    assert!(!sorting.auto_sort_enabled && !workspace.0.sorting);

    // Two layouts get different names, and loading brings the panels back.
    run(&mut workspace, Flow::Layout, &[]);
    run(&mut workspace, Flow::Layout, &[]);
    let names: Vec<_> = workspace
        .0
        .settings
        .layouts
        .iter()
        .map(|layout| layout.name.clone())
        .collect();
    assert_eq!(names, ["Layout 1", "Layout 2"]);
    let id = workspace.0.settings.windows[0].panel_id.clone();
    run(&mut workspace, Flow::Remove, &[("panel", &[&id])]);
    assert_eq!(workspace.0.settings.windows.len(), 1);
    run(&mut workspace, Flow::Layout, &[("layout", &["0"])]);
    assert_eq!(workspace.0.settings.windows.len(), 2);
    assert_eq!(dashboard::active(workspace.0.main), ASSISTANT);

    let backups = || {
        backup::list(&workspace.0.store.data.join("Backups"))
            .unwrap()
            .len()
    };
    let before = backups();
    run(&mut workspace, Flow::Backup, &[]);
    let backups = backup::list(&workspace.0.store.data.join("Backups")).unwrap();
    assert_eq!(backups.len(), before + 1);

    run(&mut workspace, Flow::Language, &[("language", &["en"])]);
    assert_eq!(workspace.0.settings.language, "en");
    assert_eq!(title(&workspace), "Done!");
}

#[test]
fn answers_can_be_changed_and_steps_taken_back() {
    let (mut workspace, _) = furnished();
    let app = |workspace: &mut Workspace, action| workspace.0.assistant_action(action).unwrap();
    workspace.0.open_assistant(None).unwrap();
    // The menu waits for a choice.
    next(&mut workspace);
    assert!(workspace.0.session().flow.is_none());
    app(&mut workspace, Action::Pick("look".into()));
    next(&mut workspace);
    assert_eq!(title(&workspace), tr("Which colors do you like?"));
    app(&mut workspace, Action::Pick("Rose".into()));
    for _ in 0..4 {
        next(&mut workspace);
    }
    app(&mut workspace, Action::Change(2));
    assert_eq!(title(&workspace), tr("How large should the text be?"));
    app(&mut workspace, Action::Pick("21".into()));
    next(&mut workspace);
    assert_eq!(title(&workspace), tr("Is everything right?"));
    let session = workspace.0.session();
    assert_eq!(session.answers["palette"], ["Rose"]);
    assert_eq!(session.answers["size"], ["21"]);
    for _ in 0..5 {
        app(&mut workspace, Action::Back);
    }
    assert_eq!(title(&workspace), tr("What can I help you with?"));
    // Opening another page ends the assistant without any change.
    let before = state(&workspace.0);
    let main = workspace.0.main as usize;
    workspace.0.command(main, OVERVIEW).unwrap();
    assert!(page(&workspace).is_null());
    assert_eq!(before, state(&workspace.0));
}

#[test]
fn panels_are_arranged_with_the_chosen_grid() {
    let (mut workspace, _) = furnished();
    let lines = run(
        &mut workspace,
        Flow::Arrange,
        &[
            ("corner", &["BottomLeft"]),
            ("columns", &["2"]),
            ("fold", &["no"]),
            ("keep", &["no"]),
        ],
    );
    assert_eq!(lines, [tr("The panels are arranged.")]);
    let settings = &workspace.0.settings;
    let grid = settings.grid.as_ref().unwrap();
    assert_eq!((grid.corner, grid.columns), (Corner::BottomLeft, 2));
    assert!(!grid.fold && !grid.keep && !grid.active);
    let panels = &settings.windows;
    assert!(panels.iter().all(|panel| !panel.is_collapsed));
    assert!(panels[0].left != panels[1].left && panels[0].top == panels[1].top);
    // Another number than the offered ones stays selectable.
    workspace.0.settings.grid.as_mut().unwrap().columns = 7;
    let questions = questions(
        Flow::Arrange,
        &workspace.0.settings,
        &[],
        &Session::default(),
    );
    assert_eq!(questions[1].default, ["7"]);
    assert_eq!(questions[1].choices.len(), 5);
}

#[test]
fn flows_for_panels_are_only_offered_with_panels() {
    let settings = Settings::default();
    crate::locale::configure("en", Path::new("missing"));
    let offered = menu(&settings).choices.len();
    assert_eq!(offered, FLOWS.len() - 5);
}

#[test]
fn new_panels_never_cover_others_while_there_is_room() {
    let rect = |left, top, right, bottom| RECT {
        left,
        top,
        right,
        bottom,
    };
    for work in [rect(0, 0, 1920, 1040), rect(-1920, 0, 0, 1040)] {
        let taken = [rect(work.right - 500, 0, work.right, 400)];
        let places = free_places(work, (440, 300), 12, &taken, 8);
        for (index, place) in places.iter().enumerate() {
            assert!(place.left >= work.left && place.right <= work.right);
            assert!(place.top >= work.top && place.bottom <= work.bottom);
            assert!(!overlaps(*place, taken[0]));
            assert!(!places[..index].iter().any(|other| overlaps(*place, *other)));
        }
    }
    // Far too many for a small screen: they stay completely visible.
    let work = rect(0, 0, 1024, 560);
    for place in free_places(work, (440, 300), 12, &[], 9) {
        assert!(place.left >= 0 && place.right <= 1024);
        assert!(place.top >= 0 && place.bottom <= 560);
    }
}

/// Pictures of every question, for looking at them by eye.
#[test]
#[ignore]
fn preview_assistant() {
    let destination = PathBuf::from(std::env::var_os("DESKTOPPLUS_INTRODUCTION_PREVIEW").unwrap());
    std::fs::create_dir_all(&destination).unwrap();
    let (mut workspace, _) = furnished();
    let main = workspace.0.main;
    unsafe {
        ShowWindow(main, SW_SHOW);
    }
    let capture = |workspace: &mut Workspace, name: String| {
        let started = Instant::now();
        while started.elapsed().as_millis() < 150 {
            let mut message = MSG::default();
            while unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) } != 0 {
                unsafe {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            workspace.events();
            workspace.0.outputs();
        }
        let mut area = RECT::default();
        unsafe {
            GetWindowRect(main, &mut area);
            capture_area(area, &destination.join(format!("{name}.bmp")));
        }
    };
    for (language, width, height) in [("de", 1020, 720), ("en", 1020, 720), ("lv", 820, 500)] {
        unsafe {
            SetWindowPos(main, HWND_TOP, 0, 0, width, height, SWP_NOMOVE);
        }
        workspace.0.settings.language = language.into();
        workspace.0.relabel();
        workspace.0.open_assistant(None).unwrap();
        capture(&mut workspace, format!("{language}-menu"));
        for entry in FLOWS {
            workspace.0.open_assistant(Some(entry.flow)).unwrap();
            if entry.flow == Flow::Desktop {
                place_icons(&mut workspace, sample_icons());
            }
            if entry.flow == Flow::Rule {
                answer(&mut workspace, "kinds", &["builtin-1", "builtin-2"]);
            }
            let count = workspace.0.questions(&workspace.0.session()).len();
            let last = count + usize::from(!matches!(entry.flow, Flow::Files | Flow::Help));
            for step in 0..last {
                capture(&mut workspace, format!("{language}-{}-{step}", entry.id));
                if step + 1 < last {
                    next(&mut workspace);
                }
            }
        }
    }
    for flow in [Flow::Look, Flow::Rule] {
        run(
            &mut workspace,
            flow,
            &[("palette", &["Daylight"]), ("kinds", &["builtin-1"])],
        );
        capture(&mut workspace, format!("result-{flow:?}"));
    }
}

#[test]
fn a_quick_second_click_goes_on_but_never_confirms() {
    let (mut workspace, _) = furnished();
    workspace.0.open_assistant(Some(Flow::Setup)).unwrap();
    let hwnd = page(&workspace);
    let (card, back, forward) = (600, 640, 641);
    let double = |id| assistant::counts_as_click(hwnd, id, BN_DOUBLECLICKED);
    assert!(double(back) && double(forward));
    // A double click on a card must not take the answer back.
    assert!(!double(card));
    assert!(assistant::counts_as_click(hwnd, card, BN_CLICKED));
    let count = workspace.0.questions(&workspace.0.session()).len();
    for _ in 0..count {
        next(&mut workspace);
    }
    assert_eq!(title(&workspace), tr("Is everything right?"));
    assert!(double(back) && !double(forward));
    assert!(assistant::counts_as_click(hwnd, forward, BN_CLICKED));
}

/// The items lie in a folder that is not the desktop, so the lists only refer to
/// them. Moving them is checked on a real desktop by `scripts/test-guides.ps1`.
#[test]
fn desktop_icons_are_divided_into_new_and_existing_lists() {
    let (mut workspace, directory) = furnished();
    let mut icons = Vec::new();
    for (name, kind) in [
        ("Editor.lnk", Kind::Program),
        ("Mail.lnk", Kind::Program),
        ("Schach.lnk", Kind::Game),
        ("Wetter.url", Kind::Website),
    ] {
        let path = directory.join(name);
        std::fs::write(&path, "x").unwrap();
        icons.push(icon(&path, kind));
    }
    let path = |name: &str| directory.join(name).to_string_lossy().into_owned();
    let app = |workspace: &mut Workspace, action| workspace.0.assistant_action(action).unwrap();
    let selected = |workspace: &Workspace, key: &str| {
        let session = workspace.0.session();
        let questions = workspace.0.questions(&session);
        let question = questions.iter().find(|question| question.key == key);
        question.map(|question| session.selected(question))
    };
    workspace.0.open_assistant(Some(Flow::Desktop)).unwrap();
    place_icons(&mut workspace, icons.clone());
    let before = state(&workspace.0);
    // Only panels that suit the icons are suggested.
    assert_eq!(
        selected(&workspace, "groups").unwrap(),
        ["programs", "games", "websites"]
    );
    // Without a panel for games they count as programs.
    answer(&mut workspace, "groups", &["programs"]);
    assert_eq!(selected(&workspace, "programs").unwrap().len(), 3);
    // Panels for a free choice come first and offer everything.
    answer(&mut workspace, "groups", &["programs", "games", "work"]);
    next(&mut workspace);
    next(&mut workspace);
    let question = |name: &str| tr("Icons for {name}").replace("{name}", &tr(name));
    assert_eq!(title(&workspace), question("Work"));
    for expected in [4, 0] {
        app(&mut workspace, Action::Pick(WHOLE.into()));
        assert_eq!(selected(&workspace, "work").unwrap().len(), expected);
    }
    app(&mut workspace, Action::Pick(path("Mail.lnk")));
    next(&mut workspace);
    assert_eq!(
        selected(&workspace, "programs").unwrap(),
        [path("Editor.lnk")]
    );
    next(&mut workspace);
    app(&mut workspace, Action::Pick(path("Wetter.url")));
    assert_eq!(selected(&workspace, "games").unwrap().len(), 2);
    // An icon that an earlier panel takes leaves the later one, the rest stays.
    app(&mut workspace, Action::Back);
    app(&mut workspace, Action::Back);
    app(&mut workspace, Action::Pick(path("Wetter.url")));
    assert_eq!(selected(&workspace, "games").unwrap(), [path("Schach.lnk")]);
    // Nothing is left for the others: no empty questions.
    app(&mut workspace, Action::Pick(WHOLE.into()));
    assert!(selected(&workspace, "games").is_none());
    app(&mut workspace, Action::Pick(WHOLE.into()));
    app(&mut workspace, Action::Pick(path("Mail.lnk")));
    for _ in 0..4 {
        next(&mut workspace);
    }
    assert_eq!(title(&workspace), tr("Is everything right?"));
    assert_eq!(before, state(&workspace.0));
    next(&mut workspace);
    let windows = &workspace.0.settings.windows;
    assert_eq!(windows.len(), 5);
    let items = |panel: &Panel| panel.active().pinned_items.clone();
    assert_eq!(windows[3].panel_title, tr("Programs"));
    assert_eq!(items(&windows[2]), [path("Mail.lnk")]);
    assert_eq!(items(&windows[3]), [path("Editor.lnk")]);
    assert_eq!(items(&windows[4]), [path("Schach.lnk"), path("Wetter.url")]);
    for panel in &windows[2..] {
        assert!(panel.is_collapsed && panel_options::Options::read(panel).hover);
        assert_eq!(panel.active().view_mode, "icons");
    }

    // A second time the panel with this name is used again, also if it is hidden.
    workspace.0.set_panel_visibility(&[3], false);
    workspace.0.open_assistant(Some(Flow::Desktop)).unwrap();
    place_icons(&mut workspace, icons[1..2].to_vec());
    answer(&mut workspace, "groups", &["programs"]);
    for _ in 0..5 {
        next(&mut workspace);
    }
    let windows = &workspace.0.settings.windows;
    assert_eq!(windows.len(), 5);
    assert!(!windows[3].hidden());
    assert_eq!(items(&windows[3]), [path("Editor.lnk"), path("Mail.lnk")]);

    // Everything into one panel that stays open.
    workspace.0.open_assistant(Some(Flow::Desktop)).unwrap();
    place_icons(&mut workspace, icons);
    answer(&mut workspace, "split", &["one"]);
    answer(&mut workspace, "fold", &["open"]);
    for _ in 0..4 {
        next(&mut workspace);
    }
    let panel = workspace.0.settings.windows.last().unwrap();
    assert_eq!(panel.panel_title, tr("Desktop icons"));
    assert!(items(panel).len() == 4 && !panel.is_collapsed);
}
