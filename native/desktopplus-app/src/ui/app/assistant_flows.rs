//! Fixed question flows for setting up the program. Nothing changes before the
//! summary is confirmed. A new flow needs an entry in `Flow`, its questions in
//! `questions` and its effect in `apply`.
use super::*;
use crate::model::{GlassMode, SortRule};
use assistant::{Action, Choice, Page};
use std::{cell::RefCell, rc::Rc};

mod desktop;

#[cfg(test)]
#[path = "assistant_flows_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Flow {
    Setup,
    Desktop,
    NewPanel,
    Panel,
    AddTab,
    Arrange,
    Visibility,
    Remove,
    Look,
    Tidy,
    Rule,
    Files,
    Backup,
    Layout,
    Shortcuts,
    Start,
    Language,
    Help,
}
struct Entry {
    flow: Flow,
    id: &'static str,
    title: &'static str,
    hint: &'static str,
    icon: &'static str,
}
#[rustfmt::skip]
const FLOWS: &[Entry] = &[
    Entry { flow: Flow::Setup, id: "setup", title: "Set up everything", hint: "Five questions and you are done", icon: "\u{e77b}" },
    Entry { flow: Flow::Desktop, id: "desktop", title: "Tidy up desktop icons", hint: "Group shortcuts in panels", icon: "\u{e8cb}" },
    Entry { flow: Flow::NewPanel, id: "new-panel", title: "Create a new panel", hint: "Folder, list or Recycle Bin", icon: "\u{e710}" },
    Entry { flow: Flow::Panel, id: "panel", title: "Adjust a panel", hint: "View, opening, folding, position", icon: "\u{e713}" },
    Entry { flow: Flow::Arrange, id: "arrange", title: "Arrange panels in a grid", hint: "Same width, small gaps", icon: "\u{e80a}" },
    Entry { flow: Flow::AddTab, id: "tab", title: "Add a folder as a tab", hint: "Several folders in one panel", icon: "\u{e8a9}" },
    Entry { flow: Flow::Files, id: "files", title: "Work with files in a panel", hint: "Open, search, copy, delete", icon: "\u{e8a5}" },
    Entry { flow: Flow::Look, id: "look", title: "Change the look", hint: "Colors, glass and text size", icon: "\u{e790}" },
    Entry { flow: Flow::Tidy, id: "tidy", title: "Sort files from the desktop", hint: "By kind, once or always", icon: "\u{e8b1}" },
    Entry { flow: Flow::Rule, id: "rule", title: "Create a sort rule", hint: "Which files belong where", icon: "\u{e71c}" },
    Entry { flow: Flow::Visibility, id: "visibility", title: "Show and hide panels", hint: "Choose what you see", icon: "\u{e890}" },
    Entry { flow: Flow::Remove, id: "remove", title: "Remove a panel", hint: "The folder itself is kept", icon: "\u{e738}" },
    Entry { flow: Flow::Layout, id: "layout", title: "Save or load a layout", hint: "Remember where all panels are", icon: "\u{e74e}" },
    Entry { flow: Flow::Backup, id: "backup", title: "Create or restore a backup", hint: "Go back to an earlier state", icon: "\u{e81c}" },
    Entry { flow: Flow::Shortcuts, id: "shortcuts", title: "Choose keyboard shortcuts", hint: "Reach your panels quickly", icon: "\u{e765}" },
    Entry { flow: Flow::Start, id: "start", title: "Start and updates", hint: "How the program behaves", icon: "\u{e7e8}" },
    Entry { flow: Flow::Language, id: "language", title: "Choose the language", hint: "For all texts of the program", icon: "\u{e774}" },
    Entry { flow: Flow::Help, id: "help", title: "Help and problems", hint: "Find answers or report something", icon: "\u{e897}" },
];

#[derive(Clone, Default)]
struct Session {
    flow: Option<Flow>,
    answers: HashMap<&'static str, Vec<String>>,
    step: usize,
    /// One question of the summary is being answered again.
    changing: bool,
    /// What was on the desktop when the topic was opened.
    icons: Option<Rc<Vec<crate::desktop_icons::Icon>>>,
    /// What was done, once the answers have been applied.
    result: Option<Vec<String>>,
}
thread_local! {
    static SESSION: RefCell<Session> = RefCell::new(Session::default());
}

#[derive(Default)]
struct Question {
    key: &'static str,
    /// Short name for the summary.
    label: &'static str,
    /// Takes the place of `label` if the user has named it.
    name: String,
    title: String,
    hint: String,
    why: String,
    choices: Vec<Choice>,
    default: Vec<String>,
    multiple: bool,
    optional: bool,
    browse: bool,
    plain: bool,
    /// How many choices can be selected, 0 for all.
    limit: usize,
    /// Offers to select everything at once. The choices depend on earlier answers,
    /// so an answer keeps those that are still offered.
    whole: bool,
}
/// The card that selects everything. No folder or file has this name.
const WHOLE: &str = "*";
impl Session {
    fn selected(&self, question: &Question) -> Vec<String> {
        match self.answers.get(question.key) {
            Some(values) if question.whole => values
                .iter()
                .filter(|value| question.choices.iter().any(|c| &c.value == *value))
                .cloned()
                .collect(),
            Some(values)
                if values.is_empty()
                    || values
                        .iter()
                        .all(|value| question.choices.iter().any(|c| &c.value == value)) =>
            {
                values.clone()
            }
            _ => question.default.clone(),
        }
    }
}

fn tr(source: &str) -> String {
    #[cfg(test)]
    assert!(crate::locale::known(source), "Not translated: {source}");
    crate::locale::text(source)
}
fn choice(value: &str, title: &str, hint: &str, icon: &'static str) -> Choice {
    Choice {
        value: value.into(),
        title: tr(title),
        hint: tr(hint),
        icon,
        colors: None,
    }
}
fn recommended(mut choice: Choice) -> Choice {
    choice.title = format!("{} ({})", choice.title, tr("recommended"));
    choice
}
fn yes_no(key: &'static str, label: &'static str, yes: &str, no: &str, default: bool) -> Question {
    Question {
        key,
        label,
        choices: vec![
            choice("yes", "Yes", yes, "\u{e73e}"),
            choice("no", "No", no, "\u{e711}"),
        ],
        default: vec![if default { "yes" } else { "no" }.into()],
        ..Question::default()
    }
}

fn folders(session: &Session, key: &'static str) -> Vec<Choice> {
    let mut choices: Vec<_> = introduction::places()
        .into_iter()
        .map(|place| {
            choice(
                &place.path.to_string_lossy(),
                place.caption,
                place.hint,
                place.icon,
            )
        })
        .collect();
    // Folders the user picked in addition to the suggested ones.
    for path in session.answers.get(key).into_iter().flatten() {
        if !choices.iter().any(|choice| &choice.value == path) {
            choices.push(Choice {
                value: path.clone(),
                title: folder_name(path),
                hint: path.clone(),
                icon: "\u{e8b7}",
                colors: None,
            });
        }
    }
    choices
}
fn folder_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.into())
}
fn view_question(photos: bool, current: Option<&str>) -> Question {
    let mut choices = vec![
        choice("details", "List", "Name, size and date in rows", "\u{e8fd}"),
        choice(
            "icons",
            "Symbols",
            "Large symbols as on the desktop",
            "\u{eca5}",
        ),
    ];
    if photos {
        choices.push(choice(
            "photos",
            "Preview pictures",
            "Good for photos",
            "\u{eb9f}",
        ));
    } else {
        let list = choices.remove(0);
        choices.insert(0, recommended(list));
    }
    let default = current
        .filter(|current| choices.iter().any(|choice| choice.value == *current))
        .unwrap_or("details");
    Question {
        key: "view",
        label: "View",
        title: tr("How should your files look?"),
        hint: tr("You can change this for every panel later."),
        why: tr(if photos {
            "A list suits many files. Symbols suit a few files that you want to reach quickly."
        } else {
            "A list suits many files. Symbols suit a few that you want to reach quickly. The Pictures folder always shows preview pictures."
        }),
        default: vec![default.into()],
        choices,
        ..Question::default()
    }
}
fn palette_question(settings: &Settings) -> Question {
    let theme = &settings.appearance;
    let current = [
        &theme.background_color,
        &theme.header_color,
        &theme.text_color,
        &theme.muted_text_color,
        &theme.accent_color,
    ];
    let colors = |values: [&str; 5]| values.map(|value| color(value, 0));
    let mut choices: Vec<_> = design::PALETTES
        .iter()
        .map(|(name, values)| Choice {
            value: (*name).into(),
            title: tr(name),
            colors: Some(colors(*values)),
            ..Choice::default()
        })
        .collect();
    let known = design::PALETTES.iter().find(|(_, values)| {
        values
            .iter()
            .zip(current)
            .all(|(value, current)| value.eq_ignore_ascii_case(current))
    });
    if known.is_none() {
        choices.insert(
            0,
            Choice {
                value: "current".into(),
                title: tr("Keep my colors"),
                colors: Some(colors(current.map(String::as_str))),
                ..Choice::default()
            },
        );
    }
    Question {
        key: "palette",
        label: "Colors",
        title: tr("Which colors do you like?"),
        hint: tr("This only changes the look."),
        why: tr("You find your own colors and fonts later under Appearance."),
        default: vec![known.map_or("current", |(name, _)| name).into()],
        choices,
        ..Question::default()
    }
}
fn tidy_question(settings: &Settings) -> Question {
    let automatic = settings.desktop_auto_sort.auto_sort_enabled;
    Question {
        key: "tidy",
        label: "Tidy up",
        title: tr("Should the desktop be tidied up?"),
        hint: tr("This moves files, so No is preselected unless it is already on."),
        why: tr(
            "Files are moved from the desktop into panels by kind, such as pictures or documents. A backup is made first. Under Backups you can bring everything back.",
        ),
        choices: vec![
            choice(
                "no",
                "No, leave everything",
                "You can tidy up at any time later",
                "\u{e711}",
            ),
            choice("once", "Tidy up once", "Only what is there now", "\u{e8cb}"),
            choice(
                "always",
                "Always automatically",
                "New files are sorted as well",
                "\u{e895}",
            ),
        ],
        default: vec![if automatic { "always" } else { "no" }.into()],
        ..Question::default()
    }
}
fn startup_question(settings: &Settings, first: bool) -> Question {
    Question {
        title: tr("Start together with Windows?"),
        hint: tr("Your panels are then there right after you switch on."),
        why: tr(
            "Without this, your panels are missing after every restart until you open the program.",
        ),
        ..yes_no(
            "startup",
            "Start with Windows",
            "Starts quietly in the background",
            "You start the program yourself",
            settings.start_with_windows || first,
        )
    }
}
fn panel_question(settings: &Settings, title: &str) -> Question {
    let choices: Vec<_> = settings
        .windows
        .iter()
        .map(|panel| Choice {
            value: panel.panel_id.clone(),
            title: panel.panel_title.clone(),
            hint: match panel.active() {
                tab if tab.pinned() => tr("Pinned list"),
                tab if tab.panel_type.eq_ignore_ascii_case("RecycleBin") => tr("Recycle Bin"),
                tab => tab.folder_path.clone(),
            },
            icon: "\u{e8b7}",
            colors: None,
        })
        .collect();
    Question {
        key: "panel",
        label: "Panel",
        title: tr(title),
        hint: tr("These are all your panels."),
        default: choices
            .first()
            .map(|c| c.value.clone())
            .into_iter()
            .collect(),
        choices,
        ..Question::default()
    }
}
fn arrange_questions(settings: &Settings) -> Vec<Question> {
    let grid = settings.panel_grid.clone().unwrap_or_default();
    let sizes = |current: i32, known: [(i32, &str, &str); 3], icon| {
        let mut choices: Vec<_> = known
            .iter()
            .map(|(value, title, hint)| choice(&value.to_string(), title, hint, icon))
            .collect();
        if !known.iter().any(|(value, ..)| *value == current) {
            choices.insert(
                0,
                choice(
                    &current.to_string(),
                    "As it is now",
                    "Keeps your own size",
                    icon,
                ),
            );
        }
        choices
    };
    let points = settings
        .windows
        .iter()
        .filter(|panel| !panel.hidden())
        .all(|panel| panel_options::Options::read(panel).hover);
    let fold = match (grid.fold, settings.panel_grid.is_some() && !points) {
        (false, _) => "leave",
        (true, true) => "fold",
        (true, false) => "point",
    };
    vec![
        Question {
            key: "fold",
            label: "Folding",
            title: tr("Should all panels be folded?"),
            hint: tr("A folded panel shows only its title."),
            why: tr("Folded panels have the same size, so many of them fit side by side."),
            choices: vec![
                choice(
                    "point",
                    "Fold all, open by pointing",
                    "A panel opens as long as you point at it",
                    "\u{e73f}",
                ),
                choice("fold", "Fold all", "Panels open as they do now", "\u{e70e}"),
                choice(
                    "leave",
                    "Leave them as they are",
                    "Open panels stay open",
                    "\u{e740}",
                ),
            ],
            default: vec![fold.into()],
            ..Question::default()
        },
        Question {
            key: "gap",
            label: "Gap",
            title: tr("How large should the gap be?"),
            hint: tr("It is the same above, below and beside the panels."),
            why: tr("You can enter any size under Arrange panels in the overview."),
            choices: sizes(
                grid.gap,
                [
                    (4, "Very narrow", "The panels almost touch"),
                    (8, "Narrow", "Suits most screens"),
                    (16, "Wide", "More of the wallpaper is visible"),
                ],
                "\u{e80a}",
            ),
            default: vec![grid.gap.to_string()],
            ..Question::default()
        },
        Question {
            key: "width",
            label: "Width",
            title: tr("How wide should the panels be?"),
            hint: tr("All panels get the same width."),
            why: tr("If the screen is too small for all panels, they become narrower."),
            choices: sizes(
                grid.width,
                [
                    (240, "Narrow panels", "For short names"),
                    (300, "Normal", "Suits most screens"),
                    (440, "Wide panels", "For long names"),
                ],
                "\u{e740}",
            ),
            default: vec![grid.width.to_string()],
            ..Question::default()
        },
        Question {
            key: "corner",
            label: "Start",
            title: tr("Where should the grid start?"),
            hint: tr("The first panel lies in this corner, the others follow."),
            why: tr(
                "Windows puts the icons of the desktop on the left. On the right, the panels do not cover them.",
            ),
            choices: arrange::CORNERS
                .iter()
                .enumerate()
                .map(|(index, name)| Choice {
                    value: index.to_string(),
                    title: tr(name),
                    icon: "\u{e80a}",
                    ..Choice::default()
                })
                .collect(),
            default: vec![grid.corner().to_string()],
            ..Question::default()
        },
        Question {
            title: tr("Should the grid stay?"),
            hint: tr("Panels then return to the grid by themselves."),
            why: tr(
                "If you drag a panel to another place, it takes the nearest cell there and the others move up. Without this, you arrange the panels again when you want to.",
            ),
            ..yes_no(
                "keep",
                "Keep the grid",
                "New and moved panels fall into place",
                "Panels stay where you put them",
                grid.keep,
            )
        },
    ]
}
fn chosen_panel<'a>(settings: &'a Settings, session: &Session) -> Option<&'a Panel> {
    let id = session.answers.get("panel").and_then(|ids| ids.first());
    settings
        .windows
        .iter()
        .find(|panel| Some(&panel.panel_id) == id)
        .or(settings.windows.first())
}
fn shortcut_question(
    key: &'static str,
    label: &'static str,
    title: &str,
    why: &str,
    current: &str,
    suggestions: &[&str],
    taken: &str,
) -> Question {
    let mut values = vec![current.to_owned()];
    for value in suggestions {
        if hotkey(value) != hotkey(current) {
            values.push((*value).into());
        }
    }
    values.retain(|value| hotkey(value) != hotkey(taken));
    Question {
        key,
        label,
        title: tr(title),
        hint: tr("Press all keys of the shortcut at the same time."),
        why: tr(why),
        default: values.first().cloned().into_iter().collect(),
        choices: values
            .into_iter()
            .map(|value| Choice {
                title: shown_shortcut(&value),
                hint: if value == current {
                    tr("As it is now")
                } else {
                    String::new()
                },
                value,
                icon: "\u{e765}",
                colors: None,
            })
            .collect(),
        ..Question::default()
    }
}
fn explanation(title: &str, hint: &str, rows: &[(&str, &str, &'static str)]) -> Question {
    Question {
        title: tr(title),
        hint: tr(hint),
        choices: rows
            .iter()
            .map(|(title, body, icon)| choice("", title, body, icon))
            .collect(),
        plain: true,
        ..Question::default()
    }
}

/// The questions of a flow. Later ones may depend on earlier answers.
fn questions(
    flow: Flow,
    settings: &Settings,
    languages: &[(String, String)],
    session: &Session,
) -> Vec<Question> {
    match flow {
        Flow::Setup => {
            let choices = folders(session, "folders");
            vec![
                Question {
                    key: "folders",
                    label: "New panels",
                    title: tr("Which folders do you use often?"),
                    hint: tr("You can choose several. Each one gets its own panel."),
                    why: tr(
                        "A panel is a small window on your desktop that shows a folder. Your files stay where they are.",
                    ),
                    default: choices.iter().take(2).map(|c| c.value.clone()).collect(),
                    choices,
                    multiple: true,
                    optional: true,
                    browse: true,
                    ..Question::default()
                },
                view_question(false, None),
                palette_question(settings),
                tidy_question(settings),
                startup_question(settings, true),
            ]
        }
        Flow::Desktop => desktop::questions(settings, session),
        Flow::NewPanel => {
            let mut result = vec![Question {
                key: "kind",
                label: "Kind",
                title: tr("What should the panel show?"),
                hint: tr("Choose what you need on your desktop."),
                why: tr(
                    "A folder panel shows a real folder. A pinned list collects files from everywhere and only refers to them. What you drag in from the desktop leaves the desktop.",
                ),
                choices: vec![
                    choice("folder", "Folder panel", "Shows one folder", "\u{e8b7}"),
                    choice(
                        "list",
                        "Pinned list",
                        "Favorites from everywhere",
                        "\u{e718}",
                    ),
                    choice("bin", "Recycle Bin", "Shows deleted files", "\u{e74d}"),
                ],
                default: vec!["folder".into()],
                ..Question::default()
            }];
            let kind = session.selected(&result[0]);
            if kind == ["folder"] {
                let choices = folders(session, "folder");
                result.push(Question {
                    key: "folder",
                    label: "Folder",
                    title: tr("Which folder should it be?"),
                    hint: tr("The panel shows everything in this folder."),
                    why: tr("Your files stay where they are. Nothing is moved."),
                    default: choices
                        .first()
                        .map(|c| c.value.clone())
                        .into_iter()
                        .collect(),
                    choices,
                    browse: true,
                    ..Question::default()
                });
            }
            if kind != ["bin"] {
                result.push(view_question(true, None));
            }
            result
        }
        Flow::Panel => {
            let Some(panel) = chosen_panel(settings, session) else {
                return Vec::new();
            };
            let tab = panel.active();
            let options = panel_options::Options::read(panel);
            vec![
                panel_question(settings, "Which panel do you want to adjust?"),
                view_question(true, Some(&tab.view_mode)),
                Question {
                    key: "click",
                    label: "Open with",
                    title: tr("How do you want to open files?"),
                    hint: tr("This applies to this panel."),
                    why: tr(
                        "With one click it is faster. With a double-click you open nothing by accident.",
                    ),
                    choices: vec![
                        choice("double", "Double-click", "As usual in Windows", "\u{e8b0}"),
                        choice("single", "One click", "Opens at once", "\u{e8b3}"),
                    ],
                    default: vec![
                        if tab.open_items_on_single_click {
                            "single"
                        } else {
                            "double"
                        }
                        .into(),
                    ],
                    ..Question::default()
                },
                Question {
                    key: "fold",
                    label: "Folding",
                    title: tr("Should the panel always be open?"),
                    hint: tr("A folded panel shows only its title."),
                    why: tr(
                        "Folded panels save space. The panel unfolds when you point at it and folds again when you leave.",
                    ),
                    choices: vec![
                        choice(
                            "open",
                            "Always open",
                            "You see all files at once",
                            "\u{e740}",
                        ),
                        choice(
                            "hover",
                            "Folded",
                            "Unfolds when you point at it",
                            "\u{e73f}",
                        ),
                    ],
                    default: vec![if options.hover { "hover" } else { "open" }.into()],
                    ..Question::default()
                },
                Question {
                    title: tr("Should the panel stay firmly in place?"),
                    hint: tr("This prevents moving it by accident."),
                    why: tr(
                        "A fixed panel can neither be moved nor resized. You can release it here again at any time.",
                    ),
                    ..yes_no(
                        "lock",
                        "Fixed in place",
                        "It cannot be moved",
                        "It can be moved by its title",
                        options.movement == "locked",
                    )
                },
            ]
        }
        Flow::AddTab => {
            let choices = folders(session, "folder");
            vec![
                panel_question(settings, "Which panel gets another folder?"),
                Question {
                    key: "folder",
                    label: "Folder",
                    title: tr("Which folder should it be?"),
                    hint: tr("It appears as a tab at the top of the panel."),
                    why: tr(
                        "Tabs save space: one panel, several folders. You change between them with a click.",
                    ),
                    default: choices
                        .first()
                        .map(|c| c.value.clone())
                        .into_iter()
                        .collect(),
                    choices,
                    browse: true,
                    ..Question::default()
                },
            ]
        }
        Flow::Arrange => arrange_questions(settings),
        Flow::Visibility => {
            let question = panel_question(settings, "Which panels do you want to see?");
            vec![Question {
                key: "visible",
                label: "Visible",
                hint: tr("Selected panels are shown, all others are hidden."),
                why: tr(
                    "Hidden panels keep their contents and settings. You can show them here again at any time.",
                ),
                default: settings
                    .windows
                    .iter()
                    .filter(|panel| !panel.hidden())
                    .map(|panel| panel.panel_id.clone())
                    .collect(),
                multiple: true,
                optional: true,
                ..question
            }]
        }
        Flow::Remove => vec![Question {
            why: tr(
                "Only the panel disappears. The folder and all its files are kept. A backup is made first.",
            ),
            ..panel_question(settings, "Which panel do you want to remove?")
        }],
        Flow::Look => {
            let theme = &settings.appearance;
            let glass = |mode: GlassMode, title, hint, icon| {
                choice(&mode.index().to_string(), title, hint, icon)
            };
            let size = |value: &str, title, hint| choice(value, title, hint, "\u{e8d2}");
            let mut sizes = vec![
                size("13", "Small", "More fits into a panel"),
                size("15", "Normal", "Suits most screens"),
                size("18", "Large", "Easy to read"),
                size("21", "Very large", "For tired eyes"),
            ];
            let current = theme.item_font_size.to_string();
            if !sizes.iter().any(|choice| choice.value == current) {
                sizes.insert(0, size(&current, "As it is now", "Keeps your own size"));
            }
            vec![
                palette_question(settings),
                Question {
                    key: "glass",
                    label: "Background",
                    title: tr("How should panel backgrounds look?"),
                    hint: tr("Glass lets your wallpaper shine through."),
                    why: tr(
                        "A solid background is the easiest to read and needs the least computing power.",
                    ),
                    choices: vec![
                        glass(
                            GlassMode::Frosted,
                            "Frosted glass",
                            "Slightly blurred",
                            "\u{e706}",
                        ),
                        glass(
                            GlassMode::Acrylic,
                            "Strong frosted glass",
                            "Strongly blurred",
                            "\u{e753}",
                        ),
                        glass(
                            GlassMode::Clear,
                            "Clear glass (no blur)",
                            "The wallpaper stays sharp",
                            "\u{e890}",
                        ),
                        glass(
                            GlassMode::Solid,
                            "Solid (no transparency)",
                            "No wallpaper visible",
                            "\u{e73b}",
                        ),
                    ],
                    default: vec![theme.glass_mode.index().to_string()],
                    ..Question::default()
                },
                Question {
                    key: "size",
                    label: "Text size",
                    title: tr("How large should the text be?"),
                    hint: tr("This applies to the names of files in all panels."),
                    why: tr(
                        "Tip: Hold Ctrl and turn the mouse wheel over a panel to enlarge only this one.",
                    ),
                    choices: sizes,
                    default: vec![current],
                    ..Question::default()
                },
                Question {
                    title: tr("Should panels have rounded corners?"),
                    hint: tr("This applies to all panels."),
                    ..yes_no(
                        "corners",
                        "Rounded corners",
                        "Soft corners",
                        "Square corners",
                        theme.rounded_corners,
                    )
                },
            ]
        }
        Flow::Tidy => vec![tidy_question(settings)],
        Flow::Rule => {
            let rules = crate::model::default_rules();
            let kinds: Vec<_> = rules
                .iter()
                .filter(|rule| !rule.extensions.is_empty())
                .map(|rule| Choice {
                    value: rule.rule_id.clone(),
                    title: rule.label(),
                    hint: rule
                        .extensions
                        .iter()
                        .take(5)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" "),
                    icon: "\u{e8a5}",
                    colors: None,
                })
                .collect();
            let mut targets: Vec<_> = settings
                .windows
                .iter()
                .filter(|panel| {
                    panel.active().panel_type.eq_ignore_ascii_case("Folder")
                        && !panel.active().folder_path.is_empty()
                })
                .map(|panel| Choice {
                    value: panel.panel_title.clone(),
                    title: panel.panel_title.clone(),
                    hint: panel.active().folder_path.clone(),
                    icon: "\u{e8b7}",
                    colors: None,
                })
                .collect();
            targets.push(choice(
                "",
                "A new panel",
                "Is created when sorting",
                "\u{e710}",
            ));
            vec![
                Question {
                    key: "kinds",
                    label: "Files",
                    title: tr("Which files is the rule for?"),
                    hint: tr("You can choose several kinds."),
                    why: tr(
                        "The rule recognizes files by the ending of their names. You find single endings under Sort rules.",
                    ),
                    choices: kinds,
                    multiple: true,
                    ..Question::default()
                },
                Question {
                    key: "target",
                    label: "Target panel",
                    title: tr("Where should these files go?"),
                    hint: tr("They are moved into the folder of this panel."),
                    why: tr(
                        "Creating the rule moves nothing yet. It is used the next time the desktop is tidied up.",
                    ),
                    default: targets
                        .first()
                        .map(|c| c.value.clone())
                        .into_iter()
                        .collect(),
                    choices: targets,
                    ..Question::default()
                },
            ]
        }
        Flow::Help => vec![explanation(
            "Get help",
            "You find everything on the page Help and about.",
            &[
                (
                    "Read the guide",
                    "Press F1. The guide opens in your browser.",
                    "\u{e8a5}",
                ),
                (
                    "Report a problem",
                    "A prepared form opens in the browser. You see everything before you send it.",
                    "\u{e8bd}",
                ),
                (
                    "Who makes this program",
                    "The page also names the publisher, the original project and the license.",
                    "\u{e946}",
                ),
            ],
        )],
        Flow::Files => vec![
            explanation(
                "Open and find",
                "This is how you reach your files.",
                &[
                    (
                        "Open a file",
                        "Double-click a file or a folder. Folders open inside the panel.",
                        "\u{e8e5}",
                    ),
                    (
                        "Find a file",
                        "Press Ctrl + F in the panel and type a part of the name. Subfolders are searched as well.",
                        "\u{e721}",
                    ),
                    (
                        "Enlarge",
                        "Hold Ctrl and turn the mouse wheel over the panel.",
                        "\u{e8a3}",
                    ),
                ],
            ),
            explanation(
                "Copy and move",
                "Drag files into a panel with the mouse.",
                &[
                    (
                        "Copy a file",
                        "Simply drag files into the panel. The originals stay where they are, but items from the desktop move into the panel.",
                        "\u{e8c8}",
                    ),
                    (
                        "Move a file",
                        "Hold Shift while you let go. The files are then only in the new folder.",
                        "\u{e8de}",
                    ),
                    (
                        "Everything else",
                        "Right-click a file or a free spot in the panel to see all commands.",
                        "\u{e712}",
                    ),
                ],
            ),
            explanation(
                "Delete files",
                "A folder panel shows the real folder.",
                &[
                    (
                        "In a folder panel",
                        "Deleted files are gone from the folder, too. You find them in the Recycle Bin.",
                        "\u{e74d}",
                    ),
                    (
                        "In a pinned list",
                        "Only the entry is removed. The original file is kept. Items from the desktop return to it.",
                        "\u{e718}",
                    ),
                ],
            ),
        ],
        Flow::Layout => {
            let mut choices = vec![choice(
                "save",
                "Save the current layout",
                "All panels, positions and colors",
                "\u{e74e}",
            )];
            choices.extend(
                settings
                    .layouts
                    .iter()
                    .enumerate()
                    .map(|(index, layout)| Choice {
                        value: index.to_string(),
                        title: tr("Load {name}").replace("{name}", &layout.name),
                        hint: tr("{count} panels")
                            .replace("{count}", &layout.panels.len().to_string()),
                        icon: "\u{e8a9}",
                        colors: None,
                    }),
            );
            vec![Question {
                key: "layout",
                label: "Layout",
                title: tr("What do you want to do?"),
                hint: tr("A layout remembers all panels with their positions and colors."),
                why: tr(
                    "Loading replaces your current panels. A backup is made first. Files are never touched.",
                ),
                choices,
                default: vec!["save".into()],
                ..Question::default()
            }]
        }
        Flow::Backup => vec![Question {
            key: "backup",
            label: "Backup",
            title: tr("What do you want to do?"),
            hint: tr("A backup remembers your settings and where sorted files came from."),
            why: tr(
                "It does not contain copies of your files and cannot replace a backup on another drive.",
            ),
            choices: vec![
                choice(
                    "create",
                    "Create a backup now",
                    "Remembers the state as it is now",
                    "\u{e74e}",
                ),
                choice(
                    "restore",
                    "Restore a backup",
                    "Opens the list of backups",
                    "\u{e81c}",
                ),
            ],
            default: vec!["create".into()],
            ..Question::default()
        }],
        Flow::Shortcuts => {
            let current = &settings.global_shortcuts;
            let hide = shortcut_question(
                "hide",
                "Show / hide panels",
                "Which keys show and hide panels?",
                "This clears your desktop in a second and brings everything back just as fast.",
                &current.hide_panels_hotkey,
                &[
                    "Ctrl + Alt + H",
                    "Ctrl + Alt + D",
                    "Ctrl + Alt + P",
                    "Ctrl + Shift + F9",
                ],
                "",
            );
            let taken = session.selected(&hide).first().cloned().unwrap_or_default();
            vec![
                hide,
                shortcut_question(
                    "front",
                    "Bring to the front",
                    "Which keys bring panels to the front?",
                    "As long as you hold these keys, your panels lie in front of all other windows.",
                    &current.foreground_panels_hotkey,
                    &[
                        "Ctrl + Alt + F",
                        "Ctrl + Alt + V",
                        "Ctrl + Alt + W",
                        "Ctrl + Shift + F10",
                    ],
                    &taken,
                ),
            ]
        }
        Flow::Start => vec![
            startup_question(settings, false),
            Question {
                key: "close",
                label: "Close button",
                title: tr("What should the window's X do?"),
                hint: tr("This is about the window you are looking at right now."),
                why: tr("If the program ends, all panels disappear until you start it again."),
                choices: vec![
                    recommended(choice(
                        "Minimize",
                        "Keep running",
                        "Stays next to the clock",
                        "\u{e921}",
                    )),
                    choice(
                        "Exit",
                        "End the program",
                        "All panels disappear",
                        "\u{e711}",
                    ),
                ],
                default: vec![
                    if settings.close_behavior.eq_ignore_ascii_case("Exit") {
                        "Exit"
                    } else {
                        "Minimize"
                    }
                    .into(),
                ],
                ..Question::default()
            },
            Question {
                title: tr("Install updates automatically?"),
                hint: tr("New versions then come by themselves."),
                why: tr(
                    "The program looks for new versions itself and installs them at its next start.",
                ),
                ..yes_no(
                    "updates",
                    "Automatic updates",
                    "Always up to date",
                    "You check yourself under General",
                    settings.auto_check_updates,
                )
            },
        ],
        Flow::Language => vec![Question {
            key: "language",
            label: "Language",
            title: tr("Which language do you want?"),
            hint: tr("The names of your panels stay as they are."),
            why: tr("You can add further languages under General."),
            choices: languages
                .iter()
                .map(|(code, name)| Choice {
                    value: code.clone(),
                    title: name.clone(),
                    icon: "\u{e774}",
                    ..Choice::default()
                })
                .collect(),
            default: vec![settings.language.clone()],
            ..Question::default()
        }],
    }
}
fn menu(settings: &Settings) -> Question {
    let panels = !settings.windows.is_empty();
    Question {
        key: "flow",
        title: tr("What can I help you with?"),
        hint: tr("Choose a topic. I ask a few questions and then set everything up for you."),
        why: tr("Nothing changes until you have confirmed the summary at the end."),
        choices: FLOWS
            .iter()
            .filter(|entry| {
                panels
                    || !matches!(
                        entry.flow,
                        Flow::Panel
                            | Flow::Arrange
                            | Flow::AddTab
                            | Flow::Visibility
                            | Flow::Remove
                    )
            })
            .map(|entry| choice(entry.id, entry.title, entry.hint, entry.icon))
            .collect(),
        ..Question::default()
    }
}

/// Finds free places for new panels, column by column from the right edge.
pub(super) fn free_places(
    work: RECT,
    size: (i32, i32),
    gap: i32,
    taken: &[RECT],
    count: usize,
) -> Vec<RECT> {
    let (width, height) = (
        size.0.min(work.right - work.left - 2 * gap),
        size.1.min(work.bottom - work.top - 2 * gap),
    );
    let mut taken = taken.to_vec();
    let mut result = Vec::new();
    let columns = ((work.right - work.left - gap) / (width + gap)).max(1);
    let rows = ((work.bottom - work.top - gap) / (height + gap)).max(1);
    let cell = |column: i32, row: i32| {
        let right = work.right - gap - column * (width + gap);
        let top = work.top + gap + row * (height + gap);
        RECT {
            left: right - width,
            top,
            right,
            bottom: top + height,
        }
    };
    for index in 0..count {
        let place = (0..columns)
            .flat_map(|column| (0..rows).map(move |row| (column, row)))
            .map(|(column, row)| cell(column, row))
            .find(|place| !taken.iter().any(|other| overlaps(*place, *other)))
            // The desktop is full: lay the panel slightly shifted on top.
            .unwrap_or_else(|| {
                let shift = (index as i32 % 8) * 30;
                let mut place = cell(0, 0);
                place.left = (place.left - shift).max(work.left);
                place.right = place.left + width;
                place.top = (place.top + shift).min(work.bottom - height);
                place.bottom = place.top + height;
                place
            });
        taken.push(place);
        result.push(place);
    }
    result
}
pub(super) fn overlaps(a: RECT, b: RECT) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
}

impl App {
    fn session(&self) -> Session {
        SESSION.with(|session| session.borrow().clone())
    }
    fn questions(&self, session: &Session) -> Vec<Question> {
        match session.flow {
            None => vec![menu(&self.settings)],
            Some(flow) => {
                let languages = if flow == Flow::Language {
                    crate::locale::languages(&self.store.data.join("Languages"))
                } else {
                    Vec::new()
                };
                questions(flow, &self.settings, &languages, session)
            }
        }
    }
    pub(super) fn open_assistant(&mut self, flow: Option<Flow>) -> Result<(), String> {
        self.leave_guides();
        assistant::embed(self.main)?;
        self.show_session(Session {
            flow,
            ..Session::default()
        });
        dashboard::select(self.main, ASSISTANT);
        assistant::focus(assistant::page(self.main));
        Ok(())
    }
    pub(super) fn leave_assistant(&mut self) {
        let page = assistant::page(self.main);
        if page.is_null() {
            return;
        }
        unsafe {
            DestroyWindow(page);
        }
        // New panels were shown in front of other windows for a moment.
        self.sync_panel_visibility();
    }
    fn show_session(&self, mut session: Session) {
        if session.flow == Some(Flow::Desktop) && session.icons.is_none() {
            session.icons = Some(Rc::new(crate::desktop_icons::load(&self.settings)));
        }
        SESSION.with(|current| *current.borrow_mut() = session);
        self.refresh_assistant();
    }
    /// Shows the current state of the assistant, also after a language change.
    pub(super) fn refresh_assistant(&self) {
        let handle = assistant::page(self.main);
        if handle.is_null() {
            return;
        }
        let session = self.session();
        let mut page = Page {
            back: tr("Back"),
            next: tr("Next"),
            ready: true,
            ..Page::default()
        };
        if let Some(lines) = &session.result {
            page.title = tr("Done!");
            page.hint = tr("This is what I have done for you.");
            page.back = tr("Set up something else");
            page.next = tr("Go to overview");
            page.plain = true;
            page.choices = lines
                .iter()
                .map(|line| {
                    let (title, hint) = line.split_once('\n').unwrap_or((line, ""));
                    Choice {
                        title: title.into(),
                        hint: hint.into(),
                        icon: if hint.is_empty() {
                            "\u{e73e}"
                        } else {
                            "\u{e7ba}"
                        },
                        ..Choice::default()
                    }
                })
                .collect();
            assistant::show(handle, page);
            return;
        }
        let questions = self.questions(&session);
        if let Some(question) = questions.get(session.step) {
            let selected = session.selected(question);
            if session.flow.is_some() {
                page.progress = Some((session.step + 1, questions.len()));
            } else {
                page.back = String::new();
            }
            if question.plain && session.step + 1 == questions.len() {
                page.next = tr("Go to overview");
            }
            page.ready = question.plain
                || (question.optional || !selected.is_empty())
                    && (question.limit == 0 || selected.len() <= question.limit);
            page.title = question.title.clone();
            page.hint = question.hint.clone();
            page.why = question.why.clone();
            page.choices = question.choices.clone();
            if question.whole && page.choices.len() > 2 {
                let (title, icon) = if selected.len() == page.choices.len() {
                    ("Select none", "\u{e8e6}")
                } else {
                    ("Select all", "\u{e8b3}")
                };
                let count = tr("{count} of {total} selected")
                    .replace("{count}", &selected.len().to_string())
                    .replace("{total}", &page.choices.len().to_string());
                let mut whole = choice(WHOLE, title, title, icon);
                whole.hint = count;
                page.choices.insert(0, whole);
            }
            page.plain = question.plain;
            page.browse = question.browse;
            page.selected = selected;
        } else {
            page.title = tr("Is everything right?");
            page.hint = tr("Nothing has been changed so far. Click a line to change your answer.");
            page.why = tr(
                "With Set up now, the assistant does everything for you and tells you what it has done.",
            );
            page.next = tr("Set up now");
            page.rows = questions
                .iter()
                .map(|question| {
                    let selected = session.selected(question);
                    let value: Vec<_> = question
                        .choices
                        .iter()
                        .filter(|choice| selected.contains(&choice.value))
                        .map(|choice| choice.title.clone())
                        .collect();
                    (
                        if question.name.is_empty() {
                            tr(question.label)
                        } else {
                            question.name.clone()
                        },
                        if value.is_empty() {
                            tr("Nothing chosen")
                        } else if question.whole {
                            // Long lists are cut off, the number is not.
                            format!("{}: {}", value.len(), value.join(", "))
                        } else {
                            value.join(", ")
                        },
                    )
                })
                .collect();
        }
        assistant::show(handle, page);
    }
    pub(super) fn assistant_action(&mut self, action: Action) -> Result<(), String> {
        if assistant::page(self.main).is_null() {
            return Ok(());
        }
        let mut session = self.session();
        let questions = self.questions(&session);
        let count = questions.len();
        match action {
            Action::Pick(value) => {
                if let Some(question) = questions.get(session.step) {
                    let mut selected = session.selected(question);
                    if !question.multiple {
                        selected = vec![value];
                    } else if question.whole && value == WHOLE {
                        selected = if selected.len() == question.choices.len() {
                            Vec::new()
                        } else {
                            let all = question.choices.iter();
                            all.map(|choice| choice.value.clone()).collect()
                        };
                    } else if let Some(index) = selected.iter().position(|v| *v == value) {
                        selected.remove(index);
                    } else {
                        selected.push(value);
                    }
                    session.answers.insert(question.key, selected);
                }
            }
            Action::Browse => {
                let Some(question) = questions.get(session.step) else {
                    return Ok(());
                };
                let Some(path) = shell::choose_folder(self.main)? else {
                    return Ok(());
                };
                let path = path.to_string_lossy().into_owned();
                let mut selected = session.selected(question);
                if !question.multiple {
                    selected.clear();
                }
                if !selected.contains(&path) {
                    selected.push(path);
                }
                session.answers.insert(question.key, selected);
            }
            Action::Change(index) => {
                session.step = index;
                session.changing = true;
            }
            Action::Back => {
                if session.result.is_some() {
                    session = Session::default();
                } else if session.changing {
                    session.changing = false;
                    session.step = count;
                } else if session.step > 0 {
                    session.step -= 1;
                } else if session.flow == Some(Flow::Setup) && self.introduction_due() {
                    return self.command(self.main as usize, OVERVIEW);
                } else {
                    session = Session::default();
                }
            }
            Action::Next => {
                let explained = questions.last().is_some_and(|question| question.plain);
                if session.result.is_some() || (explained && session.step + 1 >= count) {
                    self.leave_guides();
                    return self.command(self.main as usize, OVERVIEW);
                }
                let Some(flow) = session.flow else {
                    let Some(id) = session.answers.get("flow").and_then(|ids| ids.first()) else {
                        return Ok(());
                    };
                    session = Session {
                        flow: FLOWS
                            .iter()
                            .find(|entry| entry.id == id)
                            .map(|entry| entry.flow),
                        ..Session::default()
                    };
                    self.show_session(session);
                    return Ok(());
                };
                if session.step >= count {
                    let answers: HashMap<_, _> = questions
                        .iter()
                        .map(|question| (question.key, session.selected(question)))
                        .collect();
                    let mut lines = self.apply(flow, &answers)?;
                    if lines.is_empty() {
                        lines.push(tr("Everything was already set up like this."));
                    }
                    session.result = Some(lines);
                } else if session.changing {
                    session.changing = false;
                    session.step = self.questions(&session).len();
                } else {
                    session.step += 1;
                }
            }
        }
        self.show_session(session);
        Ok(())
    }

    /// Carries out the confirmed answers and returns what was done.
    fn apply(
        &mut self,
        flow: Flow,
        answers: &HashMap<&'static str, Vec<String>>,
    ) -> Result<Vec<String>, String> {
        let all = |key: &str| answers.get(key).cloned().unwrap_or_default();
        let one = |key: &str| all(key).into_iter().next().unwrap_or_default();
        let mut done = Vec::new();
        match flow {
            Flow::Setup => {
                self.apply_palette(&one("palette"), &mut done);
                self.create_panels(&all("folders"), &one("view"), &mut done)?;
                self.introduction_finished();
                // A refused startup entry must not stop the remaining steps.
                if let Err(error) = self.apply_startup(one("startup") == "yes", &mut done) {
                    done.push(format!(
                        "{}\n{error}",
                        tr("Starting with Windows could not be set")
                    ));
                }
                self.apply_tidy(&one("tidy"), &mut done)?;
            }
            Flow::Desktop => self.apply_desktop(answers, &mut done)?,
            Flow::NewPanel => match one("kind").as_str() {
                "folder" => self.create_panels(&[one("folder")], &one("view"), &mut done)?,
                kind => {
                    let (title, panel_type) = if kind == "bin" {
                        (tr("Recycle Bin"), "RecycleBin")
                    } else {
                        (tr("Pinned files"), "List")
                    };
                    let mut panel = Panel {
                        panel_title: title.clone(),
                        panel_type: panel_type.into(),
                        ..Panel::default()
                    };
                    if kind == "list" {
                        panel.view_mode = one("view");
                    }
                    panel.normalize();
                    self.add_panels(vec![panel])?;
                    done.push(tr("New panel: {name}").replace("{name}", &title));
                    if kind == "list" {
                        done.push(tr("Drag files or folders into the list to pin them."));
                    }
                }
            },
            Flow::Panel => self.adjust_panel(answers, &mut done)?,
            Flow::AddTab => {
                let path = one("folder");
                if let Some(index) = self.panel_position(&one("panel")) {
                    let panel = &mut self.settings.windows[index];
                    let mut tab = Tab::folder(Path::new(&path));
                    tab.tab_name = place_name(&path);
                    done.push(
                        tr("{tab} is now a tab of {panel}.")
                            .replace("{tab}", &tab.tab_name)
                            .replace("{panel}", &panel.panel_title),
                    );
                    panel.tabs.as_mut().unwrap().push(tab);
                    panel.active_tab_index = panel.tabs.as_ref().unwrap().len() - 1;
                    if let Some(hwnd) = self.panel_window(&one("panel")) {
                        self.tabs(hwnd);
                        self.refresh(hwnd);
                    }
                    self.configure();
                    self.changed();
                }
            }
            Flow::Arrange => {
                let fold = one("fold");
                if fold == "point" {
                    for hwnd in self.windows.keys().copied().collect::<Vec<_>>() {
                        let Some(index) = self.panel_index(hwnd) else {
                            continue;
                        };
                        let panel = &mut self.settings.windows[index];
                        if !panel.hidden() && !panel_options::Options::read(panel).hover {
                            set_option(panel, "ExpandOnHover", serde_json::Value::Bool(true));
                            self.tabs(hwnd);
                        }
                    }
                }
                let mut grid = self.settings.panel_grid.clone().unwrap_or_default();
                grid.fold = fold != "leave";
                grid.gap = one("gap").parse().unwrap_or(grid.gap);
                grid.width = one("width").parse().unwrap_or(grid.width);
                grid.set_corner(one("corner").parse().unwrap_or(1));
                grid.keep = one("keep") == "yes";
                self.reset_page(ARRANGE);
                done.push(self.arrange(grid));
                if one("keep") == "yes" {
                    done.push(tr("The grid stays, also for new panels."));
                }
            }
            Flow::Visibility => {
                let shown = all("visible");
                let (mut show, mut hide) = (Vec::new(), Vec::new());
                for (index, panel) in self.settings.windows.iter().enumerate() {
                    let wanted = shown.contains(&panel.panel_id);
                    if wanted == (self.hidden || panel.hidden()) {
                        if wanted { &mut show } else { &mut hide }.push(index);
                        done.push(
                            tr(if wanted {
                                "{name} is now visible."
                            } else {
                                "{name} is now hidden."
                            })
                            .replace("{name}", &panel.panel_title),
                        );
                    }
                }
                self.set_panel_visibility(&hide, false);
                self.set_panel_visibility(&show, true);
            }
            Flow::Remove => {
                if let (Some(index), Some(hwnd)) = (
                    self.panel_position(&one("panel")),
                    self.panel_window(&one("panel")),
                ) {
                    let name = self.settings.windows[index].panel_title.clone();
                    self.command(hwnd, REMOVE_PANEL)?;
                    done.push(
                        tr("{name} was removed. Its files are kept.").replace("{name}", &name),
                    );
                }
            }
            Flow::Look => {
                self.apply_palette(&one("palette"), &mut done);
                let mut draft = self.settings.clone();
                let theme = &mut draft.appearance;
                theme.glass_mode = GlassMode::from_index(one("glass").parse().unwrap_or(0));
                theme.item_font_size = one("size").parse().unwrap_or(theme.item_font_size);
                theme.rounded_corners = one("corners") == "yes";
                let current = &self.settings.appearance;
                if theme.glass_mode != current.glass_mode
                    || theme.item_font_size != current.item_font_size
                    || theme.rounded_corners != current.rounded_corners
                {
                    self.save_design(draft);
                    self.reset_design_page();
                    done.push(tr("The new look is active."));
                }
            }
            Flow::Tidy => self.apply_tidy(&one("tidy"), &mut done)?,
            Flow::Rule => {
                let kinds = all("kinds");
                let chosen: Vec<_> = crate::model::default_rules()
                    .into_iter()
                    .filter(|rule| kinds.contains(&rule.rule_id))
                    .collect();
                let name = chosen
                    .iter()
                    .map(SortRule::label)
                    .collect::<Vec<_>>()
                    .join(", ");
                let target = Some(one("target"))
                    .filter(|target| !target.is_empty())
                    .unwrap_or_else(|| chosen[0].label());
                done.push(
                    tr("New rule: {files} go to {target}.")
                        .replace("{files}", &name)
                        .replace("{target}", &target),
                );
                // The first matching rule wins, so the newest one goes in front.
                self.settings.desktop_auto_sort.rules.insert(
                    0,
                    SortRule {
                        rule_name: name,
                        target_panel_name: target,
                        extensions: chosen
                            .into_iter()
                            .flat_map(|rule| rule.extensions)
                            .collect(),
                        ..SortRule::default()
                    },
                );
                self.refresh_sort_rules();
                self.changed();
            }
            Flow::Files | Flow::Help => {}
            Flow::Layout => match one("layout").parse::<usize>() {
                Ok(index) => {
                    if let Some(layout) = self.settings.layouts.get(index).cloned() {
                        done.push(tr("{name} was loaded.").replace("{name}", &layout.name));
                        self.apply_layout(layout)?;
                    }
                }
                Err(_) => {
                    let name = (1..)
                        .map(|number| {
                            tr("Layout {number}").replace("{number}", &number.to_string())
                        })
                        .find(|name| {
                            !self
                                .settings
                                .layouts
                                .iter()
                                .any(|layout| layout.name.eq_ignore_ascii_case(name))
                        })
                        .unwrap();
                    self.save_layout(name.clone());
                    done.push(tr("Saved as {name}.").replace("{name}", &name));
                }
            },
            Flow::Backup => {
                if one("backup") == "create" {
                    self.backup(backup::MANUAL)?;
                    done.push(tr("The backup was created."));
                } else {
                    self.backups()?;
                    done.push(tr("The list of backups was opened."));
                }
            }
            Flow::Shortcuts => {
                let shortcuts = &mut self.settings.global_shortcuts;
                for (current, value, text) in [
                    (
                        &mut shortcuts.hide_panels_hotkey,
                        one("hide"),
                        "{keys} shows and hides your panels.",
                    ),
                    (
                        &mut shortcuts.foreground_panels_hotkey,
                        one("front"),
                        "{keys} brings your panels to the front.",
                    ),
                ] {
                    if *current != value {
                        done.push(tr(text).replace("{keys}", &shown_shortcut(&value)));
                        *current = value;
                    }
                }
                if !done.is_empty() {
                    self.register_hotkeys();
                    self.reset_page(SHORTCUTS);
                    self.changed();
                }
            }
            Flow::Start => {
                self.apply_startup(one("startup") == "yes", &mut done)?;
                let close = one("close");
                if !self.settings.close_behavior.eq_ignore_ascii_case(&close) {
                    done.push(tr(if close == "Exit" {
                        "The X of the main window ends the program."
                    } else {
                        "The X of the main window keeps the program running."
                    }));
                    self.settings.close_behavior = close;
                }
                let updates = one("updates") == "yes";
                if updates != self.settings.auto_check_updates {
                    self.settings.auto_check_updates = updates;
                    self.configure_updates();
                    done.push(tr(if updates {
                        "Updates are installed automatically."
                    } else {
                        "Updates are no longer installed automatically."
                    }));
                }
                self.reset_page(GENERAL);
                self.changed();
            }
            Flow::Language => {
                let language = one("language");
                if language != self.settings.language {
                    self.settings.language = language;
                    self.reset_page(GENERAL);
                    self.relabel();
                    self.changed();
                    done.push(tr("The language was changed."));
                }
            }
        }
        Ok(done)
    }

    fn panel_position(&self, id: &str) -> Option<usize> {
        self.settings
            .windows
            .iter()
            .position(|panel| panel.panel_id == id)
    }
    fn panel_window(&self, id: &str) -> Option<usize> {
        self.windows
            .iter()
            .find(|(_, window)| window.id == id)
            .map(|(hwnd, _)| *hwnd)
    }
    /// Settings pages are built once. Drop one that would show old values.
    fn reset_page(&self, command: u16) {
        unsafe {
            DestroyWindow(control(self.main, dashboard::form_id(command)));
        }
    }
    fn reset_design_page(&self) {
        self.reset_page(THEMES);
    }
    fn refresh_sort_rules(&self) {
        sort_rules::refresh(
            control(self.main, dashboard::form_id(AUTO_SORT)),
            &self.settings.desktop_auto_sort,
        );
    }
    fn apply_palette(&mut self, name: &str, done: &mut Vec<String>) {
        let Some((name, colors)) = design::PALETTES.iter().find(|(known, _)| *known == name) else {
            return;
        };
        let mut draft = self.settings.clone();
        let theme = &mut draft.appearance;
        let mut changed = false;
        for (current, value) in [
            &mut theme.background_color,
            &mut theme.header_color,
            &mut theme.text_color,
            &mut theme.muted_text_color,
            &mut theme.accent_color,
        ]
        .into_iter()
        .zip(colors)
        {
            changed |= !current.eq_ignore_ascii_case(value);
            *current = (*value).into();
        }
        if changed {
            self.save_design(draft);
            self.reset_design_page();
            done.push(tr("Colors: {name}").replace("{name}", &tr(name)));
        }
    }
    fn apply_startup(&mut self, enabled: bool, done: &mut Vec<String>) -> Result<(), String> {
        if enabled == self.settings.start_with_windows {
            return Ok(());
        }
        // Tests must not register the test program for the next sign-in.
        if self.smoke.is_none() {
            shell::startup(enabled)?;
        }
        self.settings.start_with_windows = enabled;
        self.reset_page(GENERAL);
        self.changed();
        done.push(tr(if enabled {
            "The program starts together with Windows."
        } else {
            "The program no longer starts together with Windows."
        }));
        Ok(())
    }
    fn apply_tidy(&mut self, answer: &str, done: &mut Vec<String>) -> Result<(), String> {
        let automatic = answer == "always";
        if automatic != self.settings.desktop_auto_sort.auto_sort_enabled {
            self.settings.desktop_auto_sort.auto_sort_enabled = automatic;
            self.configure();
            self.changed();
            self.refresh_sort_rules();
            done.push(tr(if automatic {
                "New files on the desktop are sorted automatically."
            } else {
                "Automatic sorting is off."
            }));
        }
        if answer != "no" {
            self.sort_desktop()?;
            done.push(tr("The desktop is being tidied up."));
        }
        Ok(())
    }
    fn create_panels(
        &mut self,
        paths: &[String],
        view: &str,
        done: &mut Vec<String>,
    ) -> Result<(), String> {
        let pictures = introduction::places()
            .into_iter()
            .find(|place| place.caption == "Pictures")
            .map(|place| place.path);
        let mut panels = Vec::new();
        for path in paths {
            let existing = self.settings.windows.iter().find(|panel| {
                panel
                    .tabs
                    .iter()
                    .flatten()
                    .any(|tab| !tab.pinned() && tab.folder_path.eq_ignore_ascii_case(path))
            });
            if let Some(panel) = existing {
                done.push(tr("{name} already has a panel.").replace("{name}", &panel.panel_title));
                continue;
            }
            let mut panel = Panel::folder(Path::new(path));
            panel.panel_title = place_name(path);
            let tab = &mut panel.tabs.as_mut().unwrap()[0];
            tab.tab_name = panel.panel_title.clone();
            tab.view_mode = if pictures.as_deref() == Some(Path::new(path)) {
                "photos"
            } else {
                view
            }
            .into();
            done.push(tr("New panel: {name}").replace("{name}", &panel.panel_title));
            panels.push(panel);
        }
        self.add_panels(panels)
    }
    /// Opens panels on free places and shows them in front until the page closes.
    fn add_panels(&mut self, panels: Vec<Panel>) -> Result<(), String> {
        if panels.is_empty() {
            return Ok(());
        }
        if self.hidden {
            self.toggle();
        }
        let s = |value| chrome::scale(self.main, value);
        let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
        info.cbSize = std::mem::size_of_val(&info) as u32;
        let mut main = RECT::default();
        let taken: Vec<_> = unsafe {
            GetMonitorInfoW(
                MonitorFromWindow(self.main, MONITOR_DEFAULTTONEAREST),
                &mut info,
            );
            GetWindowRect(self.main, &mut main);
            self.windows
                .keys()
                .filter(|hwnd| IsWindowVisible(**hwnd as _) != 0)
                .map(|hwnd| {
                    let mut area = RECT::default();
                    GetWindowRect(*hwnd as _, &mut area);
                    area
                })
                .collect()
        };
        let gap = s(12);
        let places = free_places(info.rcWork, (s(440), s(300)), gap, &taken, panels.len());
        // Give way if the main window covers the new panels and has room elsewhere.
        let width = main.right - main.left;
        let moved = RECT {
            left: info.rcWork.left + gap,
            right: info.rcWork.left + gap + width,
            ..main
        };
        if unsafe { IsZoomed(self.main) } == 0
            && places.iter().any(|place| overlaps(*place, main))
            && !places.iter().any(|place| overlaps(*place, moved))
        {
            unsafe {
                SetWindowPos(
                    self.main,
                    null_mut(),
                    moved.left,
                    moved.top,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
        for (mut panel, place) in panels.into_iter().zip(places) {
            panel.left = place.left as f64;
            panel.top = place.top as f64;
            panel.width = (place.right - place.left) as f64;
            panel.height = (place.bottom - place.top) as f64;
            panel.expanded_height = panel.height;
            panel.normalize();
            let id = panel.panel_id.clone();
            self.settings.windows.push(panel.clone());
            self.open_panel(&panel)?;
            if let Some(hwnd) = self.panel_window(&id) {
                unsafe {
                    SetWindowPos(
                        hwnd as _,
                        HWND_TOP,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
            }
        }
        unsafe {
            SetWindowPos(
                self.main,
                HWND_TOP,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
        self.configure();
        self.changed();
        Ok(())
    }
    fn adjust_panel(
        &mut self,
        answers: &HashMap<&'static str, Vec<String>>,
        done: &mut Vec<String>,
    ) -> Result<(), String> {
        let one = |key: &str| {
            answers
                .get(key)
                .and_then(|values| values.first())
                .cloned()
                .unwrap_or_default()
        };
        let (Some(index), Some(hwnd)) = (
            self.panel_position(&one("panel")),
            self.panel_window(&one("panel")),
        ) else {
            return Ok(());
        };
        self.restore_hover(hwnd);
        self.capture_geometry();
        let panel = &mut self.settings.windows[index];
        let options = panel_options::Options::read(panel);
        let (hover, locked) = (one("fold") == "hover", one("lock") == "yes");
        let tab = panel.active_mut();
        let changed = tab.view_mode != one("view")
            || tab.open_items_on_single_click != (one("click") == "single")
            || options.hover != hover
            || (options.movement == "locked") != locked;
        if !changed {
            return Ok(());
        }
        tab.view_mode = one("view");
        tab.open_items_on_single_click = one("click") == "single";
        if options.hover != hover {
            set_option(panel, "ExpandOnHover", serde_json::Value::Bool(hover));
        }
        if (options.movement == "locked") != locked {
            set_option(
                panel,
                "MovementMode",
                if locked { "locked" } else { "titlebar" }.into(),
            );
        }
        let fold = options.hover != hover && panel.is_collapsed != hover;
        done.push(tr("{name} was adjusted.").replace("{name}", &panel.panel_title));
        // The same steps as after saving the panel settings.
        self.apply_panel_theme(hwnd);
        self.tabs(hwnd);
        if fold {
            self.set_panel_collapsed(hwnd, hover);
        }
        self.configure();
        self.refresh(hwnd);
        self.changed();
        Ok(())
    }
}
fn set_option(panel: &mut Panel, key: &str, value: serde_json::Value) {
    panel
        .extra
        .retain(|known, _| !known.eq_ignore_ascii_case(key));
    panel.extra.insert(key.into(), value.clone());
    let tab = &mut panel.active_mut().extra;
    tab.retain(|known, _| !known.eq_ignore_ascii_case(key));
    tab.insert(key.into(), value);
}
/// The name Windows shows for a personal folder, otherwise the folder name.
fn place_name(path: &str) -> String {
    introduction::places()
        .into_iter()
        .find(|place| place.path == Path::new(path))
        .map_or_else(|| folder_name(path), |place| tr(place.caption))
}
