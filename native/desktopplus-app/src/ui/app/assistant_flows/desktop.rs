//! The topic that puts the icons of the desktop into pinned lists, which makes them
//! disappear from the desktop.
use super::*;
use crate::desktop_icons::{Icon, Kind};

/// The summary has room for one line per panel.
const LIMIT: usize = 6;

struct Group {
    id: &'static str,
    title: &'static str,
    hint: &'static str,
    icon: &'static str,
    kinds: &'static [Kind],
}
#[rustfmt::skip]
const GROUPS: &[Group] = &[
    Group { id: "programs", title: "Programs", hint: "Shortcuts to programs", icon: "\u{e71d}", kinds: &[Kind::Program] },
    Group { id: "games", title: "Games", hint: "Recognized by where they are installed", icon: "\u{e7fc}", kinds: &[Kind::Game] },
    Group { id: "websites", title: "Websites", hint: "Shortcuts to pages on the internet", icon: "\u{e774}", kinds: &[Kind::Website] },
    Group { id: "documents", title: "Files and folders", hint: "Everything that is not a program", icon: "\u{e8b7}", kinds: &[Kind::File, Kind::Folder] },
    Group { id: "work", title: "Work", hint: "You choose the icons yourself", icon: "\u{e821}", kinds: &[] },
    Group { id: "private", title: "Private", hint: "You choose the icons yourself", icon: "\u{e77b}", kinds: &[] },
];
const EVERYTHING: &str = "Desktop icons";
/// Existing lists that are offered in addition.
const LISTS: [&str; 8] = [
    "list-0", "list-1", "list-2", "list-3", "list-4", "list-5", "list-6", "list-7",
];

/// A panel that receives icons.
struct Target {
    key: &'static str,
    title: String,
    /// An existing pinned list with this name gets the icons.
    panel: Option<String>,
}
fn list_named(settings: &Settings, title: &str) -> Option<String> {
    lists(settings)
        .find(|panel| panel.panel_title.eq_ignore_ascii_case(title))
        .map(|panel| panel.panel_id.clone())
}
fn lists(settings: &Settings) -> impl Iterator<Item = &Panel> {
    settings
        .windows
        .iter()
        .filter(|panel| panel.active().pinned())
}
fn everything(settings: &Settings) -> Target {
    let title = tr(EVERYTHING);
    Target {
        key: "icons",
        panel: list_named(settings, &title),
        title,
    }
}
fn targets(settings: &Settings) -> Vec<Target> {
    let mut result: Vec<_> = GROUPS
        .iter()
        .map(|group| {
            let title = tr(group.title);
            Target {
                key: group.id,
                panel: list_named(settings, &title),
                title,
            }
        })
        .collect();
    let others: Vec<_> = lists(settings)
        .filter(|panel| {
            !result
                .iter()
                .any(|target| target.panel.as_ref() == Some(&panel.panel_id))
        })
        .zip(LISTS)
        .map(|(panel, key)| Target {
            key,
            title: panel.panel_title.clone(),
            panel: Some(panel.panel_id.clone()),
        })
        .collect();
    result.extend(others);
    result
}

fn split_question() -> Question {
    Question {
        key: "split",
        label: "Division",
        title: tr("One panel or several?"),
        hint: tr("They move into panels and disappear from the desktop."),
        why: tr(
            "You still open everything as usual, just from the panel. In the panel, right-click an icon to put it back on the desktop. If you remove a panel, all its icons return by themselves.",
        ),
        choices: vec![
            recommended(choice(
                "groups",
                "Several panels",
                "Such as programs and games",
                "\u{f0e2}",
            )),
            choice(
                "one",
                "One panel",
                "All icons together or only some",
                "\u{e71d}",
            ),
        ],
        default: vec!["groups".into()],
        ..Question::default()
    }
}
fn groups_question(targets: &[Target], icons: &[Icon]) -> Question {
    let choices: Vec<_> = targets
        .iter()
        .map(|target| {
            let group = GROUPS.iter().find(|group| group.id == target.key);
            Choice {
                value: target.key.into(),
                title: target.title.clone(),
                hint: tr(match group {
                    Some(group) if target.panel.is_none() => group.hint,
                    _ => "You already have this panel",
                }),
                icon: group.map_or("\u{e718}", |group| group.icon),
                colors: None,
            }
        })
        .collect();
    Question {
        key: "groups",
        label: "Panels",
        title: tr("Which panels do you want for them?"),
        hint: tr("Choose up to six. Next, you choose the icons for each one."),
        why: tr(
            "I have preselected what suits the icons on your desktop. You can rename every panel later.",
        ),
        default: GROUPS
            .iter()
            .filter(|group| icons.iter().any(|icon| group.kinds.contains(&icon.kind)))
            .map(|group| group.id.into())
            .collect(),
        choices,
        multiple: true,
        limit: LIMIT,
        ..Question::default()
    }
}
/// Whether an icon is suggested for a group. Games are programs, too.
fn suits(key: &str, icon: &Icon, chosen: &[String]) -> bool {
    let has = |id: &str| {
        GROUPS
            .iter()
            .any(|group| group.id == id && group.kinds.contains(&icon.kind))
    };
    key == "icons"
        || has(key)
        || key == "programs" && icon.kind == Kind::Game && !chosen.iter().any(|id| id == "games")
}
fn icons_question(target: &Target, icons: &[&Icon], chosen: &[String]) -> Question {
    // Suggested icons come first, so nobody has to search for them.
    let (mut sorted, others): (Vec<&Icon>, Vec<&Icon>) = icons
        .iter()
        .partition(|icon| suits(target.key, icon, chosen));
    let default = sorted.iter().map(|icon| value(icon)).collect();
    sorted.extend(others);
    Question {
        key: target.key,
        name: target.title.clone(),
        title: tr("Icons for {name}").replace("{name}", &shortened(&target.title)),
        hint: tr("Selected icons move into this panel. All others stay on the desktop."),
        why: tr(
            "Click an icon to select it or to leave it out. An icon goes into one panel only, so the next panels no longer offer it.",
        ),
        choices: sorted
            .into_iter()
            .map(|icon| {
                let (kind, symbol) = match icon.kind {
                    Kind::Program => ("Program", "\u{e71d}"),
                    Kind::Game => ("Game", "\u{e7fc}"),
                    Kind::Website => ("Website", "\u{e774}"),
                    Kind::Folder => ("Folder", "\u{e8b7}"),
                    Kind::File => ("File", "\u{e8a5}"),
                };
                let kind = tr(kind);
                Choice {
                    value: value(icon),
                    title: icon.name.clone(),
                    hint: if icon.shared {
                        tr("{kind}, for all users").replace("{kind}", &kind)
                    } else {
                        kind
                    },
                    icon: symbol,
                    colors: None,
                }
            })
            .collect(),
        default,
        multiple: true,
        optional: true,
        whole: true,
        ..Question::default()
    }
}
/// The heading has one line, a name can be longer.
fn shortened(name: &str) -> String {
    if name.chars().count() <= 20 {
        return name.into();
    }
    let start: String = name.chars().take(19).collect();
    format!("{}…", start.trim_end())
}
fn value(icon: &Icon) -> String {
    icon.path.to_string_lossy().into_owned()
}
fn fold_question() -> Question {
    Question {
        key: "fold",
        label: "Folding",
        title: tr("Should the panel always be open?"),
        hint: tr("A folded panel shows only its title. This applies to new panels."),
        why: tr(
            "Folded panels save space. The panel unfolds when you point at it and folds again when you leave.",
        ),
        choices: vec![
            recommended(choice(
                "hover",
                "Folded",
                "Unfolds when you point at it",
                "\u{e73f}",
            )),
            choice(
                "open",
                "Always open",
                "You see all icons at once",
                "\u{e740}",
            ),
        ],
        default: vec!["hover".into()],
        ..Question::default()
    }
}

pub(super) fn questions(settings: &Settings, session: &Session) -> Vec<Question> {
    let icons = session.icons.as_deref().map_or(&[][..], Vec::as_slice);
    if icons.is_empty() {
        return vec![explanation(
            "Your desktop is already tidy",
            "There is no icon that could move into a panel.",
            &[
                (
                    "Recycle Bin and This PC",
                    "Windows hides them under Settings > Personalization > Themes > Desktop icon settings.",
                    "\u{e74d}",
                ),
                (
                    "Put an icon back",
                    "Right-click it in the panel and choose Put back on the desktop.",
                    "\u{e7a7}",
                ),
            ],
        )];
    }
    let split = split_question();
    if session.selected(&split) == ["one"] {
        let target = everything(settings);
        let all: Vec<_> = icons.iter().collect();
        return vec![split, icons_question(&target, &all, &[]), fold_question()];
    }
    let targets = targets(settings);
    let groups = groups_question(&targets, icons);
    let chosen = session.selected(&groups);
    let mut result = vec![split, groups];
    let mut left: Vec<_> = icons.iter().collect();
    for target in chosen_targets(targets, &chosen) {
        if left.is_empty() {
            break;
        }
        let question = icons_question(&target, &left, &chosen);
        let taken = session.selected(&question);
        left.retain(|icon| !taken.contains(&value(icon)));
        result.push(question);
    }
    result.push(fold_question());
    result
}
/// Panels without a suggestion come first, before the others take their icons.
fn chosen_targets(targets: Vec<Target>, chosen: &[String]) -> Vec<Target> {
    let mut targets: Vec<_> = targets
        .into_iter()
        .filter(|target| chosen.iter().any(|id| id == target.key))
        .take(LIMIT)
        .collect();
    targets.sort_by_key(|target| {
        GROUPS
            .iter()
            .any(|group| group.id == target.key && !group.kinds.is_empty())
    });
    targets
}

impl App {
    pub(super) fn apply_desktop(
        &mut self,
        answers: &HashMap<&'static str, Vec<String>>,
        done: &mut Vec<String>,
    ) -> Result<(), String> {
        let all = |key: &str| answers.get(key).cloned().unwrap_or_default();
        let targets = if all("split") == ["one"] {
            vec![everything(&self.settings)]
        } else {
            chosen_targets(targets(&self.settings), &all("groups"))
        };
        let hover = all("fold") == ["hover"];
        let mut panels = Vec::new();
        let mut lists = Vec::new();
        let mut shown = Vec::new();
        for target in targets {
            let items: Vec<_> = all(target.key).into_iter().map(PathBuf::from).collect();
            let existing = target.panel.and_then(|id| self.panel_position(&id));
            // Nothing was chosen for the only panel.
            if items.is_empty() && (existing.is_some() || target.key == "icons") {
                continue;
            }
            let tab = if let Some(index) = existing {
                shown.push(index);
                self.settings.windows[index].active().tab_id.clone()
            } else {
                let mut panel = Panel {
                    panel_title: target.title.clone(),
                    panel_type: "List".into(),
                    view_mode: "icons".into(),
                    ..Panel::default()
                };
                panel.normalize();
                if hover {
                    set_option(&mut panel, "ExpandOnHover", serde_json::Value::Bool(true));
                }
                let tab = panel.active().tab_id.clone();
                panels.push(panel);
                tab
            };
            done.push(if items.is_empty() {
                tr("New panel: {name}").replace("{name}", &target.title)
            } else if items.len() == 1 {
                tr("{name}: 1 icon").replace("{name}", &target.title)
            } else {
                tr("{name}: {count} icons")
                    .replace("{count}", &items.len().to_string())
                    .replace("{name}", &target.title)
            });
            if !items.is_empty() {
                lists.push((tab, items));
            }
        }
        // Icons must never disappear into a panel that cannot be seen.
        if self.hidden {
            self.toggle();
        }
        shown.retain(|index| self.settings.windows[*index].hidden());
        self.set_panel_visibility(&shown, true);
        let new: Vec<_> = panels.iter().map(|panel| panel.panel_id.clone()).collect();
        self.add_panels(panels)?;
        if hover {
            for id in new {
                if let Some(hwnd) = self.panel_window(&id) {
                    self.set_panel_collapsed(hwnd, true);
                }
            }
        }
        if !lists.is_empty() {
            self.sort_into_lists(lists);
            done.push(tr("Right-click an icon in a panel to put it back."));
        }
        self.changed();
        Ok(())
    }
}
