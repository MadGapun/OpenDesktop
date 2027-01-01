# Technical documentation

For developers and for looking things up. This text comes from the README of the [original by Koala280](https://github.com/Koala280/OpenDesktop). Differences of this edition are listed in [FORK.en.md](../FORK.en.md).

DesktopPlus is a Windows desktop organizer with a **Rust UI and Rust core**. The primary application uses native Win32 windows, virtual list controls and the Windows shell. It does not require WPF, .NET, a browser engine or WebView.

## Build and run

Use Windows 10/11, a current stable Rust MSVC toolchain, and Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK.

```powershell
cargo run --release
```

The standalone executable is `target/release/DesktopPlus.exe`. Release builds use static CRT linking, full LTO and one code generation unit.

For an isolated configuration:

```powershell
cargo run --release -- --settings .\artifacts\sandbox\settings.json --open C:\YourFolder
```

An existing settings file is optional. `--settings` also isolates the native cache and backup directory beside that file.

## Native interface

- Design Studio under Appearance combines colors, typography, glass, header layouts and button visibility. Use color swatches to open the native color picker, enter HEX values directly, choose installed fonts, or adjust opacity and text-size sliders. Five palette templates provide starting points. The scope selector switches between the global design and individual panels; empty panel fields inherit, and the return arrow restores inheritance. Changes remain drafts until **Save design**. The live sample uses the actual panel renderer in list, icon, tabbed and collapsed views; **Preview on desktop** opens a movable sample with the real Windows glass effect.
- Background pictures (`picture.rs`, `ui/backdrop.rs`) belong to one panel and are stored as `BackgroundPicture`. A worker reads the file with Windows Imaging and prepares exactly the visible pixels, so painting only copies them. Missing, damaged and enormous files (over 250 megapixels) leave the panel color. Saving copies the file (up to 100 MB) to the native data directory's `Pictures` folder; copies are never deleted because layouts and backups can refer to them. A panel with a picture is drawn without glass.
- Workspace overview with a persistent navigation sidebar, folder and pinned-list action cards, and a roomier panel list. Toggle a panel directly in its Visible column, or select several panels and use Show/Hide or Space. Panel settings are available above the list; right-click offers further actions. Visibility is saved, and the overview also reflects the global panel toggle. All actions remain reachable at the minimum window width.
- An introduction replaces the overview while there are no panels and no saved layouts. It creates the first panel beside the main window, notices when the user moves or resizes it, and stores `IntroductionDone` in the settings. General can show it again.
- The assistant (`ui/assistant.rs` for the page, `ui/app/assistant_flows.rs` for the content) is a list of flows with fixed questions. Answers stay in memory until the summary is confirmed; only then `apply` changes settings through the same functions as the settings pages. All its texts are in `locale/guides.rs`, and a test fails if one has no translation.
- The topic for desktop icons (`assistant_flows/desktop.rs`) reads both desktops once when it opens. `desktop_icons.rs` tells programs, games, websites and files apart by the target stored in the shortcut and by the usual folders and addresses of game stores; it never opens a target or uses the internet. Panels without a suggestion are asked about first, because each icon goes into one panel only.
- General, Appearance and Keyboard shortcuts are available directly from the workspace sidebar. Each tab saves or cancels its own changes and retains drafts when switching tabs. Language import, the settings folder, help and exit are under General. Forms share consistent typography, rounded controls, animated switches, themed menus and scrollbars; keyboard focus scrolls fields into view.
- Floating folder, pinned-list and Recycle Bin panels.
- Compact dark panel headers with integrated tabs, fine separators and a curved active-tab outline. Hovering over the search button morphs it into a focused input; the field stays open for clicking and selecting text, and collapses when the pointer leaves or focus moves elsewhere. With text in it, it stays open until Escape is pressed or the title bar is clicked. Ctrl+F also opens search. Panels drag by their header, resize at their edges and collapse to a 48px strip while keeping their tabs visible. Settings, navigation, views and tab actions are available from the header's gear menu.
- A quiet trash icon beside search empties the active folder after an anchored confirmation showing the source and item count. It includes hidden items and subfolders even during a search, moves folder contents to the Windows Recycle Bin, and only removes references from pinned lists, whose items from the desktop return to it. Recycle Bin panels use the same header position and retain the Windows empty-bin confirmation.
- The trash icon is hidden by default. Show or hide it under Panel settings → Header → Show clear button. The choice is saved with the panel/tab settings; previously saved choices are retained.
- Tabs with rename, reorder, detach, merge and close. Select a panel in the overview and choose **Tabs** to show or hide individual tabs; the panel menu also offers **Hide tab** and **Manage tabs**. Hidden tabs keep their contents and settings. Hiding the active tab selects a visible one; hiding all tabs hides the panel until a tab is restored. Showing a panel with no visible tabs restores its last active tab. The overview shows visible/total tab counts when tabs are hidden.
- Panel settings with General, View, Header, Behavior and Columns pages, styled controls, keyboard focus and hover feedback. Configure the home folder, opening behavior, header actions, alignment, column visibility and panel movement; fit the panel to its contents or create a tab/panel.
- Optional expansion while the pointer is over a collapsed panel, returning to its saved collapsed position after leaving. Per-panel presets apply imported colors and fonts; choose the global appearance to reset them.
- Display-paced expand/collapse animations with precise per-monitor frame timing, finite 300 ms panel transitions and 220 ms control transitions. Centered tab groups stay on the panel center; the complete antialiased active-tab shape and accent slide together. Subpixel switches, button presses and soft color transitions share the same clock. Motion preserves its speed when interrupted or reversed and finishes at an exact endpoint. Panels reveal a stable content layout; row and scrollbar fades repaint only the affected areas, using reusable drawing buffers. Hover panels start closing on the first leave check. Windows' animation preference is respected, and the shared animation clock sleeps when transitions finish.
- Details, icon and photo views, including asynchronous Windows thumbnails and original shortcut icons requested at the current display resolution.
- Ctrl+mouse wheel zoom from 70 to 200% per panel. Text uses DirectWrite; fonts, icons, spacing and columns scale with zoom and monitor DPI. Dark scrollbars support dragging and page scrolling.
- Every arrangement of monitors (position, size and scaling) keeps its own panel places. The last eight arrangements are remembered.
- The page **Arrange panels** and the tray menu line up all visible panels. `grid.rs` calculates the cells of one monitor from its work area, the heights and the choices; it knows no windows, so its tests cover corners, orders, scaling and missing room. `ui/app/arrange.rs` applies the cells per monitor. Sizes are for a scaling of 100 %. If there is no room, panels become narrower down to 220 pixels; those that still do not fit stay where they are and are counted.
- `PanelGrid` in the settings holds the choices, the order of the panel IDs and the places from before. While `Active` is set, `App::changed` starts a short timer that moves panels into their cells, unless one is being held or unfolded under the pointer, or the monitors are changing. A second look finds nothing to move, so this cannot loop. A dragged panel takes the position in the order whose cell is nearest. A layout stores the grid only if it was active; loading a layout or restore point without one ends keeping the grid and moves nothing. Earlier versions keep the value without using it.
- An unfolding panel is placed directly in front of the frontmost panel (`bring_before_others`), so it covers other panels but not the windows of other programs. The time of unfolding is remembered, and every operation that restacks all panels keeps that order. Panels that were opened with a click (`held`) stay ahead of those that only unfold under the pointer. For panels with **Expand on mouse hover**, `App::header_click` holds the rules for clicks on the title. A click is a press on the caption after which the pointer is still in place (`caption_press` in `ui.rs`); every other press is a move. `ui/desktop_clicks.rs` notices a double-click on the empty desktop: a hidden window on its own thread receives a copy of the mouse input (raw input, no hook), only while such a panel is open. Before the settings are saved on exit, these panels are folded into their own place. While a panel is dragged, `snap_panel` in `ui.rs` applies the pure function in `snap.rs` to `WM_MOVING`; the free place always follows from the pointer, so a snapped panel comes loose again.
- A panel that opens near the bottom edge moves up. It remembers where it was folded and returns there, unless it was moved in between.
- `ui/app/layouts.rs` saves layouts and switches between them. `ActiveLayout` in the settings names the layout that was saved or loaded last. When another one takes over, the present panels are first stored in it, so nothing is lost and no restore point is needed. Panels that belong to no layout, and loading the shown layout again, still create one. A layout also stores `PanelPlaces`, its places per monitor arrangement, and `Hotkey`. Items in `.DesktopItems` that a saved layout lists stay there while another layout is shown; they return to the desktop once neither the panels nor a layout list them.
- `--layout NAME` switches to a layout. If the program is running, the second start sends it the name with `WM_COPYDATA` and ends; otherwise the program starts with that layout and without its window. The shortcuts on the desktop use this. Sorting and the assistant leave these shortcuts on the desktop (`shell::switches_layout`).
- Panels that touch the lower edge of a folded title above them move down when that panel is opened with a click, and the panels below them move along. `push.rs` calculates the distances from the places of the folded panels and knows no windows. `ui/app/pushing.rs` applies them after every change (`App::changed`), so folding, hiding, moving and removing a panel need no code of their own. The pushed place is only shown: `capture_geometry` keeps the panel's own place as long as the panel is where it was pushed to, so settings, places per monitor arrangement, layouts and restore points never contain the other one. After a click on a panel that has to move, the move waits for the double-click time, so that a second click still hits the title. Arranged panels are pushed as well, across the gap of the grid; `place_in_grid` compares a pushed panel's own place with its cell, so it does not pull it back, and a panel dropped among pushed ones is placed by what is seen there. Only a grid kept without folding pushes nothing, because its cells already follow the heights of the open panels. `PushPanelsBelow` in the panel options switches it off for one panel.
- A bottom-right grip resizes the panel. Double-click fits its width to the current columns; double-click again fits its height to the contents, within the monitor work area.
- Configurable metadata columns, header sorting, resizing and drag reordering. Image dimensions, authors, categories, tags and titles load on demand.
- Recursive ranked search, reusable disk caches and filesystem change notifications.
- Windows open/reveal/properties/context menus, clipboard copy/cut/paste, rename, folder creation and Recycle Bin operations.
- File drag out to Explorer; incoming file drops copy by default, Shift moves, Ctrl+Shift creates shortcuts. Pinned-list drops add references. Items from the desktop are moved unless Ctrl is held: into the folder, or for lists into `.DesktopItems` in the storage folder. Once no list and no saved layout shows such an item, it returns to the desktop. Items on the desktop of all users are copied first and then removed with the permission of Windows.
- Manual and automatic desktop sorting, custom extension rules and duplicate shortcut recovery. Automatic sorting waits until a new item has not changed for 30 seconds. The **Sort rules** workspace tab lets you add, edit, enable/disable and delete rules. Its visual editor offers file-type categories, selectable extension chips, existing folder-panel targets and a live rule preview. A **How it works** guide and a filename test explain the result without moving files.
- Saved layouts, appearance colors and font, tray controls, configurable global shortcuts and startup registration.
- English, German and Latvian resources, plus export and import of language files for any other language.
- Restore points and import of legacy ZIP backups, including recovery before uninstall.

The native controls change the visual design. Decorative WPF preset effects and custom Explorer column definitions are not implemented in this version. Their imported configuration is retained where possible.

### Updates

General includes **Automatically install updates** and **Check for updates now**. The automatic setting is imported from WPF; new configurations default to off. When enabled, release builds check GitHub one minute after startup and every six hours, retrying failed checks after 15 minutes. Downloads run in the background. A prepared automatic update is installed at the next application start; a manual check offers immediate installation and restart. Disabling automatic updates cancels the prepared automatic installation. Debug and smoke-test builds do not run the updater.

Updates require a newer stable release with a matching Rust/Win32 release manifest, architecture-specific portable ZIP and `SHA256SUMS.txt`. Downloads use Windows HTTPS/proxy support and checksum verification. The updater replaces only `DesktopPlus.exe`, for both installed and portable copies, after saving settings and waiting for the running application to exit. It keeps the previous executable beside the app and a settings snapshot under the native data directory's `Updates` folder, and records the outcome in `Updates/last-result.txt`. The installation directory must be writable. Installer registration metadata changes only when running the installer; releases that need additional installation changes should use the installer.

After replacing the program, the update helper waits until the new version has shown an answering window for five seconds. If it ends with an error before that, the previous executable and settings are restored, `Updates/failed.json` names the version, and only a manual check offers it again. The helper never ends a program that is still running.

**Use another version…** lists the stable releases of this edition (from 2.3.100, last position 100 or higher) and the versions in `Updates/Versions`. Each update first saves the running executable, its SHA-256 and the settings there; the three latest are kept. Downloads of older versions pass the same checks as updates. Settings are kept when going back. Older versions preserve fields they do not know at the top level and in panels, tabs, theme, layouts, rules and shortcuts, but not in `DesktopAutoSort`, `HeaderControls` and `AppearanceOverrides`, so put new settings elsewhere. Versions before this feature do not know that they were chosen on purpose, so going back switches **Automatically install updates** off.

## Efficiency

The UI blocks on the Windows message queue when idle; it has no continuous render loop. File listings and search work run on a background worker, and obsolete requests are cancelled. Virtual lists request visible cells instead of creating a widget for every file. Thumbnail and metadata caches are bounded.

Search starts using a saved index immediately. Initial scans start after five seconds and perform up to 64 enumeration steps or eight milliseconds of work, followed by a 40 ms pause. Directory links, junctions and protected system folders are skipped. Ranking retains at most 80 matches. Index storage targets 24 MiB per root and 64 MiB total before falling back to disk, excluding visible row data and transient buffers. Direct file events update in-memory indexes; subtree changes and lost events schedule a cooperative reconciliation. Index changes are saved atomically. File transfers run one after another on their own thread. Missing folders are checked again when a drive is connected and at growing intervals of 15 seconds to 10 minutes.

These design choices reduce overhead. They are not a guarantee of a particular speedup over WPF; compare equivalent folders, views and workloads when benchmarking.

## Settings and recovery

On first normal launch, the application imports `%APPDATA%\DesktopPlus_Settings.json` if no native settings exist. The legacy file is left untouched and its original contents are copied into the native data directory.

| Data | Location |
| --- | --- |
| Native settings | `%APPDATA%\DesktopPlus\Native\settings.json` |
| Caches, languages and restore points | `%LOCALAPPDATA%\DesktopPlus\Native\` |
| Sorted desktop files | `%LOCALAPPDATA%\DesktopPlus\AutoSortStorage\`, or the folder chosen under **Sort rules > Storage location** |
| Items dragged from the desktop into pinned lists | `.DesktopItems` in that folder |

After every successful start a copy of the settings is kept as `last-good-settings.json` in the `Native` data folder. It replaces a settings file that can no longer be read, otherwise the newest restore point does. The damaged file stays beside it as `settings.damaged-<time>.json`. Without any settings the program starts in the display language of Windows if it is included.

Restore points store configuration, custom languages and file identities/locations; **they do not copy file contents or recover deleted files**. Recovery never overwrites an occupied destination. Failed or ambiguous moves are reported. Five automatic restore points are retained, always including the one from before the first sort. Restore points made by hand are kept until deleted. Restoring switches automatic sorting off; legacy backups remain available.

The repository contains only the Rust application and core. The former C#/WPF application is available in Git history and the v1.x tags; importing its settings and restore archives remains supported.

## Language files

`catalog()` in `locale.rs` lists every text that is shown, each once: `locale/shared.rs` names the used texts of `assets/languages.json`, and `general.rs`, `guides.rs` and `arrange.rs` hold the others with their German and Latvian translations. The interface and the export both use this list. **A new text belongs in one of these tables.** The test `every_shown_text_can_be_translated` reads the source and fails for a text that is missing there, or that is no longer used. Texts that are put together at run time are listed in `COMPOSED`, text that is never shown through `locale::text` in `NOT_SHOWN`.

An exported file is UTF-8 JSON: `{"format": 2, "code": "fr", "name": "Français", "translations": {"Back": "Retour", "Question {number} of {total}": ""}}`. The keys are the English texts. An empty text stays English. Words in curly braces must be the same on both sides, in any order, otherwise the text also stays English. Unknown texts are ignored but kept. Files without `format` are read as before (`Loc.` keys, short keys, `resources`); exporting such a language writes the new format.

Imported files are stored as `Languages\<code>.json` in the `Native` data folder. Files in `%APPDATA%\DesktopPlus\Languages` are read first, so the `Native` folder wins. The codes `en`, `de` and `lv` are reserved. Restore points contain both formats.

## Verification and packaging

Use code checks for routine verification:

```powershell
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release
```

Package a release when needed:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-release.ps1 -Version 2.3.113
```

Visual checks are only needed when the visible interface changes and must stay limited to the affected area. Full GUI suites are not routine verification or packaging steps; run them only when explicitly requested.

The optional `scripts/test-native-ui.ps1` suite creates isolated fixture folders and checks listing, pinned items, photos, recursive search, filesystem notifications, collapse/expand and settings persistence. Reports and optional window screenshots are written under `artifacts/native-ui-tests/`. Its memory/CPU figures describe only that small fixture.

The optional `scripts/test-native-display.ps1` suite checks DirectWrite, original multi-resolution shortcut icons, zoom limits and persistence, text selection, scrollbar dragging and grip resizing/auto-fit. It writes screenshots and a report under `artifacts/display-tests/`.

`scripts/test-guides.ps1` walks through the introduction and every topic of the assistant in German like a new user, with real mouse clicks, checks what was really set up, and repeats all pages on small screens and with high scaling. It replaces the settings of the current user, so it runs only on GitHub, as the suite `Guides` of the workflow `Verify`. With `log_pictures` the log contains every picture. When a question or its answers change, change them there, too.

The wiki is written in `docs/wiki`, and `wiki.yml` publishes every change on `madgapun` at once. Each German page has an English partner under an English name, and both link to each other directly below the heading. GitHub does not tell upper and lower case or folders apart, so names must be unique across both languages. `scripts/wiki-videos.py` reads the language of a page from that link and refuses a video of the other language. In `docs/videos.json`, English videos need `"language": "en"`; without it a video is German. The pages that F1 opens are paired in `ui/app/help.rs`, and a test checks that both exist.

`scripts/make-guide-screenshots.ps1` creates the pictures of the guide in German (`docs/images/guide`) or English (`docs/images/guide/en`), through the workflow `Screenshots` with `guide`. Run it for both languages when a caption or a page changes.

The suite `Layouts` switches layouts with real keys and with shortcuts on the desktop.

`scripts/test-panel-clicks.ps1` opens, holds, folds and drags panels with real mouse input on the desktop of Explorer, as the suite `Panels` of the same workflow. It also covers snapped panels that make room, and the double-click on the empty desktop and on an icon.

The **Verify** workflow runs `scripts/test-lifecycle.ps1` with the real program, files and installer on disposable GitHub machines before each release. Not covered there: several monitors at once or mixed scaling (only a changed resolution is checked), network drives and OneDrive, regular Windows 10 and 11 (the machines run Windows Server), and operating the program in English or Latvian (only the texts are checked). The report form is checked up to the sign-in at GitHub. The tray menu is opened by the message the taskbar would send, not by a click on the icon.

See [DEPLOYMENT.md](../DEPLOYMENT.md) for installer and signing options, [CONTRIBUTING.md](../CONTRIBUTING.md) for development, and [CODE_SIGNING_POLICY.md](../CODE_SIGNING_POLICY.md) for signing policy. Local builds are unsigned unless signing is explicitly configured.

To replace an installed WPF version, use the tested-release migration procedure in [DEPLOYMENT.md](../DEPLOYMENT.md#replace-an-existing-wpf-installation-with-the-native-app). It uninstalls the old application, removes its scheduled startup task, preserves native settings and user files, and installs and starts the standalone Rust release with Windows startup enabled.
