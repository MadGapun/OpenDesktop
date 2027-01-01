# Differences from the original

[Deutsche Fassung](FORK.md)

DesktopPlus was made by [Koala280](https://github.com/Koala280/OpenDesktop) and is under the MIT license. This file lists everything that is different in this fork.

**Based on:** DesktopPlus 2.3.0, commit `eb56632`

## What is different?

| Since | Area | What | Why | Meant for the original? |
|---|---|---|---|---|
| 2.3.100 | Name | The visible name of this edition is “DesktopPlus M”. File names and storage locations are still called DesktopPlus | You see at once which edition is running, and settings and updates keep working | no, only here |
| 2.3.100 | Restoring | The state from before the very first sorting is always kept | The original keeps only five states. After a few runs, there is no way back for the files that were sorted first | yes, `fix/keep-first-sort-backup` |
| 2.3.100 | Panel size | The second double-click on the corner always fits the height | In the icon view of the original, it sometimes only corrects the width by one pixel | yes, without a branch yet |
| 2.3.100 | Saving | If another program briefly uses the settings file, saving is repeated for up to one second | The original gives up at once, shows an error, and the last change is not saved | yes, without a branch yet |
| 2.3.100 | Icons | Internet shortcuts (`.url`) always show the icon that is set in them | In the original, it is sometimes missing or blurred. Proven by a test, also with the original | yes, without a branch yet |
| 2.3.100 | Updates | Downloads are also accepted under the name OpenDesktop | GitHub has used this name since the project was renamed, and the original refuses them | yes, `fix/updater-after-rename` |
| 2.3.100 | Updates | New versions only come from `MadGapun/OpenDesktop` | Otherwise one edition could overwrite the other | no, only here |
| 2.3.100 | Version number | The last part begins at 100 | You see at once which edition is running | no, only here |
| 2.3.100 | Sponsoring | Sponsor button and coffee link for DesktopPlus M | Voluntary support, it does not go to the creator of the original | no, only here |
| 2.3.100 | Publishing | Versions are created as drafts and released by hand | Look first, then publish | no, only here |
| 2.3.100 | Start page and documentation | Start page for beginners (EN, DE) with pictures, technical details in `docs/TECHNICAL.md` | First see what the program does | still open |
| 2.3.100 | Wiki | Guide for beginners in German and English. The pages are in `docs/wiki` and are published with `wiki.yml`. Every function has a guide with pictures from `docs/images/guide` | Step by step, in the language of the program | still open |
| 2.3.100 | Checks | Workflows `verify.yml` and `screenshots.yml`, with `scripts/test-lifecycle.ps1`, `scripts/make-screenshots.ps1` and `scripts/make-guide-screenshots.ps1` | Test real use on disposable computers at GitHub | still open |
| 2.3.100 | Help | “Help” opens the page of this edition, and the German menu beside the clock says “DesktopPlus M öffnen” | Questions about this edition should not reach the original | no, only here |
| 2.3.101 | Sorting | Folders that are shown in a panel are not moved | The panel pointed to nothing afterwards | yes, without a branch yet |
| 2.3.101 | Sorting | Unfinished downloads, hidden files and system files stay on the desktop | Downloads were moved while they were still running | yes, without a branch yet |
| 2.3.101 | Restoring | Automatic sorting is off after restoring, and a message says so | It tidied the restored files away again after seconds | yes, without a branch yet |
| 2.3.101 | Restoring | Backups that you created yourself stay until you delete them. Sorting without any effect creates none, and a locked old one does not prevent a new one | Important states were pushed out or missing | yes, without a branch yet |
| 2.3.101 | Copying | Copying and moving run beside the display | A large copy stopped all panels | yes, without a branch yet |
| 2.3.101 | Drives | Folders on drives that appear later are shown and watched | The panel stayed empty or out of date | yes, without a branch yet |
| 2.3.101 | Search | Many changes are taken over in one pass | Before, each single one searched the whole folder | yes, without a branch yet |
| 2.3.101 | File commands | Copying without a selection leaves the clipboard alone, a name can be changed in upper and lower case only, and commands without a real folder are disabled | Small errors, proven by tests | yes, without a branch yet |
| 2.3.101 | Language | The first start uses the language of Windows if the program includes it | The original always starts in English | yes, without a branch yet |
| 2.3.101 | Sorting | The names of the included rules follow the language. Target folders stay the same | They were always English | yes, without a branch yet |
| 2.3.101 | Settings | A damaged settings file is replaced by the last good state, with a message | The program did not start any more | yes, without a branch yet |
| 2.3.101 | Introduction | Without panels, the program leads to the first panel in three steps. You can skip it, and “General” shows it again | New users were left with an empty overview | yes, without a branch yet |
| 2.3.101 | Assistant | Explains 15 topics, asks fixed questions and sets everything up after a summary. Without AI, without the internet | Many functions could only be found by trying | yes, without a branch yet |
| 2.3.101 | Icon view | Both lines of a name can be clicked completely | The lower edge of the second line did not react | yes, without a branch yet |
| 2.3.101 | Large folders | Details of files are read together with the folder | The original opens every file once more | yes, without a branch yet |
| 2.3.101 | Updates | Leftovers of old updates are removed, the previous program stays | They piled up | yes, without a branch yet |
| 2.3.101 | File commands | Warning before deleting for good without the Recycle Bin, and no folder names that Windows reserves | Precaution | yes, without a branch yet |
| 2.3.101 | Search | A search with text stays open until you close it | The results disappeared on the way to them | yes, without a branch yet |
| 2.3.101 | Use | Missing translations, date and time of backups, deleting layouts, and the German key names “Strg” and “Umschalt” in shortcuts | Found while writing the guides | yes, without a branch yet |
| 2.3.102 | Sorting | Automatic sorting waits until a new item has not changed for 30 seconds | It disappeared while you were still typing the name | yes, without a branch yet |
| 2.3.102 | Exit | The setup ends a running program. Settings are saved before signing out and shutting down | The setup stopped, because the program only hid itself | yes, without a branch yet |
| 2.3.102 | Drives | Windows may remove a drive that is shown in a panel. If change messages get lost, the folder is read again | The open panel held on to the drive | yes, without a branch yet |
| 2.3.102 | Icon view | Names have two lines at most | A third line could not be clicked | yes, without a branch yet |
| 2.3.102 | Sorting | You can choose where sorted files are stored | OneDrive does not back up the fixed folder | yes, without a branch yet |
| 2.3.102 | Screens | Panels have their own places for each arrangement of monitors | They were somewhere else after undocking and docking | yes, without a branch yet |
| 2.3.102 | Backups | The reasons in the list of backups are translated | They stayed English | yes, without a branch yet |
| 2.3.102 | Updates | Under “General”, you can install another published or saved version. The running one is saved before every change, and the last three are kept | Going back was only possible by hand | yes, without a branch yet |
| 2.3.102 | Updates | If a new version ends with an error at its first start, the previous one and its settings return | The original only notices if the file cannot be started at all | yes, without a branch yet |
| 2.3.102 | Use | The main window opens to suit the scaling and never larger than the free screen | On small screens, its lower edge was below the taskbar | yes, without a branch yet |
| 2.3.102 | Appearance | Texts stay readable when you change from glass to solid, and scroll bars suit light colors | The file names disappeared on light panels | yes, without a branch yet |
| 2.3.102 | Help and about | A page with the guide (also with F1), version, publisher, original, license and support | The program did not say anywhere who made it | only in part, links and names belong to this edition |
| 2.3.102 | Reporting problems | Opens a prepared form at GitHub, only with the version of the program and of Windows. Reports go to this edition | There was no way to do this from the program | only in part, links belong to this edition |
| 2.3.103 | Use | Suggested names for new lists, folders, layouts and Recycle Bin panels are translated | They were always English | yes, without a branch yet |
| 2.3.103 | Desktop | What you drag from the desktop into a panel disappears from the desktop and returns when you remove it. With `Ctrl` it stays as in the original | The original only copies or refers to it, and the desktop does not get emptier | yes, without a branch yet |
| 2.3.103 | Pinned lists | An item that is renamed stays in the list | It disappeared from the list | yes, without a branch yet |
| 2.3.103 | Panels | Shortcuts are shown without `.lnk` and `.url`, as on the desktop. Renaming keeps the extension | “Editor” became “Editor.lnk” | yes, without a branch yet |
| 2.3.103 | Appearance | Every panel can have its own background picture: a section, stretched or tiled, with a slider to tone it down. Older versions keep the setting and show the color | Tell panels apart at a glance | yes, without a branch yet |
| 2.3.104 | Assistant | New topic “Tidy up desktop icons”: suggests how to group the icons in panels such as “Programs” and “Games” | This was only possible by dragging, and the assistant did not explain it | yes, without a branch yet |
| 2.3.104 | Desktop | Windows asks for permission only once for several icons of all users | It asked for each one | yes, without a branch yet |
| 2.3.105 | Sorting | Panels and folders of the included rules have names in the selected language. Names that are already in use stay | In German, panels such as “Images” were created | yes, without a branch yet |
| 2.3.106 | Appearance | Choosing a palette, a design preset or another panel with the mouse no longer ends the program | The program sometimes closed without a message | yes, `fix/design-studio-choices` |
| 2.3.106 | Appearance | Lists stay open at the first click | They closed at once and needed a second click | yes, `fix/design-studio-choices` |
| 2.3.107 | Panels | A collapsed panel with “Expand on mouse hover” also opens when you drag something over it from the desktop or another program | It stayed closed, and the icon landed beside it | yes, without a branch yet |
| 2.3.107 | Panels | The first double-click on the title closes a panel that was already open when “Expand on mouse hover” was switched on | The first double-click had no effect | yes, without a branch yet |
| 2.3.107 | Panels | “Fit height to contents” shows all rows in the list view | The panel was not high enough | yes, without a branch yet |
| 2.3.107 | Panels | A folder that cannot be reached is reported in the selected language | The panel claimed that the folder was empty | yes, without a branch yet |
| 2.3.107 | Panels | New panels are drawn at once, and “Loading…” is translated | They stayed black for a moment after sorting | yes, without a branch yet |
| 2.3.107 | Appearance | Without the transparency effects of Windows, frosted glass keeps its color, and the page “Glass” explains it | It turned black or gray | yes, without a branch yet |
| 2.3.107 | Appearance | After a choice, the fields only appear when all of them are in place | For a moment you saw a half-finished form | yes, without a branch yet |
| 2.3.107 | Keyboard shortcuts | The keys have the names of the selected language, and they are saved as in the original | In German, it said “Ctrl” | yes, without a branch yet |
| 2.3.107 | Sorting | “Test a filename” has the button “Test” and an example in the selected language. In German, backups made before it are called “Vor dem Sortieren” | The button was called “Save”, the example was English, and the backup was called “Vor Auto-Sort” | yes, without a branch yet |
| 2.3.108 | Saving | Settings are saved beside the display | A busy disk stopped all windows, up to 6.5 seconds were measured | yes, without a branch yet |
| 2.3.110 | Panels | “Arrange panels” lines up all panels in an adjustable grid and keeps it if you like | Each panel had to be collapsed, resized and moved on its own | yes, without a branch yet |
| 2.3.110 | Panels | A dragged panel snaps to the edge of the screen and to other panels, with Alt it stays free | Panels could only be placed side by side by eye | yes, without a branch yet |
| 2.3.110 | Panels | Panels that are snapped below each other move down when you open the upper one with a click, and return when you collapse it. This can be switched off for each panel | The open panel covered the ones below | yes, without a branch yet |
| 2.3.110 | Panels | A panel is in front of the others as soon as it opens | It was behind a neighbor until you clicked it | yes, without a branch yet |
| 2.3.110 | Panels | With “Expand on mouse hover”, a click on the title keeps the panel open and in front, the next one closes it. Another panel takes its place, with Ctrl both stay open. A double-click on the empty desktop closes all of them, and they are closed after a restart | On the way across the desktop, other panels covered the one you were working with, and closing it needed a double-click | yes, without a branch yet |
| 2.3.110 | Panels | A panel that moves up when it opens at the bottom edge returns to its place when you collapse it | It stayed where it was at the bottom edge | yes, without a branch yet |
| 2.3.110 | Languages | “Export language file” writes all texts into a file that you can translate and import again, including the assistant | Your own languages could only translate a small part of the texts, and there was no template | yes, without a branch yet |
| 2.3.110 | Languages | Error messages are translated | Many appeared only in English | yes, without a branch yet |
| 2.3.111 | Layouts | `Ctrl + Alt + L` switches to the next layout, and each layout can have its own keys | You had to open the program to switch | yes, without a branch yet |
| 2.3.111 | Layouts | Shortcuts for layouts on the desktop, also while the program is not running. Sorting leaves them where they are | Switch with a double-click | yes, without a branch yet |
| 2.3.111 | Layouts | When you switch, the layout that you leave keeps its changes, its items from the desktop and its places for each arrangement of monitors | Changes got lost, and the items landed on the desktop again | yes, without a branch yet |
| 2.3.112 | Panels | Panels arranged in the grid also move down when you open the upper one with a click, and return to their places afterwards | In the grid, the open panel covered the ones below | yes, without a branch yet |
| 2.3.113 | Panels | A short press of `Ctrl + Alt + F` leaves the panels in front of all windows until you press again or click another window. The command is also in the menu beside the clock | You had to hold the keys all the time | yes, without a branch yet |
| 2.3.113 | Keyboard shortcuts | Below each field, you read what the keys do | You had to look it up in the guide | yes, without a branch yet |
| 2.3.114 | Help | “Open guide” and F1 open the matching page of the English wiki for every language except German | They opened the README, the wiki was only German | only in part, links belong to this edition |

Everything else works as in the original.

## For the original

This file tells what was changed here. Koala280 may take over whatever fits and does not have to take anything. Three corrections are ready on their own, each based on the original and with its own test:

| Branch | What | Look at it |
|---|---|---|
| `fix/updater-after-rename` | The updater also accepts downloads under the name OpenDesktop | [Change](https://github.com/MadGapun/OpenDesktop/compare/master...fix/updater-after-rename) |
| `fix/keep-first-sort-backup` | The state from before the first sorting is never deleted | [Change](https://github.com/MadGapun/OpenDesktop/compare/master...fix/keep-first-sort-backup) |
| `fix/design-studio-choices` | The design studio no longer ends the program, and lists stay open at the first click | [Change](https://github.com/MadGapun/OpenDesktop/compare/master...fix/design-studio-choices) |

## Good to know

- Both editions use **the same settings** (`%APPDATA%\DesktopPlus`) and do not run at the same time. You can switch in both directions as long as the format of the settings does not change.
- The installer has the same identifier as the original and replaces an existing installation. The ZIP version replaces nothing.
- The files are not signed. Windows may show a warning at the first start.

## Branches

- `master`: unchanged copy of the original
- `madgapun`: this fork
- `fix/...`: single corrections for the original, always based on it
