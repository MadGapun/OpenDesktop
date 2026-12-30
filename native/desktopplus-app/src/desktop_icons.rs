//! The icons on the desktop and what they stand for, so that the assistant can
//! suggest how to group them. Only reads.
use crate::{
    desktop_items::{self, Desktop},
    model::Settings,
    shell, sort, worker,
};
use std::{fs, os::windows::fs::MetadataExt, path::Path, path::PathBuf};
use windows_sys::Win32::UI::Shell::FOLDERID_PublicDesktop;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Program,
    Game,
    Website,
    Folder,
    File,
}
#[derive(Clone, Debug)]
pub struct Icon {
    pub path: PathBuf,
    pub name: String,
    pub kind: Kind,
    pub shared: bool,
}

/// Everything that can move into a panel, sorted by name.
pub fn load(settings: &Settings) -> Vec<Icon> {
    let mut icons = read(settings, &shell::desktop());
    if let Some(shared) = shell::known_folder(&FOLDERID_PublicDesktop) {
        icons.extend(read(settings, &shared));
    }
    icons.sort_by_key(|icon| icon.name.to_lowercase());
    icons
}
fn read(settings: &Settings, desktop: &Path) -> Vec<Icon> {
    let shown = sort::shown_folders(settings);
    fs::read_dir(desktop)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let metadata = entry.metadata().ok()?;
            let shared = desktop_items::desktop_of(&path) == Some(Desktop::Shared);
            // Hidden, system and unfinished files, folders of panels and folders
            // of all users stay, as they do when they are dragged.
            let extension = path
                .extension()
                .map(|value| value.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if metadata.file_attributes() & (2 | 4) != 0
                || matches!(
                    extension.as_str(),
                    "part" | "crdownload" | "partial" | "tmp"
                )
                || metadata.is_dir()
                    && (shared || shown.iter().any(|folder| sort::contains(&path, folder)))
                || shell::switches_layout(&path)
            {
                return None;
            }
            let name = if worker::hidden_extension(&path).is_some() && !metadata.is_dir() {
                path.file_stem()?
            } else {
                path.file_name()?
            };
            Some(Icon {
                name: name.to_string_lossy().into_owned(),
                kind: kind(&path, &extension, metadata.is_dir()),
                path,
                shared,
            })
        })
        .collect()
}

fn kind(path: &Path, extension: &str, folder: bool) -> Kind {
    match extension {
        _ if folder => Kind::Folder,
        "lnk" => shell::shortcut_target(path).map_or(Kind::Program, |target| {
            shortcut_kind(&target.path, &target.arguments, target.folder)
        }),
        "url" => fs::read(path).map_or(Kind::Website, |bytes| {
            // The address itself has only simple characters.
            let bytes: Vec<_> = bytes.into_iter().filter(|byte| *byte != 0).collect();
            address_kind(&String::from_utf8_lossy(&bytes))
        }),
        "exe" | "bat" | "cmd" | "msc" | "appref-ms" => Kind::Program,
        _ => Kind::File,
    }
}
/// Folders and addresses that the usual game stores use.
fn is_game(text: &str) -> bool {
    const FOLDERS: &[&str] = &[
        "\\steamapps\\",
        "\\epic games\\",
        "\\gog games\\",
        "\\gog galaxy\\games\\",
        "\\ubisoft game launcher\\games\\",
        "\\ea games\\",
        "\\origin games\\",
        "\\riot games\\",
        "\\xboxgames\\",
        "\\rockstar games\\",
        "\\games\\",
        "\\spiele\\",
    ];
    const ADDRESSES: &[&str] = &[
        "steam://rungameid",
        "steam://run/",
        "-applaunch",
        "com.epicgames.launcher://apps",
        "uplay://launch",
        "origin://launch",
        "origin2://game",
        "goggalaxy://",
        "/command=rungame",
        "--launch-product=",
        "battlenet://",
        "roblox:",
    ];
    let text = text.to_lowercase().replace('/', "\\");
    FOLDERS.iter().any(|part| text.contains(part))
        || ADDRESSES
            .iter()
            .any(|part| text.contains(&part.replace('/', "\\")))
}
fn shortcut_kind(target: &str, arguments: &str, folder: bool) -> Kind {
    let lower = target.to_lowercase();
    // The stores themselves lie next to their games.
    let store = [
        "\\launcher\\portal\\",
        "epicgameslauncher.exe",
        "\\steam.exe",
    ]
    .iter()
    .any(|part| lower.contains(part));
    if folder {
        Kind::Folder
    } else if is_game(arguments) || !store && is_game(target) {
        Kind::Game
    } else {
        match Path::new(&lower)
            .extension()
            .and_then(|value| value.to_str())
        {
            // Installers and the Microsoft Store give no usable target.
            None
            | Some("exe" | "bat" | "cmd" | "com" | "msc" | "cpl" | "ps1" | "vbs" | "ico" | "lnk") => {
                Kind::Program
            }
            Some(_) => Kind::File,
        }
    }
}
fn address_kind(contents: &str) -> Kind {
    let address = contents
        .lines()
        .find_map(|line| {
            let (key, value) = line.split_once('=')?;
            key.trim().eq_ignore_ascii_case("url").then(|| value.trim())
        })
        .unwrap_or_default()
        .to_lowercase();
    if ["http:", "https:"].iter().any(|s| address.starts_with(s)) || address.is_empty() {
        Kind::Website
    } else if is_game(&address) {
        Kind::Game
    } else {
        // Other programs register addresses of their own.
        Kind::Program
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortcuts_are_told_apart_by_their_target() {
        for (target, arguments, folder, expected) in [
            (
                "C:\\Program Files\\Editor\\editor.exe",
                "",
                false,
                Kind::Program,
            ),
            ("", "", false, Kind::Program),
            ("C:\\Installer\\{1}\\Icon.ico", "", false, Kind::Program),
            (
                "D:\\SteamLibrary\\steamapps\\common\\Space\\space.exe",
                "",
                false,
                Kind::Game,
            ),
            (
                "C:\\Program Files (x86)\\Steam\\steam.exe",
                "",
                false,
                Kind::Program,
            ),
            (
                "C:\\Program Files (x86)\\Steam\\steam.exe",
                "-applaunch 10",
                false,
                Kind::Game,
            ),
            (
                "C:\\Program Files (x86)\\Epic Games\\Launcher\\Portal\\Binaries\\Win32\\EpicGamesLauncher.exe",
                "",
                false,
                Kind::Program,
            ),
            (
                "C:\\Program Files\\Epic Games\\Farm\\farm.exe",
                "",
                false,
                Kind::Game,
            ),
            ("D:\\Daten\\Projekt.v2", "", true, Kind::Folder),
            ("D:\\Daten\\Liste.xlsx", "", false, Kind::File),
        ] {
            assert_eq!(
                shortcut_kind(target, arguments, folder),
                expected,
                "{target} {arguments}"
            );
        }
        for (contents, expected) in [
            (
                "[InternetShortcut]\r\nURL=https://example.org/games/\r\n",
                Kind::Website,
            ),
            (
                "[InternetShortcut]\nIconFile=C:\\x.ico\nurl=steam://rungameid/10",
                Kind::Game,
            ),
            (
                "URL=com.epicgames.launcher://apps/x?action=launch",
                Kind::Game,
            ),
            ("URL=ms-settings:display", Kind::Program),
        ] {
            assert_eq!(address_kind(contents), expected, "{contents}");
        }
    }
    #[test]
    fn only_items_that_can_move_are_listed() {
        let root = std::env::temp_dir().join(crate::model::new_id());
        for name in ["Fotos", "Gezeigt"] {
            fs::create_dir_all(root.join(name)).unwrap();
        }
        for name in ["desktop.crdownload", "Liste.txt"] {
            fs::write(root.join(name), "x").unwrap();
        }
        fs::write(
            root.join("Seite.url"),
            "[InternetShortcut]\r\nURL=https://example.org",
        )
        .unwrap();
        let settings = Settings {
            windows: vec![crate::model::Panel::folder(&root.join("Gezeigt"))],
            ..Settings::default()
        };
        let mut found: Vec<_> = read(&settings, &root)
            .into_iter()
            .map(|icon| (icon.name, icon.kind))
            .collect();
        found.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            found,
            [
                ("Fotos".to_owned(), Kind::Folder),
                ("Liste.txt".to_owned(), Kind::File),
                ("Seite".to_owned(), Kind::Website),
            ]
        );
        let _ = fs::remove_dir_all(root);
    }
}
