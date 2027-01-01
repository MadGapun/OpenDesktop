//! Where help, the imprint and problem reports lead. Every report goes to this
//! edition, never to the original project.
use std::ptr::null_mut;
use windows_sys::Win32::System::Registry::*;

pub const PROJECT: &str = "https://github.com/MadGapun/OpenDesktop";
pub const PUBLISHER: &str = "https://github.com/MadGapun";
pub const ORIGINAL_AUTHOR: &str = "https://github.com/Koala280";
pub const ORIGINAL: &str = "https://github.com/Koala280/OpenDesktop";
pub const CHANGES: &str = "https://github.com/MadGapun/OpenDesktop/blob/madgapun/CHANGELOG.md";
pub const LICENSE: &str = "https://github.com/MadGapun/OpenDesktop/blob/madgapun/LICENSE";
pub const SUPPORT: &str = "https://paypal.me/birzite";

/// A page of docs/wiki in both languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuidePage {
    /// Empty for the start page, which has the address of the wiki itself.
    pub german: &'static str,
    pub english: &'static str,
}

/// The guide is German or English. Every other language, also an imported one,
/// gets the English pages.
pub fn guide(language: &str, page: GuidePage) -> String {
    let page = if language == "de" {
        page.german
    } else {
        page.english
    };
    if page.is_empty() {
        format!("{PROJECT}/wiki")
    } else {
        format!("{PROJECT}/wiki/{}", encode(page))
    }
}

/// A new issue with the form from .github/ISSUE_TEMPLATE/bug_report.yml. The
/// names of the parameters are the ids of its fields.
pub fn report(version: &str, windows: &str) -> String {
    format!(
        "{PROJECT}/issues/new?template=bug_report.yml&app_version={}&windows_version={}",
        encode(version),
        encode(windows)
    )
}

fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

/// For example "Windows 11 24H2 (26100.2605)". Contains nothing personal.
pub fn windows_version() -> String {
    describe(
        registry_text("CurrentBuildNumber").as_deref(),
        registry_text("DisplayVersion").as_deref(),
        registry_number("UBR"),
    )
}

fn describe(build: Option<&str>, release: Option<&str>, revision: Option<u32>) -> String {
    let Some(build) = build.and_then(|build| build.parse::<u32>().ok()) else {
        return "Windows".into();
    };
    // Windows 11 still calls itself Windows 10 in the registry.
    let name = if build >= 22000 { "11" } else { "10" };
    let release = release
        .filter(|release| {
            !release.is_empty() && release.chars().all(|ch| ch.is_ascii_alphanumeric())
        })
        .map(|release| format!(" {release}"))
        .unwrap_or_default();
    let revision = revision
        .map(|revision| format!(".{revision}"))
        .unwrap_or_default();
    format!("Windows {name}{release} ({build}{revision})")
}

const VERSION_KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

fn registry_text(name: &str) -> Option<String> {
    let mut data = [0u16; 64];
    let mut size = std::mem::size_of_val(&data) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            crate::shell::wide(VERSION_KEY).as_ptr(),
            crate::shell::wide(name).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut size,
        )
    };
    let end = data.iter().position(|unit| *unit == 0)?;
    (status == 0).then(|| String::from_utf16_lossy(&data[..end]))
}

fn registry_number(name: &str) -> Option<u32> {
    let mut data = 0u32;
    let mut size = 4u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            crate::shell::wide(VERSION_KEY).as_ptr(),
            crate::shell::wide(name).as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&raw mut data).cast(),
            &mut size,
        )
    };
    (status == 0).then_some(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_contain_only_the_two_versions_and_go_to_this_edition() {
        assert_eq!(
            report("DesktopPlus M 2.3.102", "Windows 11 24H2 (26100.2605)"),
            "https://github.com/MadGapun/OpenDesktop/issues/new?template=bug_report.yml&app_version=DesktopPlus%20M%202.3.102&windows_version=Windows%2011%2024H2%20%2826100.2605%29"
        );
        // An unusual character cannot add another parameter.
        assert!(report("1&title=x#y", "z").contains("app_version=1%26title%3Dx%23y&windows"));
    }
    #[test]
    fn the_report_form_has_the_fields_that_are_filled_in() {
        let form = include_str!("../../../.github/ISSUE_TEMPLATE/bug_report.yml");
        for field in ["app_version", "windows_version"] {
            assert!(form.contains(&format!("id: {field}")), "{field}");
        }
    }
    #[test]
    fn windows_versions_are_named_correctly() {
        assert_eq!(
            describe(Some("26100"), Some("24H2"), Some(2605)),
            "Windows 11 24H2 (26100.2605)"
        );
        assert_eq!(
            describe(Some("19045"), Some("22H2"), None),
            "Windows 10 22H2 (19045)"
        );
        assert_eq!(
            describe(Some("26100"), Some(r"C:\x"), None),
            "Windows 11 (26100)"
        );
        assert_eq!(describe(None, None, None), "Windows");
        assert!(windows_version().starts_with("Windows"));
    }
    #[test]
    fn the_guide_is_german_for_german_and_english_for_all_others() {
        let start = GuidePage {
            german: "",
            english: "Guide",
        };
        let shortcuts = GuidePage {
            german: "Tastenkürzel",
            english: "Keyboard-shortcuts",
        };
        assert_eq!(guide("de", start), format!("{PROJECT}/wiki"));
        assert_eq!(
            guide("de", shortcuts),
            format!("{PROJECT}/wiki/Tastenk%C3%BCrzel")
        );
        for language in ["en", "lv", "fr", "de-own"] {
            assert_eq!(guide(language, start), format!("{PROJECT}/wiki/Guide"));
            assert_eq!(
                guide(language, shortcuts),
                format!("{PROJECT}/wiki/Keyboard-shortcuts")
            );
        }
    }
}
