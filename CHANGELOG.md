# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

### Added

- The guide is now complete in English, with pictures of the English program. (#117)

### Changed

- **Open guide** and **F1** open the matching page of the English guide for every language except German. Before, they opened the README. (#117)

## [2.3.113] - 2026-12-31

Bring all panels in front of your browser and keep both hands free.

### Added

- The menu beside the clock has the command **Bring panels to the front**. It also names the keys for this and for hiding the panels. (#116)
- The page **Keyboard shortcuts** explains below each field what the keys do. (#116)

### Changed

- A short press of **Ctrl + Alt + F** leaves the panels in front of all windows. Another press puts them back, and so does a click into another window or opening something from a panel. Holding the keys shows the panels only for that time, as before. (#116)

## [2.3.112] - 2026-12-30

Panels in a grid make room for the one you open.

### Changed

- Panels that were lined up with **Arrange panels** make room, too. When you open one with a click, the ones below it move down, also while the grid is kept, and they return to their cells when you fold it. Before, the open panel covered them. (#114)

## [2.3.111] - 2026-12-30

Switch between layouts without opening the program.

### Added

- **Ctrl + Alt + L** switches to the next layout, from everywhere in Windows. The keys are only in use while there are saved layouts. Under **Keyboard shortcuts** you can change them, switch them off, and give each layout its own keys. (#109)
- **Layouts** > **Shortcut on the desktop** puts an icon for a layout on your desktop. A double-click switches to the layout, even if the program is not running yet. Sorting leaves these icons on the desktop. (#109)
- The menu **Layouts** marks the layout that is shown and names its keys. (#109)

### Changed

- Switching to another layout keeps what you changed in the present one. Before, changes were lost unless you saved the layout again. To go back to the last saved state, load the layout that is already shown. (#109)
- Items that you dragged from the desktop into a panel stay with their layout. Before, they returned to the desktop when a layout without them was loaded. (#109)
- Each layout remembers its places for every arrangement of monitors. (#109)
- The page **Keyboard shortcuts** says if a shortcut is used twice or already taken by another program. (#109)

## [2.3.110] - 2026-12-26

Keep your panels in order, work with one of them undisturbed, and use the program in any language.

### Added

- **Arrange panels** beside **Your panels** lines up all visible panels in a grid: same width, same gap, in as many columns as you like, starting from any corner. Panels can be folded at the same time. The grid is kept if you want: new panels join in, others move up, and a dragged panel takes the nearest cell. One click brings back the places from before. The command is also in the menu beside the clock, and the assistant has a topic for it. (#101)
- A dragged panel snaps to the edges of the screen and to other panels, so that they touch or line up. Hold **Alt** to place it freely. If the grid is kept, the grid decides. (#103)
- Panels that are snapped below each other make room. When you open the upper one with a click, the ones below move down instead of being covered, and they return when you fold it. Panels without room at the bottom of the screen are covered as before. Under **Behavior** in the panel settings, **Snapped panels below** switches this off for a panel. (#104)
- A double-click on the empty desktop folds all panels that were opened with a click. You can switch it off under **General**. (#103)
- **Export language file** under **General** saves every text of the program in one file, ready for translating into any language. Start with empty translations, with one of the included languages, or continue with your own. Texts without a translation are shown in English. (#102)

### Changed

- A panel comes in front of the other panels as soon as it opens, with a click or under the pointer. Before, you had to click it. Windows of other programs still cover it. (#103)
- Panels that expand under the pointer have clear rules now. A click on the title keeps the panel open and in front, also while the pointer crosses other panels. The next click folds it. A click on another title folds the first panel, with Ctrl both stay open. A double-click counts as one click. This also works for panels with a locked position. (#103)
- Panels opened this way start folded after a restart, in their own place. Before, they stayed open. (#103)
- A panel that moved up when it was opened near the bottom of the screen returns to its old place when it is folded. (#101)
- **Import language JSON** is now called **Import language file**. It can translate every text including the assistant, says how many texts are translated and which were skipped, asks before it replaces a language, and names the line of a mistake in the file. Existing language files still work. Versions before this one ignore files in the new format and show English instead. (#102)
- Error messages that were only available in English are translated. (#102)

## [2.3.108] - 2026-12-26

### Fixed

- The windows no longer pause while your settings are saved. On a busy disk, or while a backup tool or virus scanner held the file, that could take seconds. This was the known issue of the earlier versions. (#79, #98)

## [2.3.107] - 2026-12-26

Small things that stood out while going through the whole program.

### Changed

- A collapsed panel that expands under the pointer also opens while you drag something from the desktop or from another program over it. (#97)
- Without the transparency effects of Windows, frosted glass keeps the color of the panel instead of turning black or gray. The page **Glass** under **Appearance** says so. (#97)
- A folder that cannot be opened, for example on a drive that is not connected, says so in your language. Before, the panel said that the folder is empty. (#97)
- Keyboard shortcuts are shown with the key names of your language, for example **Strg** instead of **Ctrl** in German. (#97)

### Fixed

- **Fit height to contents** shows every row in the list view. (#97)
- The first double-click on the header closes a panel that was already open when **Expand on hover** was switched on or when the program started. (#97)
- The fields under **Appearance** no longer appear half finished after you choose a palette, a preset or another panel. (#97)
- New panels are drawn at once instead of staying black for a moment, and **Loading…** is translated. (#97)
- **Test a filename** has a button that says **Test** instead of **Save**, and an example in your language. (#97)
- Backups before sorting have the same name in German as the rest of the program. (#97)

### Known issues

- In rare cases the window pauses for a few seconds under constant heavy use. This was seen in long tests, also with 2.3.101. The cause is not known yet. (#79)

## [2.3.106] - 2026-12-26

Choosing a palette under Appearance no longer closes the program.

### Fixed

- Choosing a color palette, a design preset or another panel under **Appearance** with the mouse could close the program without a message. Changes that were not saved were lost. (#96)
- Lists under **Appearance** stay open at the first click. They closed at once and needed a second click. (#96)

### Known issues

- In rare cases the window pauses for a few seconds under constant heavy use. This was seen in long tests, also with 2.3.101. The cause is not known yet. (#79)

## [2.3.105] - 2026-12-25

Panels created by the included sort rules have names in your language.

### Changed

- Name the panels and folders of the included sort rules in the selected language, for example **Bilder** instead of **Images**. Names that a panel or a folder with sorted files already uses stay, and so do names you chose yourself. (#95)

### Known issues

- In rare cases the window pauses for a few seconds under constant heavy use. This was seen in long tests, also with 2.3.101. The cause is not known yet. (#79)

## [2.3.104] - 2026-12-23

The assistant clears your desktop and puts the icons into panels.

### Added

- The assistant clears the desktop. **Tidy up desktop icons** shows what is on the desktop, suggests panels such as Programs and Games, and moves the icons you choose into them. Everything can also go into one panel. New panels stay folded until you point at them. (#90)

### Changed

- Ask Windows only once for permission when several icons of the desktop of all users move into panels. (#90)
- Rename the topic for sorting files by kind to **Sort files from the desktop**. (#90)

### Known issues

- In rare cases the window pauses for a few seconds under constant heavy use. This was seen in long tests, also with 2.3.101. The cause is not known yet. (#79)

## [2.3.103] - 2026-12-23

Icons leave the desktop when you drag them into a panel, and every panel can have its own background picture.

### Added

- What you drag from the desktop into a panel leaves the desktop. A pinned list keeps it, a folder panel moves it into its folder. Hold `Ctrl` to keep the earlier behavior. Dragging from other folders works as before. (#82)
- Items return to the desktop when you remove them from the list, with **Put back on the desktop**, or when their panel or tab is removed. Uninstalling returns all of them. Nothing is overwritten. (#82)
- Ask before moving icons from the desktop of all users, because they disappear for everyone. Without permission they stay and the list refers to them. (#82)
- Give each panel its own background picture under **Appearance > Colors**: a section you choose, stretched or tiled. A slider tones it down so that names stay readable. The program keeps a copy, so the original can be moved. (#83)

### Fixed

- Show shortcuts without `.lnk` or `.url`, as Windows does. Renaming keeps the extension. (#87)
- Keep an entry in a pinned list when it is renamed there. It disappeared from the list. (#82)
- Suggest names for new pinned lists, folders, layouts and Recycle Bin panels in the language of the program. Existing names stay. (#80)

### Known issues

- In rare cases the window pauses for a few seconds under constant heavy use. This was seen in long tests, also with 2.3.101. The cause is not known yet. (#79)

## [2.3.102] - 2026-12-23

You can go back to an earlier version, choose where sorted files are stored, and open help or report a problem from the program. Setup, drives and small screens cause less trouble.

### Added

- **Use another version…** under General installs another release of this edition, or one saved on this computer. Going back switches automatic updates off so that the older version stays. (#27)
- Save the installed version with its settings before every update. The last three can be used again without internet. (#27)
- Choose the folder for sorted files with **Sort rules > Storage location**, for example one that OneDrive backs up. Files sorted before stay where they are and get their own tab. (#58)
- Remember the places of the panels for each arrangement of monitors. After docking a notebook again they return to their places. (#59)
- Add the page **Help and about**: guide, version, publisher, original project, license, changes and support. F1 opens the guide at the page that fits. The assistant has a topic for it. (#64)
- Report a problem from the program. It opens a prepared GitHub form that contains only the program and Windows version. Nothing is sent before the person submits it. (#64)

### Changed

- Return to the previous version and its settings if a new version ends with an error during its first start, and say so. That version is not installed automatically again. (#27)
- Check file commands, dragging, shortcuts, tabs, saved layouts and updates from every earlier release before publishing. (#62)
- Automatic sorting leaves a new item alone until it has not changed for 30 seconds. It could disappear while its name was being typed. (#57)

### Fixed

- Let Setup replace the running program, also versions up to 2.3.101, and start it again after a silent installation. Setup stopped after 30 seconds, because the program only hid itself. (#60)
- Save the settings and end when Windows signs out or shuts down. A change from the last half second was lost. (#60)
- Let Windows eject a drive that a panel shows. The panel shows the files again after the drive returns. (#43)
- Read a folder again if Windows could not report every change in it. (#44)
- Show at most two lines of a name below an icon, as Windows does. A third line could not be clicked. It appeared with small fonts and fonts with little line spacing. (#45)
- Translate the reasons in the list of backups. (#61)
- Open the main window in the size that fits the scaling of the screen, and never larger than the room beside the taskbar. On small screens "Next" lay below it. (#66)
- Go on with every click on "Next" in the assistant, however quickly it follows. A double click never confirms the summary. (#67)
- Show the texts of the assistant and the names in the navigation completely in narrow windows. (#68)
- Keep the text of panels readable after switching from glass to a solid background. With light colors it disappeared. (#75)
- Give another panel created in the introduction a free place. It covered the first one. (#76)
- Match the scroll bars of the settings pages to light colors. (#77)

### Known issues

- In rare cases the window pauses for a few seconds under constant heavy use. This was seen in long tests, also with 2.3.101. The cause is not known yet. (#79)

## [2.3.101] - 2026-12-23

New users are led to their first panel, an optional assistant explains and sets up every function, and sorting, restoring and copying are more reliable.

### Added

- Lead new users to their first panel in three steps: choose a folder, try the panel out, done. It appears only while there are no panels and no saved layouts, can be skipped, and is available again under General. It never moves files. (#41)
- Add an optional assistant for 15 topics, from the first setup to panels, tabs, look, sort rules, layouts, backups and shortcuts. It explains, asks fixed questions and shows a summary. Nothing changes before that is confirmed. It uses no AI and no internet. (#42)
- Explain every function step by step in the German wiki. New users are led to their first panel. The pictures are created on GitHub from the published version. (#36)
- Delete saved layouts, from the Layouts menu. (#49)

### Changed

- Sorting leaves unfinished downloads (`.crdownload`, `.opdownload`, `.part`, `.partial`, `.tmp`) on the desktop unless a rule names their extension, and always leaves hidden and system files there. (#19)
- Turn automatic sorting off after restoring, and say so. It moved the restored files away again within seconds. (#17)
- Keep restore points made by hand until they are deleted by hand. Five automatic ones are kept as before. (#20)
- Start in the display language of Windows if no settings exist and the program includes it. A saved language always wins. (#14)
- Show the names of the included sort rules in the selected language. Stored names and target folders stay the same. (#7)
- Replace a damaged settings file with the last good state and say so. The damaged file is kept. The program did not start before. (#34)
- Never touch an existing release when building a new one. The Release workflow starts by hand only and stops if the version already exists. (#29)

### Fixed

- Leave folders on the desktop that a panel shows. Sorting moved them, and the panel then pointed to nothing. (#18)
- Do not create a restore point for a sort that moves nothing. Such points pushed out useful ones. (#20)
- Create new restore points even if another program has locked an old one that should be removed. (#22)
- Keep panels loading while files are copied or moved. A large copy blocked every panel until it had finished. (#25)
- Show and watch folders on drives that appear after the start, or that were disconnected in between. (#28)
- Apply many file changes to the search index in one pass. 500 changes at once in an index of 20,000 files took about a third of the time in a test. (#30)
- Keep the clipboard when copying without a selection. (#31)
- Allow changing only the upper and lower case of a name. (#32)
- Do not start New folder, Rename or pasting copied files where there is no real folder, in pinned lists and the Recycle Bin. (#33)
- Select an icon by both lines of its name. The lowest part of the second line did not react in icon view. (#12)
- Show large folders faster. The details of every file were read a second time. (#35)
- Remove files left behind by earlier updates. The previous program and the newest update files stay. (#37)
- Ask Windows to warn before it deletes for good where no Recycle Bin exists. (#38)
- Never use folder names reserved by Windows, such as COM2, as a sort target. (#40)
- Show the view menu, small dialogs, backup questions and backup reasons in the selected language. (#46)
- Show date and time in the Backups menu instead of a number. (#47)
- Keep the search opened with Ctrl+F or by pointing at its button open while it contains text. The results disappeared before they could be clicked. Escape, Ctrl+F or a click on the title bar closes it. (#48)
- Accept the German key names Strg and Umschalt in shortcuts. (#50)

### Known issues

- A USB drive probably cannot be ejected while a panel shows it. Remove the panel or exit the program first. (#43)
- When a great many files change at once, a panel may miss some of them. Restart the program to read the folder again. (#44)
- If an icon name takes three lines, a click on the third one does not select the item. Click the icon or the upper lines. (#45)

## [2.3.100] - 2026-12-22

First release of DesktopPlus M, the edition by MadGapun, based on DesktopPlus 2.3.0 by Koala280. All differences are listed in FORK.md.

### Changed

- Show the name DesktopPlus M in the program, tray, setup and Windows apps list. File names, data folders and the setup identifier are unchanged, so settings and updates keep working in both directions. (#26)
- Open the page of this edition from Help, and translate the tray command for opening the program. (#26)
- Check and install updates only from the releases of this edition (MadGapun/OpenDesktop), so that neither project replaces the other one. (#21)
- Number releases of this edition from 100 in the last position to keep them apart from the original versions. (#21)
- Create releases as drafts. Publishing is a separate manual step. (#4)
- Add a voluntary sponsor link for DesktopPlus M to the repository and both start pages. (#9)

### Fixed

- Accept release assets under both repository names, DesktopPlus and OpenDesktop. GitHub reports download URLs under the current name after a rename, so the updater rejected every newer release. (#21)
- Always keep the restore point from before the first sort. With automatic sorting on, five new desktop files were enough to drop it, and files sorted earlier could no longer be returned to the desktop. (#2)
- Retry saving for up to a second while a backup tool or virus scanner reads the settings file. The change was lost with an error before. (#23)
- Fit the panel height with the second double-click on the resize grip in icon view. It could only correct the width by a pixel instead. (#24)
- Always show the icon named in an internet shortcut in full resolution. It was sometimes missing or blurred. (#8)

### Known issues

- With automatic sorting on, files returned to the desktop by a backup are sorted away again after a few seconds. Turn automatic sorting off before restoring. (#17)
- Sorting also moves desktop folders that a panel is showing, and the panel then points to a missing folder. Turn the rules "Folders" and "Other" off if you use such panels. (#18)

## [2.3.0] - 2026-11-16

### Added

- Add a dedicated Sort rules workspace tab with rule creation, editing, activation and deletion, an integrated guide, and a filename test that previews the matching rule without moving files.
- Add a visual rule editor with file-type categories, selectable extension chips, custom extensions, existing folder-panel and tab targets, and a live rule preview. Preserve selections across categories and rule types until Save; Cancel leaves the saved rule unchanged.
- Add direct panel visibility controls and selection actions to the overview. Manage individual tabs from the overview, panel settings and tab menus; hidden tabs retain their folders and settings and can be shown again without recreating them.

### Fixed

- Preserve an intentionally empty sorting rule list after saving and restarting instead of silently restoring the built-in rules. Validate rule names, destinations and extensions before saving.
- Keep active-tab selection, panel visibility, temporary foreground behavior and layout restoration consistent when panels or individual tabs are hidden.
- Recover incorrectly decoded Unicode labels in saved settings, backups and imported language files. Repair broken file references only when the original path is missing and the corrected path exists; preserve real filenames and backup move records.
- Read installation settings explicitly as UTF-8 to prevent new encoding damage during native migration.

## [2.2.0] - 2026-11-16

### Added

- Replace the appearance form and separate layout builder with a shared Design Studio for global and per-panel styling. Add native color and font pickers, palette templates, opacity and text-size sliders, inheritance resets, and a live preview using the actual panel renderer. A movable desktop preview shows the Windows glass effect without changing saved panels; Save and Cancel keep design drafts isolated from other preferences.

### Changed

- Rework panel details lists with roomier rows, full-width rounded selection, aligned file sizes and sortable headers. Keep every column's chosen width independent, preserve it across panel resizing, and use horizontal scrolling for overflow, following Windows list-view behavior.
- Use a controlled wheel pace of 48 logical pixels per notch across settings, the workspace list and panel views, with DPI scaling and accumulated precision input for touchpads and high-resolution wheels. Details lists retain whole-row scrolling and Ctrl+wheel retains panel zoom.

### Fixed

- Prevent column headers from blinking during hover and panel expansion by keeping row repaints out of the header's drawing area. Defer header painting during content updates until rows and columns are ready together.
- Paint complete list frames and scrollbar corners consistently on glass backgrounds, removing the discolored block between horizontal and vertical scrollbars.
- Remove blank leading rows when a scrolled result set shrinks below one page.

## [2.1.1] - 2026-11-15

### Fixed

- Remove the empty status strip at the bottom of floating panels. Keep it hidden after resizing and expanding panels, while preserving loading messages, errors and the temporary zoom indicator. Status updates no longer reveal the footer of a collapsed panel.

## [2.1.0] - 2026-11-14

### Added

- Expand the layout builder with shared theme defaults and individual panel overrides for header style/alignment, colors, fonts, rounded corners, header controls and glass. Use centered clear-line headers and frosted glass by default, with adjustable tint opacity, clear transparency and an opaque mode. Preserve theme inheritance across tab changes and unrelated panel edits.

### Changed

- Replace the workspace's standard Windows caption and duplicate sidebar branding with one themed title bar, accessible window buttons, native dragging, double-click maximize and edge resizing.

### Fixed

- Keep opaque panels fully painted during expand/collapse animations, including upward expansion and interrupted transitions. Release the temporary compositor buffer when motion completes or is cancelled, and preserve intentional glass transparency.
- Keep hidden panels hidden when temporarily bringing panels to the foreground, including when all panels are hidden.
- Hide the panel zoom percentage one second after the last zoom change.
- Apply panel colors consistently to nested controls and owned dialogs. Theme changes clear old color transitions and repaint child controls; header surfaces use the selected header color directly.
- Prevent torn or delayed settings content while scrolling the workspace by repainting the viewport and its fields together before handling further input. Preserve small mouse-wheel and touchpad movements.

## [2.0.0] - 2026-11-14

### Added

- Native automatic updates and manual update checks under General. Preserve the imported update preference, check stable GitHub releases in the background, verify native release metadata, architecture and SHA-256 checksums, and install on the next start or after manual confirmation. Save settings and the previous executable before replacement, restart automatically, and roll back if relaunch fails.

### Fixed

- Restore the pre-Rust immediate Windows logon task, including installer and uninstall support, instead of Explorer's delayed Run-key startup. Retry tray registration when the app starts before Explorer without overwriting the user's close preference.
- Keep hover-expanded panels open after a header double-click. A second double-click collapses the panel and restores hover expansion after the pointer leaves.
- Prevent hover flicker in panel icons, dashboard buttons, settings navigation and scrollbar thumbs by presenting complete buffered frames. List empty-state icons now share the native list's paint buffer instead of being erased and redrawn afterward.
- Clear the previous category's selection when switching panel-settings pages. Navigation focus outlines now follow Windows keyboard focus cues instead of remaining visible after mouse clicks.
- Replaced GDI text drawing in tabs, file lists, labels and styled controls with cached DirectWrite layouts and grayscale antialiasing. Text is rendered at its current zoom and monitor DPI; enlarged file names retain two complete lines.
- Load original application and game shortcut icons through the Windows shell at the requested physical resolution, using the target program when an installer's icon file is missing. Bounded image caches distinguish zoom sizes and discard obsolete requests.
- Made checkbox captions readable on dark backgrounds. Checkboxes, selection fields and settings navigation now show consistent hover and keyboard-focus feedback.
- Prevented a white Windows resize border from appearing over a floating panel after closing a context menu or switching to Explorer. Panel activation now preserves the custom frame; the UI smoke test checks the actual on-screen edges after opening and closing a popup.

### Changed

- Center title/tab groups on the actual panel center and cap tab widths instead of stretching them across asymmetric toolbars. Slide the complete antialiased active-tab shape, synchronize collapse fades, and retain native tab items on selection changes. Replace the compositor-flush timing heuristic with high-resolution, monitor-rate deadlines and finite eased motion; avoid rebuilding child layouts during panel animation.
- Replaced per-control animation timers with a shared compositor-paced clock that coalesces frames and sleeps at rest. Panels, tabs and switches use frame-rate-independent damped motion that preserves velocity on reversal; switch thumbs render at subpixel positions. Reused bounded drawing buffers, limited row/scrollbar repaint regions and stable panel content layouts reduce allocation, flicker and relayout during motion.
- Reworked the workspace overview with a sidebar, prominent creation cards, compact-width support and clearer typography. Added a softer dark default palette while preserving saved appearance choices.
- Unified global settings and short prompts with the panel-settings form: consistent surfaces, animated switches, native themed menus, matching scrollbars, inline validation and automatic scrolling to keyboard focus.
- Added 150 ms color transitions to buttons, tabs, settings navigation, file rows, icon tiles, switches, dropdowns, scrollbar thumbs and resize grips, plus reversible 180 ms panel expand/collapse animations, sliding selection indicators and button press feedback. Removed the additional 280 ms hover-leave delay; movement honors the Windows animation preference and stops its timers when settled. Settings persist destination bounds instead of intermediate animation frames.
- Added persistent Ctrl+mouse wheel zoom from 70 to 200%, matching dark scrollbars, and a bottom-right resize grip. Double-click fits the width to the current columns, then the height on the next double-click, matching the legacy interaction.
- Replaced the minimal panel dialog with five settings pages covering names and home folder, opening behavior, views and appearance presets, header controls, movement/collapse/hover behavior and metadata columns. Save validates the draft; Cancel preserves the existing configuration. Added fit-to-content actions and temporary hover expansion that preserves the collapsed geometry.
- Restored the compact panel layout: tabs sit in the 48px header with fine separators and a curved active-tab outline, search opens in the header, and the settings menu holds secondary actions. Narrow panels and collapsed bottom-edge panels retain their saved bounds; expanding and collapsing at the bottom keeps them on screen.
- Redesigned the Rust interface with compact draggable panel headers, dark tabs and column headers, rounded actions, DPI-aware text, roomier rows, localized empty states and real application icons. Collapsed panels now hide their content and restore at their compact height.
- The primary application and release pipeline now use Rust with a native Win32 UI. Folder/pinned/Recycle Bin panels, tabs, virtual lists, lazy thumbnails/metadata, search, sorting, layouts, recovery, tray controls and language resources run without WPF or .NET.
- Native settings are imported into a separate configuration file; legacy settings and backups remain available. See README for the native interface's current scope and differences from WPF.
- Empty folder and file-list panels now show a subtle background, a folder or photo icon, and a localized hint in the style of the Recycle Bin. The empty view appears after folder loading and ignores parent navigation.

### Removed

- Removed the former C#/WPF application, .NET projects and tests, MSBuild bridge, legacy benchmark and archived WPF guide. The repository and release pipeline now contain only the Rust implementation; existing settings and restore archives can still be imported. Full GUI suites are available only through an explicit manual CI request.
- Removed the item counter from floating panel footers, including after zoom changes.
- Removed the Mobile Companion feature, including its settings tab, phone web app, local HTTPS server, pairing, and related dependencies. Panel operations continue to use the Windows Recycle Bin independently.

## [1.6.13] - 2026-10-22

### Fixed

- Keep the start-in-tray preference when opening the main window after asynchronous update preparation. Includes the startup and backup responsiveness fixes from v1.6.12; startup tests cover both visible and explicitly hidden windows.

## [1.6.12] - 2026-10-22

### Fixed

- Startup and backup history refresh now load and prune archives on background workers, keeping the window responsive while large legacy backups are removed. Unavailable backup folders show an error without stopping startup.
- Update preparation, safety backups, and manual archive deletion no longer perform large file operations on the UI thread. Pending updates are processed asynchronously before the main window opens.
- Backup refresh ignores outdated results, restores controls after failures, and preserves pending auto-sort work across backup operations.
- Archived XAML source snapshots are excluded from the main build. Startup regression tests exercise the window with blocked backup I/O and failed history reads.

## [1.6.11] - 2026-10-21

### Changed

- All backup types now save settings, custom languages and file position references without copying program files or user file contents. A shared limit keeps five archives in total; backups can be deleted directly beside the list, and abandoned staging copies from older versions are cleaned in the background.
- Reference restores identify existing files and folders after renames, preserve occupied destinations, and report missing, inaccessible or ambiguous items while continuing with other items and settings. Each backup is independent of the other archives.

## [1.6.10] - 2026-10-03

### Fixed

- Search now filters and checks indexed results in the background and updates only changed items. Unchanged matches stay visible and selected instead of being removed and rebuilt on every index notification.
- Index notifications are coalesced during an active search without cancelling it. Rapid search edits discard stale results, and deleted or renamed matches update correctly.

## [1.6.9] - 2026-10-03

### Changed

- The Recycle Bin now has a localized visibility toggle in the Panels header and no longer appears in the panel overview or its count. Its empty view shows a trash icon and a matching drag-and-drop hint.
- The Backups page stays fixed while its list scrolls within the available window height. Panel resize grip lines sit farther inside the rounded corner.

### Fixed

- Folder search now prepares all configured folders, including inactive tabs, before searching. A single throttled background queue reuses saved indexes, starts recursive checks after five seconds, and continues when the search is cleared. Cached results have no artificial delay; initial builds publish partial results with a localized status. Name changes and new subfolders update the index incrementally, writes are coalesced at 30-second intervals, and complete large indexes remain searchable from disk within the RAM budget.

## [1.6.8] - 2026-10-02

### Fixed

- Panel close and collapse clicks now take priority over hover animations. Automatic focus changes preserve panel order, and covered panels no longer react to hover based only on their screen bounds.

## [1.6.7] - 2026-10-01

### Fixed

- Auto-sort now detects duplicate Windows and Internet shortcuts by their launch behavior, repairs numbered duplicates from previous sorts, and retains extra links separately with reversible move history. Different arguments, working directories, and window styles remain distinct.
- Moving Windows shortcuts now preserves their configured working directory.
- Folder-loading batches skip paths already present in the panel.

## [1.6.6] - 2026-10-01

### Added

- Interactive uninstalls offer to restore an available backup before removing DesktopPlus, with backup selection and a safety backup. Recovery preserves installer files, does not restart the app, and retains backup archives.

## [1.6.5] - 2026-10-01

### Fixed

- Auto-sort now plans, backs up, and moves desktop items in the background, keeping the settings window responsive and processing items arriving during a sort in a subsequent pass.

### Changed

- Auto-sort restore points now store only settings and move history, avoiding copies of desktop contents and the existing sort storage. Restore moves surviving items back without overwriting new desktop items; deleted files require a separate full backup.

## [1.6.4] - 2026-08-20

### Fixed

- Deleting many files or emptying the recycle bin no longer disables or stalls the panel while shell operations are running.
- Recycle-bin and folder refreshes are now coalesced and applied in responsive batches after bulk deletes, preventing watcher storms, stale items, and long dispatcher blocks.
- Emptying the recycle bin no longer opens a second hidden Windows confirmation dialog.

## [1.6.3] - 2026-08-11

### Fixed

- Restoring files and folders from the DesktopPlus recycle-bin panel through drag-and-drop or the clipboard now preserves their original names instead of exposing Windows' internal `$R...` names.

## [1.6.2] - 2026-07-26

### Fixed

- Folder panels now load their visible contents independently of background index startup, preventing Downloads, Development, and other restored folders from appearing empty.
- Empty search-index snapshots now fall back to a direct folder listing.

## [1.6.1] - 2026-07-25

### Changed

- The temporary foreground shortcut now sends panels back immediately when the keys are released.

## [1.6.0] - 2026-07-23

### Added

- A dedicated Backups tab now lists restore points with their type, reason, contents, date, and size, and supports creating, restoring, deleting, refreshing, and opening the backup folder.
- DesktopPlus now creates automatic restore points before auto-sort, updates, layout application, panel or layout deletion, auto-sort rule resets, and backup restoration.
- Auto-sort restore points preserve the exact affected desktop files and folders so they can be returned to their original locations.
- Added unit-test coverage for the bounded folder-list cache and backup metadata display.

### Changed

- Panel folder listings now warm up in parallel after the UI is ready, so collapsed panels and unopened folder tabs can show large directories much faster on first use.
- Folder-list and recursive search caches now use bounded concurrency and explicit memory budgets to avoid excessive RAM growth with very large directory trees.
- File-system watcher events now update folder listings, visible panel items, and completed search indices incrementally for create, delete, change, and rename operations instead of reloading the whole panel.
- Update backups and user-created backups now share one backward-compatible restore format and management interface.

### Removed

- Removed the standalone restore-backup button and its separate dialog from General settings.

## [1.5.3] - 2026-07-22

### Fixed

- Panels remain visible when using Windows+D to show the desktop instead of being minimized with regular application windows.

## [1.5.2] - 2026-07-22

### Fixed

- Dragging between panels no longer removes a source item before the destination has confirmed a filesystem transfer.
- Dropping onto a list panel now adds a reference without incorrectly treating the operation as a filesystem move.

## [1.5.1] - 2026-07-22

### Fixed

- Items in a panel can now be opened normally while the foreground shortcut uses `Alt` (for example `Alt + G`); the shortcut modifier is no longer interpreted as an additive-selection click.

## [1.5.0] - 2026-07-19

### Added

- Mobile Companion: securely pair a phone through a QR code to browse panels, navigate folders, and perform supported file operations over the local network.
- Configurable global panel shortcuts, including conflict notifications and an optional priority mode for shortcuts claimed by another application.
- Automated unit-test coverage for the Companion security, network, file-service, and QR-code components.

### Fixed

- The temporary foreground shortcut now leaves visible panels available briefly after releasing the keys so items can be opened normally.
- The foreground shortcut no longer briefly reveals and then re-hides deliberately hidden panels.

## [1.4.2] - 2026-04-09

### Fixed

- Folder-tab search indices now warm up asynchronously after startup so tab switches and search respond immediately more often instead of paying the first-use indexing cost.

## [1.4.1] - 2026-03-15

### Fixed

- Layout global panel settings now persist the recycle-bin empty button default correctly instead of resetting it to disabled on save/restart.

## [1.4.0] - 2026-03-13

### Added

- Panel settings and layout defaults now include collapse behavior, settings button visibility, close button visibility, search expansion behavior, and header alignment controls.
- Saved panels and layouts now persist the new header/search controls so cloned panels and restored layouts keep the same behavior.

### Changed

- Panel headers now use a reworked layout that better coordinates tabs, back navigation, adaptive search, and header alignment.
- New panel and layout defaults now use the updated header/search behavior set introduced with the new panel controls.

### Fixed

- Compact search expansion no longer leaves empty tab/title spacing in narrow multi-tab headers.
- Header cutout and active tab rendering now stay in sync more reliably while tabs resize and header states change.
- Layout restore and panel duplication now carry forward the extended panel behavior settings consistently.

## [1.3.0] - 2026-03-11

### Added

- Explorer detail view columns can now include folder-specific metadata discovered from Windows Explorer and keep those custom selections in the column picker.
- Folder panels now support configurable parent navigation modes, including a header back button, a parent-folder item, or disabling parent navigation entirely.

### Changed

- Panel search adapts to narrow headers by switching to a compact search button instead of forcing an inline search field.
- Desktop auto-sort now reuses matching folder-backed targets more reliably and can promote legacy list targets to folder targets when the destination already exists.
- `Start with Windows` now prefers a per-user scheduled task (`DesktopPlus Startup`) and falls back to the `Run` registry key only when Task Scheduler registration is unavailable.

### Fixed

- Explorer metadata caches now refresh correctly after drag/drop, file operations, and folder watcher updates so detail values stay in sync.
- Recycle bin panel defaults now keep the empty button disabled unless it is explicitly enabled in panel or layout settings.

## [1.2.0] - 2026-03-07

### Added

- Configurable detail-view metadata columns with a dedicated column picker dialog.
- Dedicated recycle bin panel support and update backups with an in-app backup restore dialog.

### Changed

- Panel overview now lists tabs individually and hide/show actions operate on tabs instead of hiding entire multi-tab panels.
- Folder panels reopen at their configured default folder after app restart instead of the last navigated location.

### Fixed

- Reduced duplicate panel entries after detaching tabs or restoring hidden panels.
- Preserved panel contents when hiding and re-showing tabs or panels.
- Restored rename behavior for tab-backed panels in panel settings and the panel overview.

## [1.1.0] - 2026-03-05

### Changed

- Automatic background update checks now run once per app start/enable cycle after a 10-minute delay instead of running repeatedly.

## [1.0.35] - 2026-03-05

### Changed

- Automatic background update checks now run every 60 seconds while auto-updates are enabled.

## [1.0.34] - 2026-03-05

### Changed

- Automatic background update checks now run every 90 seconds while auto-updates are enabled.

### Fixed

- Prevented false panel `IsHidden=true` persistence during intentional shutdown/update install when WPF reports transient panel invisibility.
- Manual "Install now" update flow now shuts down immediately after installer launch (no blocking dialog race), preventing panels from being saved as hidden during install handoff.

## [1.0.32] - 2026-03-05

### Fixed

- Startup-hide mode now keeps the main window in normal state and hidden, preventing it from reappearing at the bottom edge after update relaunch.
- Opening the main window from tray now re-centers it if its saved bounds are outside the visible work area.

## [1.0.31] - 2026-03-05

### Changed

- Automatic background update checks now run every 60 seconds while auto-updates are enabled.

## [1.0.30] - 2026-03-05

### Fixed

- Pending automatic updates are now applied only during app startup (before normal window initialization), not when opening the main window from tray.
- Prevented panel visibility state corruption during exit/update shutdown by skipping panel hide/save writes while the app is intentionally exiting.

## [1.0.29] - 2026-03-05

### Changed

- Automatic background update checks now run every 90 seconds while auto-updates are enabled (test release).

## [1.0.28] - 2026-03-05

### Changed

- Automatic background update checks now run continuously every 1 minute while auto-updates are enabled.

### Fixed

- Added single-instance startup protection to prevent duplicate DesktopPlus tray instances.
- Improved startup panel restoration reliability after update relaunches by adding a guarded restore fallback path.

## [1.0.27] - 2026-03-05

### Changed

- Automatic background update checks are now scheduled once per app start/enable cycle, executed after a 10-minute delay instead of running repeatedly.

### Fixed

- Prevented duplicate entries in the panel overview after hiding and re-showing an empty panel.

## [1.0.26] - 2026-03-05

### Changed

- Temporary local test build used a 10-second automatic background update check interval.

## [1.0.25] - 2026-03-05

### Changed

- Restored automatic background update checks to a 10-minute interval after local short-cycle validation.
- Startup launches (`--startup`) now keep the main window hidden/minimized consistently while panels continue loading.

### Fixed

- Post-update relaunch now waits for the source DesktopPlus process to exit before starting the new process, preventing duplicate app windows after update.

## [1.0.23] - 2026-03-05

### Changed

- Restored the automatic background update check interval to 10 minutes after the local 10-second test release.

## [1.0.22] - 2026-03-05

### Changed

- Switched automatic background update checks to a 10-second interval for short-cycle testing.

### Fixed

- Post-update relaunch now starts DesktopPlus with `--startup`, so the main window launches minimized/hidden as expected.
- Removed silent installer `/CLOSEAPPLICATIONS` usage in the app-driven update flow to avoid panel windows being persisted as hidden during update shutdown.

## [1.0.21] - 2026-03-04

### Changed

- Restored the automatic background update check interval to 10 minutes (after temporary short-interval test mode).

## [1.0.20] - 2026-03-04

### Changed

- Layout default behavior synchronization now also updates matching tab-level behavior settings (saved and open panels) instead of only panel-level values.
- Automatic background update checks now run continuously at a short fixed interval for testing purposes.
- Start-with-Windows registration from development builds now prefers the installed DesktopPlus executable path, preventing accidental autostart links to the dev binary.

### Added

- Added tray notification text when an automatic update installer has finished downloading and is ready for installation.

## [1.0.19] - 2026-03-04

### Changed

- Reworked layout-level global panel settings to match the single-panel settings structure much more closely.
- Added layout defaults for parent navigation item visibility, single/double-click open behavior, view mode, metadata visibility toggles, and metadata order.
- Layout global settings now apply these defaults consistently to saved and currently open panels while preserving explicitly customized panel values.

### Fixed

- Improved photo view row sizing to use the actual viewport width as the primary layout width reference.
- Adjusted photo collage row behavior for very wide single images so they can occupy a row cleanly without breaking packing.

## [1.0.18] - 2026-03-04

### Changed

- Pending automatic updates are now applied during app startup before the main window is created.
- Startup now defers normal app initialization until a pending silent installer run has been started.

### Fixed

- Automatic installation of already-downloaded updates no longer depends on opening the main window.
- Stale pending-update metadata and orphaned downloaded installers are cleaned up when the pending version is no longer newer than the installed version.

## [1.0.17] - 2026-03-04

### Changed

- Replaced the manual update `Yes/No/Cancel` message box with a custom, styled update action dialog.
- The update dialog now uses self-explanatory action buttons: open release page, install now, or later.

### Added

- Added new localized labels for the update action dialog in built-in `de`, `en`, and `lv` languages.

## [1.0.16] - 2026-03-04

### Changed

- Automatic background update checks now retry at fixed startup offsets: +30 seconds, +1 minute, and +3 minutes.
- Removed eager global file-search index warmup during app startup and switched search to on-demand folder enumeration.

### Fixed

- Improved automatic update reliability after Windows restarts by retrying when the first startup-time network check fails.
- Reduced memory usage in photo-heavy folders by capping preview decode size and enforcing byte budgets for icon/photo caches.

## [1.0.15] - 2026-03-04

### Changed

- Manual "Check for updates" prompt now offers three actions: open release page, install update silently now, or abort.
- Added visible manual update progress text in the main window while downloading/installing from the interactive update flow.

### Fixed

- Restoring the main window via tray icon double-click now consistently returns the app in normal (not minimized) state.
- Added full Latvian coverage for the new interactive update prompts and status texts.
- Corrected Latvian built-in UI strings to use proper diacritics.

## [1.0.14] - 2026-03-04

### Added

- Added built-in Latvian (`lv`) UI language.
- Added custom language import from common JSON formats (flat key/value, nested translation dictionaries, and i18next-style resources).
- Added theme-aware color presets in the color picker plus screen eyedropper support.

### Changed

- Color picker popup now stays inside the MainWindow bounds, including fullscreen/maximized usage.
- Optimized panel zoom (`Ctrl + Mouse Wheel`) by batching wheel events before applying layout updates.
- Default app-state language for fresh settings remains English (`en`).

### Fixed

- Automatically relaunch the app after a silently installed automatic update completes.
- Reduced panel refresh flicker during active downloads by ignoring transient temporary download files in folder watchers.
- Improved photo collage row sizing to better use available width and reserve measured scrollbar width.

## [1.0.13] - 2026-03-04

### Changed

- Set English (`en`) as the default UI language for fresh/default settings.
- Built-in Auto-Sort target panel names now re-localize when the app language changes.

### Fixed

- Preserved user-defined Auto-Sort target panel names during language switches.
- Renamed existing built-in Auto-Sort panels/tabs on language switch only when they still used localized default names.
- Reworked photo collage row packing to reduce empty gaps, use width more consistently, and reserve scrollbar space to avoid overlap.
- Prevented non-photo placeholders and initial tile-to-collage flicker in photo mode.
- Updated progressive photo loading to re-apply collage sizing while items stream in.

## [1.0.12] - 2026-03-04

### Fixed

- Fixed photo collage layout gaps in photo view by keeping item-container spacing chrome-free so justified rows fill consistently.
- Fixed corrupted parent-navigation back symbol rendering in panel lists.

### Changed

- Updated update toggle wording to reflect actual behavior: automatic installation instead of only checking.

## [1.0.11] - 2026-03-03

### Changed

- Installer default target directory now uses `%ProgramFiles%\DesktopPlus` instead of `%LOCALAPPDATA%\Programs\DesktopPlus`.
- Installer now requests administrator rights so installations into `Program Files` succeed reliably.

## [1.0.10] - 2026-03-03

### Changed

- Panel-to-panel drag and drop now always uses move semantics for internal DesktopPlus transfers.
- Removing entries from a panel no longer prompts for confirmation when the action is panel-only.

### Fixed

- Fixed inconsistent copy/move behavior when dragging files from one panel into another panel.
- Fixed unnecessary confirmation prompts for "Remove from panel" actions from keyboard/context menu flows.
- Fixed sporadically broken `.lnk` shortcuts after file transfers by preserving and normalizing shortcut targets during move/copy operations.

## [1.0.9] - 2026-03-02

### Added

- Added live folder synchronization for folder panels via filesystem watchers, including automatic refresh on create/delete/rename/metadata changes.
- Added recovery handling for bound folder path changes so panels react when the target folder is renamed, recreated, or temporarily removed.

### Changed

- Improved drag and drop behavior in folder panels to default to move in the expected Windows-style scenarios.
- Improved panel creation flow from panel settings to place new panels adjacent instead of overlapping.
- Improved panel hover feedback on file/folder items with higher-contrast hover background and outline.
- Improved folder loading performance for very large directories with lightweight rendering mode and icon cache reuse.
- Limited image preview/dimension caches to prevent excessive memory growth in photo-heavy folders.

### Fixed

- Fixed panel refresh reliability when external file operations changed panel-bound folders (including stale entries after folder delete).
- Fixed folder-load cancellation path to avoid debugger-breaking cancellation exceptions during normal refresh/cancel cycles.
- Fixed subtle visual size jitter during panel collapse/expand transitions by stabilizing content/header state handling.

## [1.0.8] - 2026-03-01

### Fixed

- Stabilized drag source selection in panels so dragging starts from the clicked item and no longer pulls the wrong entry.
- Remapped panel paths after Desktop Auto-Sort moves files, preventing stale list entries/icons and wrong drag-out behavior.
- Expanded desktop source coverage for Auto-Sort to include public desktop items and improved shortcut handling.

## [1.0.6] - 2026-03-01

### Fixed

- Installer now restores Windows autostart based on `%APPDATA%\DesktopPlus_Settings.json` (`StartWithWindows`) so upgrades recover the setting even if the `Run` key was already missing.
- Installer clears stale `StartupApproved` disable state when it re-registers autostart during upgrade.

## [1.0.5] - 2026-03-01

### Fixed

- Preserved the existing Windows autostart setting during installer upgrades by restoring the `Run` entry after reinstall.

## [1.0.4] - 2026-03-01

### Fixed

- Improved "Start with Windows" reliability by creating the `Run` registry key if needed and handling `%ENV%` paths in startup validation.
- Cleared stale `StartupApproved` state when toggling startup in-app so Windows does not keep the app blocked after re-enabling.

### Added

- Initial open-source project metadata and GitHub workflows.
- Release preflight script (`scripts/release-preflight.ps1`) for build and repository checks.
- Release build manifest (`artifacts/release-manifest.json`) and SHA256 checksum output (`artifacts/SHA256SUMS.txt`).

### Changed

- Hardened release build script (`scripts/build-release.ps1`) with SemVer validation and publish version metadata.
- Extended release workflow to publish checksums and manifest alongside installer/portable artifacts.
- Updated deployment and readme documentation with end-to-end release runbook.
