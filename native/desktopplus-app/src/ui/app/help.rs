//! The page "Help and about", the F1 key and problem reports.
use super::*;
use crate::about::{self, GuidePage};
use form::Input;

const REPORT: u16 = 20;
const CHANGES: u16 = 21;
const PUBLISHER: u16 = 22;
const ORIGINAL_AUTHOR: u16 = 23;
const ORIGINAL: u16 = 24;
const LICENSE: u16 = 25;
const SUPPORT: u16 = 26;
const PROJECT: u16 = 27;

#[cfg(test)]
#[path = "help_tests.rs"]
mod tests;

pub(super) fn fields() -> Vec<Input> {
    vec![
        Input::Action("Open guide (F1)".into(), GUIDE),
        Input::Action("Report a problem…".into(), REPORT),
        Input::Action("What is new?".into(), CHANGES),
        Input::Note("Published by MadGapun, free of charge and without warranty.".into()),
        Input::Note("The original was designed and written by Koala280.".into()),
        Input::Action("MadGapun, publisher of this edition".into(), PUBLISHER),
        Input::Action("Koala280, creator of the original".into(), ORIGINAL_AUTHOR),
        Input::Action("The original project".into(), ORIGINAL),
        Input::Action("Project page of this edition".into(), PROJECT),
        Input::Action("MIT license".into(), LICENSE),
        Input::Action("Buy MadGapun a coffee (voluntary)".into(), SUPPORT),
    ]
}
/// The wiki page for a page of the main window, or for a panel.
fn guide_page(page: Option<u16>) -> GuidePage {
    let (german, english) = match page {
        None => ("Dateien", "Files"),
        Some(OVERVIEW | ARRANGE) => ("Panels", "Arranging-panels"),
        Some(INTRODUCTION) => ("Erste-Schritte", "First-steps"),
        Some(ASSISTANT) => ("Assistent", "Assistant"),
        Some(AUTO_SORT) => ("Sortierregeln", "Sort-rules"),
        Some(GENERAL) => ("Allgemein", "General"),
        Some(THEMES) => ("Aussehen", "Appearance"),
        Some(SHORTCUTS) => ("Tastenkürzel", "Keyboard-shortcuts"),
        Some(_) => ("", "Guide"),
    };
    GuidePage { german, english }
}
/// F1 opens the guide. Holding the key down opens it only once.
pub(super) fn is_help_key(message: &MSG) -> bool {
    message.message == WM_KEYDOWN
        && message.wParam == VK_F1 as usize
        && message.lParam & (1 << 30) == 0
}
fn address(action: u16) -> Option<&'static str> {
    Some(match action {
        CHANGES => about::CHANGES,
        PUBLISHER => about::PUBLISHER,
        ORIGINAL_AUTHOR => about::ORIGINAL_AUTHOR,
        ORIGINAL => about::ORIGINAL,
        PROJECT => about::PROJECT,
        LICENSE => about::LICENSE,
        SUPPORT => about::SUPPORT,
        _ => return None,
    })
}

impl App {
    pub(super) fn open_guide(&self, hwnd: usize) -> Result<(), String> {
        let page = (hwnd == self.main as usize).then(|| dashboard::active(self.main));
        let address = about::guide(&self.settings.language, guide_page(page));
        shell::open(self.main, Path::new(&address))
    }
    pub(super) fn help_action(&self, action: u16) -> Result<(), String> {
        if let Some(address) = address(action) {
            return shell::open(self.main, Path::new(address));
        }
        match action {
            GUIDE => self.open_guide(self.main as usize),
            REPORT => self.report_problem(),
            _ => Ok(()),
        }
    }
    fn report_problem(&self) -> Result<(), String> {
        if !confirm(
            self.main,
            "A form on GitHub opens in your browser. Only the versions of this program and of Windows are filled in. Nothing is sent before you submit it.\n\nYou need a free GitHub account, and everyone can read the report. Please leave out private details such as names and folders.\n\nOpen the form now?",
        ) {
            return Ok(());
        }
        let version = format!("{} {}", crate::APP_NAME, env!("DESKTOPPLUS_VERSION"));
        let address = about::report(&version, &about::windows_version());
        shell::open(self.main, Path::new(&address))
    }
}
