use super::*;

// Hidden native windows exercise the real command/animation/persistence paths.
// Pointer containment is supplied directly, without moving the user's mouse.
struct Fixture {
    app: App,
    hwnd: usize,
}
impl Fixture {
    fn new(hover: bool, collapse: &str) -> Self {
        let create = || unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                wide("STATIC").as_ptr(),
                wide("DesktopPlus collapse test").as_ptr(),
                WS_POPUP,
                100,
                100,
                440,
                PANEL_HEADER_HEIGHT,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            assert!(!hwnd.is_null());
            hwnd
        };
        let main = create();
        let hwnd = create() as usize;
        unsafe { SetWindowLongPtrW(hwnd as _, GWLP_USERDATA, 2) };
        let store = Store::new(Some(
            std::env::temp_dir()
                .join(format!("desktopplus-collapse-{}", crate::model::new_id()))
                .join("settings.json"),
        ));
        let mut panel = Panel {
            is_collapsed: true,
            is_hidden: true,
            height: PANEL_HEADER_HEIGHT as f64,
            expanded_height: 400.0,
            ..Panel::default()
        };
        panel.normalize();
        panel_options::Options {
            hover,
            collapse: collapse.into(),
            ..Default::default()
        }
        .write(&mut panel);
        let window = PanelWindow {
            id: panel.panel_id.clone(),
            generation: 0,
            gate: Arc::new(AtomicU64::new(0)),
            query: String::new(),
            sort: 0,
            descending: false,
            hover_restore: None,
            folded_place: None,
            pushed: None,
            unfolded: None,
            held: false,
            clicked: None,
            hover_suppressed: false,
            fit_after_load: None,
            image_gate: Arc::new(AtomicU64::new(0)),
            pending_zoom: None,
        };
        Self {
            app: App {
                main,
                worker: Worker::start(main as usize, store.data.join("SearchIndex")),
                store,
                settings: Settings {
                    windows: vec![panel],
                    ..Default::default()
                },
                preference_languages: Vec::new(),
                updater: crate::update::Updater::default(),
                desktop_clicks: desktop_clicks::Clicks::default(),
                windows: HashMap::from([(hwnd, window)]),
                hidden: false,
                foreground: false,
                foreground_restore: None,
                foreground_pressed: None,
                exiting: false,
                tray: unsafe { std::mem::zeroed() },
                smoke: None,
                started: Instant::now(),
                sorting: false,
                smoke_errors: Vec::new(),
                settling: Default::default(),
                displays_changing: false,
                kept_items: HashSet::new(),
                layout_hotkeys: 0,
            },
            hwnd,
        }
    }
    fn bounds(&self) -> RECT {
        let mut bounds = RECT::default();
        unsafe { GetWindowRect(self.hwnd as _, &mut bounds) };
        motion::destination(self.hwnd as _).unwrap_or(bounds)
    }
    fn pointer(&mut self, inside: bool) {
        let mut bounds = RECT::default();
        unsafe { GetWindowRect(self.hwnd as _, &mut bounds) };
        self.app.hover_at(self.hwnd, inside, bounds);
    }
    fn double_click(&mut self, message: u32) {
        unsafe {
            window_proc(self.hwnd as _, message, HTCAPTION as usize, 20 << 16);
        }
        let events = EVENTS.with(|events| std::mem::take(&mut *events.borrow_mut()));
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::HeaderDoubleClick(hwnd) if *hwnd == self.hwnd))
        );
        for event in events {
            self.app.event(event).unwrap();
        }
    }
    fn assert_height(&self, height: i32) {
        let bounds = self.bounds();
        assert_eq!(bounds.bottom - bounds.top, height);
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        PANEL_PALETTES.with(|palettes| palettes.borrow_mut().remove(&self.hwnd));
        glass::release(self.hwnd as _);
        unsafe {
            chrome::release(self.hwnd as _);
            chrome::release(self.app.main);
            DestroyWindow(self.hwnd as _);
            DestroyWindow(self.app.main);
        }
        EVENTS.with(|events| events.borrow_mut().clear());
    }
}

#[test]
fn details_column_widths_roundtrip_without_special_handling_for_the_name_column() {
    let mut fixture = Fixture::new(false, "button");
    unsafe {
        InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES,
        });
    }
    let columns: Vec<_> = crate::metadata::COLUMNS
        .iter()
        .map(|(_, caption, width)| (*caption, *width))
        .collect();
    let list = create_list(fixture.hwnd as _, &columns);
    for name_width in [160, 540, 840] {
        let expected = [name_width, 96, 120, 148];
        for (column, width) in expected.iter().enumerate() {
            set_column_width(list, column, *width, true);
        }
        fixture.app.capture_columns(fixture.hwnd);
        let saved = fixture.app.settings.windows[0].active().extra["MetadataWidths"].clone();
        for width in [360, 1020] {
            unsafe { MoveWindow(list, 0, 0, width, 400, 0) };
            fixture.app.apply_columns(fixture.hwnd);
            for (column, expected) in expected.iter().enumerate() {
                assert_eq!(
                    unsafe { SendMessageW(list, LVM_GETCOLUMNWIDTH, column, 0) },
                    *expected as isize
                );
            }
            fixture.app.capture_columns(fixture.hwnd);
            assert_eq!(
                fixture.app.settings.windows[0].active().extra["MetadataWidths"],
                saved
            );
        }
    }
}

#[test]
fn panel_theme_switch_replaces_colors_in_nested_controls_without_tinting_main() {
    let mut fixture = Fixture::new(false, "both");
    fixture.app.settings.appearance.glass_mode = crate::model::GlassMode::Solid;
    let panel = fixture.hwnd as HWND;
    let body = child(panel, "STATIC", "", 801, 0);
    let label = child(body, "STATIC", "Theme", 2000, 0);
    let owned = unsafe {
        CreateWindowExW(
            0,
            wide("STATIC").as_ptr(),
            null(),
            WS_POPUP,
            0,
            0,
            200,
            100,
            panel,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        )
    };
    assert!(!owned.is_null());
    let owned_body = child(owned, "STATIC", "", 801, 0);
    let global = with_palette(fixture.app.main, |p| (p.background, p.accent));
    fixture.app.settings.presets = vec![
        serde_json::json!({"Name": "Forest", "Settings": {
            "BackgroundColor": "#103020", "HeaderColor": "#205030", "AccentColor": "#80EEA0"
        }}),
        serde_json::json!({"Name": "Paper", "Settings": {
            "BackgroundColor": "#FAF0E0", "HeaderColor": "#E0D0C0", "AccentColor": "#904020"
        }}),
    ];
    for (name, background, header, accent) in [
        ("Forest", "#103020", "#205030", "#80EEA0"),
        ("Paper", "#FAF0E0", "#E0D0C0", "#904020"),
        ("Forest", "#103020", "#205030", "#80EEA0"),
    ] {
        for window in [panel, body, label] {
            motion::color(window, 90, 0);
        }
        fixture.app.settings.windows[0].preset_name = name.into();
        fixture.app.apply_panel_theme(fixture.hwnd);
        for window in [panel, body, label, owned, owned_body] {
            assert_eq!(
                with_palette(window, |p| (p.background, p.surface, p.accent)),
                (color(background, 0), color(header, 0), color(accent, 0)),
                "{name}: {window:?} must use only the selected panel palette"
            );
        }
        for window in [panel, body, label] {
            assert_eq!(
                motion::color(window, 90, color(accent, 0)),
                color(accent, 0)
            );
        }
        assert_eq!(
            with_palette(fixture.app.main, |p| (p.background, p.accent)),
            global
        );
    }
    for name in ["", "Missing preset"] {
        fixture.app.settings.windows[0].preset_name = name.into();
        fixture.app.apply_panel_theme(fixture.hwnd);
        for window in [panel, label, owned_body] {
            assert_eq!(with_palette(window, |p| (p.background, p.accent)), global);
        }
    }
    // A saved global appearance controls the main window; selecting a green
    // panel preset must neither recolor it nor overwrite that saved setting.
    fixture.app.settings.appearance.background_color = "#202327".into();
    fixture.app.settings.windows[0].preset_name = "Forest".into();
    fixture.app.apply_theme();
    assert_eq!(
        with_palette(fixture.app.main, |p| p.background),
        color("#202327", 0)
    );
    assert_eq!(with_palette(label, |p| p.background), color("#103020", 0));
    fixture.app.store.save(&fixture.app.settings).unwrap();
    let saved = fixture.app.store.load(false).unwrap();
    assert_eq!(saved.appearance.background_color, "#202327");
    assert_eq!(saved.windows[0].preset_name, "Forest");
    unsafe {
        chrome::release(body);
        chrome::release(owned);
        DestroyWindow(owned);
    }
}

#[test]
fn header_double_click_pins_hover_expansion_and_restores_hover_on_release() {
    for message in [WM_NCLBUTTONDBLCLK, WM_LBUTTONDBLCLK] {
        let mut fixture = Fixture::new(true, "doubleclick");
        fixture.pointer(true);
        assert!(fixture.app.windows[&fixture.hwnd].hover_restore.is_some());
        fixture.double_click(message);
        fixture.pointer(false); // A leave event already queued before the click.
        fixture.assert_height(400);
        assert!(!fixture.app.settings.windows[0].is_collapsed);
        assert!(fixture.app.windows[&fixture.hwnd].hover_restore.is_none());
        fixture.app.capture_geometry();
        let saved: Settings =
            serde_json::from_value(serde_json::to_value(&fixture.app.settings).unwrap()).unwrap();
        assert!(!saved.windows[0].is_collapsed);
        assert_eq!(saved.windows[0].expanded_height, 400.0);

        fixture.double_click(message);
        fixture.pointer(true); // Still over the header: do not reopen immediately.
        assert!(fixture.app.settings.windows[0].is_collapsed);
        assert!(fixture.app.windows[&fixture.hwnd].hover_restore.is_none());
        fixture.assert_height(chrome::scale(fixture.hwnd as _, PANEL_HEADER_HEIGHT));
        motion::cancel_resize(fixture.hwnd as _);
        fixture.pointer(false);
        fixture.pointer(true);
        assert!(fixture.app.windows[&fixture.hwnd].hover_restore.is_some());
        fixture.assert_height(400);
        fixture.pointer(false);
        fixture.assert_height(chrome::scale(fixture.hwnd as _, PANEL_HEADER_HEIGHT));
    }
}

#[test]
fn first_caption_click_does_not_turn_double_click_into_a_collapse() {
    let mut fixture = Fixture::new(true, "both");
    fixture.pointer(true);
    // The first click arrives before the actual double-click message.
    motion::cancel_resize(fixture.hwnd as _);
    fixture
        .app
        .event(Event::HeaderClick(fixture.hwnd, false))
        .unwrap();
    fixture.double_click(WM_NCLBUTTONDBLCLK);
    fixture.pointer(false);
    fixture.assert_height(400);
    assert!(!fixture.app.settings.windows[0].is_collapsed);
}

#[test]
fn header_double_click_can_pin_before_the_first_hover_tick() {
    let mut fixture = Fixture::new(true, "both");
    fixture.double_click(WM_LBUTTONDBLCLK);
    fixture.pointer(false);
    fixture.assert_height(400);
    assert!(!fixture.app.settings.windows[0].is_collapsed);
}

#[test]
fn the_first_double_click_closes_a_panel_that_was_already_open() {
    // Hover was switched on while the panel was open, or it was open at the start.
    let mut fixture = Fixture::new(true, "both");
    fixture.app.settings.windows[0].is_collapsed = false;
    fixture.double_click(WM_NCLBUTTONDBLCLK);
    assert!(fixture.app.settings.windows[0].is_collapsed);
    fixture.assert_height(chrome::scale(fixture.hwnd as _, PANEL_HEADER_HEIGHT));
    // A click while it is expanded keeps it open. Later it closes at once, too.
    fixture.pointer(false);
    fixture.pointer(true);
    motion::cancel_resize(fixture.hwnd as _);
    fixture
        .app
        .event(Event::HeaderClick(fixture.hwnd, false))
        .unwrap();
    assert!(!fixture.app.settings.windows[0].is_collapsed);
    fixture.app.windows.get_mut(&fixture.hwnd).unwrap().clicked =
        Instant::now().checked_sub(std::time::Duration::from_secs(10));
    fixture.double_click(WM_NCLBUTTONDBLCLK);
    assert!(fixture.app.settings.windows[0].is_collapsed);
}

#[test]
fn double_click_without_hover_toggles_and_button_only_mode_ignores_it() {
    for message in [WM_NCLBUTTONDBLCLK, WM_LBUTTONDBLCLK] {
        let mut fixture = Fixture::new(false, "both");
        fixture.double_click(message);
        fixture.assert_height(400);
        fixture.double_click(message);
        fixture.assert_height(chrome::scale(fixture.hwnd as _, PANEL_HEADER_HEIGHT));

        let mut fixture = Fixture::new(true, "button");
        fixture.pointer(true);
        fixture.double_click(message);
        fixture.pointer(false);
        assert!(fixture.app.settings.windows[0].is_collapsed);
        fixture.assert_height(PANEL_HEADER_HEIGHT);
    }
}

#[test]
fn collapse_button_still_closes_temporary_hover_expansion() {
    let mut fixture = Fixture::new(true, "both");
    fixture.pointer(true);
    fixture.app.command(fixture.hwnd, COLLAPSE).unwrap();
    fixture.assert_height(PANEL_HEADER_HEIGHT);
    assert!(fixture.app.settings.windows[0].is_collapsed);
    assert!(fixture.app.windows[&fixture.hwnd].hover_restore.is_none());
}

#[test]
fn saving_a_design_keeps_color_and_picture_of_one_panel() {
    let mut fixture = Fixture::new(false, "header");
    let folder = crate::picture::tests::folder();
    let path = folder.join("desktop.bmp");
    crate::picture::tests::bmp(&path, 40, 40, |_, _| 0x336699);
    let mut draft = fixture.app.settings.clone();
    draft.windows[0].appearance_overrides.background_color = Some("#123456".into());
    draft.windows[0].picture = Some(crate::model::Picture {
        path: path.to_string_lossy().into_owned(),
        mode: crate::model::PictureMode::Section,
        ..Default::default()
    });
    fixture.app.save_design(draft);
    let hwnd = fixture.hwnd as HWND;
    assert_eq!(with_palette(hwnd, |p| p.background), color("#123456", 0));
    assert_ne!(
        with_palette(fixture.app.main, |p| p.background),
        color("#123456", 0)
    );
    let started = Instant::now();
    let stored = loop {
        fixture.app.pictures_kept();
        let stored = PathBuf::from(
            &fixture.app.settings.windows[0]
                .picture
                .as_ref()
                .unwrap()
                .path,
        );
        if stored != path {
            break stored;
        }
        assert!(started.elapsed().as_secs() < 20, "The picture was not kept");
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    assert!(stored.starts_with(fixture.app.store.data.join("Pictures")));
    // Sorting the desktop moves the original. The panel does not notice.
    std::fs::remove_file(&path).unwrap();
    set_collapsed_for_test(hwnd, false);
    unsafe { SetWindowPos(hwnd, null_mut(), 0, 0, 440, 400, SWP_NOMOVE | SWP_NOZORDER) };
    backdrop::settle(hwnd);
    assert!(!backdrop::failed(hwnd));
    backdrop::release(hwnd);
    std::fs::remove_dir_all(folder).unwrap();
}
fn set_collapsed_for_test(hwnd: HWND, collapsed: bool) {
    VIEWS.with(|views| {
        if let Some(view) = views.borrow_mut().get_mut(&(hwnd as usize)) {
            view.collapsed = collapsed;
        }
    });
}

#[test]
fn a_title_click_keeps_open_or_folds_depending_on_the_settings() {
    // Without expanding under the pointer, a single click changes nothing.
    let mut fixture = Fixture::new(false, "both");
    fixture
        .app
        .event(Event::HeaderClick(fixture.hwnd, false))
        .unwrap();
    assert!(fixture.app.settings.windows[0].is_collapsed);
    // If only the button folds the panel, a click just keeps it open.
    let mut fixture = Fixture::new(true, "button");
    fixture.pointer(true);
    for _ in 0..2 {
        fixture
            .app
            .event(Event::HeaderClick(fixture.hwnd, false))
            .unwrap();
        assert!(!fixture.app.settings.windows[0].is_collapsed);
    }
}
#[test]
fn kept_open_panels_start_folded_in_their_own_place() {
    let mut fixture = Fixture::new(true, "both");
    let mut work = RECT::default();
    let mut start = RECT::default();
    let header = chrome::scale(fixture.hwnd as _, PANEL_HEADER_HEIGHT);
    unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut work).cast(), 0);
        // Opening so close to the bottom moves the panel up.
        SetWindowPos(
            fixture.hwnd as _,
            null_mut(),
            100,
            work.bottom - header - 30,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        GetWindowRect(fixture.hwnd as _, &mut start);
    }
    fixture
        .app
        .event(Event::HeaderClick(fixture.hwnd, false))
        .unwrap();
    fixture.app.capture_geometry();
    let panel = &fixture.app.settings.windows[0];
    assert!(!panel.is_collapsed && panel.top < start.top as f64);
    fixture.app.fold_for_next_start();
    let panel = &fixture.app.settings.windows[0];
    assert!(panel.is_collapsed);
    assert_eq!((panel.left, panel.top), (100.0, start.top as f64));
    assert_eq!(panel.expanded_height, 400.0);
}
