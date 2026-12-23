use super::*;
use std::os::windows::fs::OpenOptionsExt;
use std::{cell::RefCell, collections::HashMap, io::Write};
use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS;

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path =
            std::env::temp_dir().join(format!("desktopplus-update-{}", crate::model::new_id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn executable() -> Vec<u8> {
    let mut bytes = vec![0; 512];
    bytes[..2].copy_from_slice(b"MZ");
    bytes[0x3c..0x40].copy_from_slice(&64u32.to_le_bytes());
    bytes[64..68].copy_from_slice(b"PE\0\0");
    let machine: u16 = match runtime() {
        "win-x64" => 0x8664,
        "win-arm64" => 0xaa64,
        _ => 0x14c,
    };
    bytes[68..70].copy_from_slice(&machine.to_le_bytes());
    let magic: u16 = if runtime() == "win-x86" { 0x10b } else { 0x20b };
    bytes[88..90].copy_from_slice(&magic.to_le_bytes());
    bytes
}
fn package(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}
fn release(package: Vec<u8>) -> HashMap<String, Vec<u8>> {
    let name = format!("DesktopPlus-2.1.0-{}-portable.zip", runtime());
    let files = [
        ("release-manifest.json".into(), format!("\u{feff}{{\"version\":\"2.1.0\",\"runtimeIdentifier\":\"{}\",\"implementation\":\"Rust / Win32\",\"configuration\":\"Release\"}}", runtime()).into_bytes()),
        ("SHA256SUMS.txt".into(), format!("\u{feff}{} *{name}\r\n", hash(&package)).into_bytes()),
        (name, package),
    ];
    let mut responses = HashMap::new();
    let assets: Vec<_> = files
        .into_iter()
        .map(|(name, bytes)| {
            let url = format!("{}v2.1.0/{name}", ASSET_ROOTS[0]);
            responses.insert(url.clone(), bytes);
            serde_json::json!({"name":name,"browser_download_url":url})
        })
        .collect();
    responses.insert(
        API.into(),
        serde_json::to_vec(&serde_json::json!({
            "tag_name":"v2.1.0", "draft":false, "prerelease":false, "assets":assets,
        }))
        .unwrap(),
    );
    responses
}

#[test]
fn versions_never_downgrade_or_install_prereleases_or_build_metadata_only_changes() {
    assert!(newer("2.9.0", "v2.10.0").unwrap());
    assert!(newer("2.1.0-beta.1", "2.1.0").unwrap());
    for (current, remote) in [
        ("2.0.0", "1.6.13"),
        ("2.0.0", "2.0.0"),
        ("2.0.0", "2.1.0-beta.1"),
        ("2.0.0+local", "2.0.0+release"),
    ] {
        assert!(!newer(current, remote).unwrap());
    }
    assert!(newer("invalid", "2.1.0").is_err());
    assert!(newer("2.0.0", "../../2.1.0").is_err());
}
#[test]
fn imports_and_persists_the_real_update_preference() {
    assert!(!Settings::default().auto_check_updates);
    for key in ["AutoCheckUpdates", "autoCheckUpdates", "autocheckupdates"] {
        let settings = config::parse(&format!("{{\"{key}\":true}}")).unwrap();
        assert!(settings.auto_check_updates);
        assert!(!settings.extra.contains_key(key));
        let saved = serde_json::to_value(settings).unwrap();
        assert_eq!(saved["AutoCheckUpdates"], true);
    }
    assert!(
        !config::parse(r#"{"AutoCheckUpdates":null}"#)
            .unwrap()
            .auto_check_updates
    );
}
#[test]
fn verifies_stages_caches_and_rechecks_the_downloaded_binary() {
    let fixture = Fixture::new();
    let target = fixture.0.join("installed.exe");
    let bytes = executable();
    let responses = release(package(&[
        ("DesktopPlus.exe", &bytes),
        ("../escape.txt", b"never extracted"),
    ]));
    let requests = RefCell::new(Vec::new());
    let get = |url: &str, _: usize| {
        requests.borrow_mut().push(url.to_owned());
        responses
            .get(url)
            .cloned()
            .ok_or_else(|| "Unexpected URL".into())
    };
    let pending = check_and_stage(&fixture.0, &target, "2.0.0", false, &get)
        .unwrap()
        .unwrap();
    let staged = pending.verify(&fixture.0).unwrap();
    assert_eq!(fs::read(&staged).unwrap(), bytes);
    assert!(!fixture.0.join("escape.txt").exists());
    assert!(!fixture.0.join("pending.json").exists()); // UI decides whether to opt in.
    remember(&fixture.0, &pending).unwrap();
    requests.borrow_mut().clear();
    let cached = check_and_stage(&fixture.0, &target, "2.0.0", false, &get)
        .unwrap()
        .unwrap();
    assert_eq!(cached.directory, pending.directory);
    assert_eq!(*requests.borrow(), [API]);
    fs::write(&staged, b"tampered").unwrap();
    assert!(pending.verify(&fixture.0).is_err());
    let mut traversal = pending.clone();
    traversal.directory = "../outside".into();
    assert!(traversal.verify(&fixture.0).is_err());
}
#[test]
fn never_installs_releases_of_the_original_project() {
    let fixture = Fixture::new();
    let mut responses = release(package(&[("DesktopPlus.exe", &executable())]));
    let text = String::from_utf8(responses[API].clone())
        .unwrap()
        .replace("/MadGapun/", "/Koala280/");
    responses.insert(API.into(), text.into_bytes());
    let result = check_and_stage(
        &fixture.0,
        &fixture.0.join("installed.exe"),
        "2.0.0",
        false,
        &|url, _| {
            responses
                .get(url)
                .cloned()
                .ok_or_else(|| "Unexpected URL".into())
        },
    );
    assert_eq!(
        result.unwrap_err(),
        "Invalid or ambiguous release asset URL."
    );
}
#[test]
fn corrupt_or_incompatible_releases_never_stage_an_executable() {
    for mode in [
        "checksum",
        "manifest",
        "architecture",
        "debug",
        "url",
        "missing",
        "network",
    ] {
        let fixture = Fixture::new();
        let mut responses = release(package(&[("DesktopPlus.exe", &executable())]));
        let sums = format!("{}v2.1.0/SHA256SUMS.txt", ASSET_ROOTS[0]);
        let manifest = format!("{}v2.1.0/release-manifest.json", ASSET_ROOTS[0]);
        match mode {
            "checksum" => {
                responses.insert(sums, vec![b'0'; 64]);
            }
            "manifest" => {
                responses.insert(manifest, b"{}".to_vec());
            }
            "architecture" | "debug" => {
                let mut value: serde_json::Value = json(&responses[&manifest]).unwrap();
                value[if mode == "debug" {
                    "configuration"
                } else {
                    "runtimeIdentifier"
                }] = "unsupported".into();
                responses.insert(manifest, serde_json::to_vec(&value).unwrap());
            }
            "url" => {
                let text = String::from_utf8(responses[API].clone())
                    .unwrap()
                    .replace("https://github.com/", "https://evil.example/");
                responses.insert(API.into(), text.into_bytes());
            }
            "missing" => {
                responses.remove(&sums);
            }
            _ => {
                responses.clear();
            }
        }
        let result = check_and_stage(
            &fixture.0,
            &fixture.0.join("installed.exe"),
            "2.0.0",
            false,
            &|url, _| {
                responses
                    .get(url)
                    .cloned()
                    .ok_or_else(|| "Network error".into())
            },
        );
        assert!(result.is_err(), "{mode}");
        assert_eq!(fs::read_dir(&fixture.0).unwrap().count(), 0, "{mode}");
    }
}
#[test]
fn old_draft_and_prerelease_metadata_do_not_download_assets() {
    for (tag, draft, prerelease) in [
        ("v1.6.13", false, false),
        ("v3.0.0", true, false),
        ("v3.0.0", false, true),
    ] {
        let fixture = Fixture::new();
        let response = serde_json::to_vec(
            &serde_json::json!({"tag_name":tag,"draft":draft,"prerelease":prerelease,"assets":[]}),
        )
        .unwrap();
        let result = check_and_stage(
            &fixture.0,
            &fixture.0.join("installed.exe"),
            "2.0.0",
            false,
            &|url, _| {
                assert_eq!(url, API);
                Ok(response.clone())
            },
        )
        .unwrap();
        assert!(result.is_none());
        assert_eq!(fs::read_dir(&fixture.0).unwrap().count(), 0);
    }
}
#[test]
fn checksum_requires_an_exact_unique_filename() {
    let digest = "a".repeat(64);
    assert_eq!(
        checksum(&format!("\u{feff}{digest} *app.zip\r\n"), "app.zip").unwrap(),
        digest
    );
    assert!(checksum(&format!("{digest} *other-app.zip"), "app.zip").is_err());
    assert!(checksum(&format!("{digest} *app.zip\n{digest} *app.zip"), "app.zip").is_err());
    assert!(checksum("invalid *app.zip", "app.zip").is_err());
}
#[test]
fn rejects_managed_wrong_architecture_and_non_executable_packages() {
    let mut managed = executable();
    let directory = 64 + 24 + if runtime() == "win-x86" { 96 } else { 112 };
    managed[directory + 14 * 8] = 1;
    assert!(extract_executable(package(&[("DesktopPlus.exe", &managed)])).is_err());
    let mut wrong = executable();
    wrong[68..70].copy_from_slice(&0xffffu16.to_le_bytes());
    assert!(validate_pe(&wrong).is_err());
    for data in [vec![], b"MZ".to_vec(), b"not a PE".to_vec()] {
        assert!(validate_pe(&data).is_err());
    }
    assert!(extract_executable(package(&[("../DesktopPlus.exe", &executable())])).is_err());
}
#[test]
fn replacement_backs_up_and_rolls_back_when_restart_fails() {
    let fixture = Fixture::new();
    let target = fixture.0.join("DesktopPlus.exe");
    let staged = fixture.0.join("staged.exe");
    fs::write(&target, b"previous executable").unwrap();
    fs::write(&staged, b"new executable").unwrap();
    install(&target, &staged, "success", || Ok(())).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"new executable");
    assert_eq!(
        fs::read(target.with_extension("success.previous.exe")).unwrap(),
        b"previous executable"
    );
    fs::write(&staged, b"broken launch").unwrap();
    assert!(install(&target, &staged, "failed", || Err("Launch failed".into())).is_err());
    assert_eq!(fs::read(&target).unwrap(), b"new executable");
}
#[test]
fn only_the_newest_leftovers_of_updates_are_kept() {
    let fixture = Fixture::new();
    let root = fixture.0.join("Updates");
    let target = fixture.0.join("DesktopPlus.exe");
    let days_ago = |path: &Path, days: u64| {
        let time = SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60);
        fs::OpenOptions::new()
            .write(true)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
            .unwrap()
            .set_modified(time)
            .unwrap();
    };
    for (name, days) in [
        ("DesktopPlus.exe", 1),
        ("DesktopPlus.a1.previous.exe", 30),
        ("DesktopPlus.b2.previous.exe", 20),
        ("DesktopPlus.c3.previous.exe", 40),
        ("DesktopPlus.my copy.previous.exe", 90),
        ("Other.a1.previous.exe", 90),
    ] {
        fs::write(fixture.0.join(name), name).unwrap();
        days_ago(&fixture.0.join(name), days);
    }
    for (name, days) in [
        ("a1", 30),
        ("b2", 20),
        ("d4", 0),
        ("e5", 0),
        ("My files", 90),
    ] {
        fs::create_dir_all(root.join(name)).unwrap();
        fs::write(root.join(name).join("job.json"), "{}").unwrap();
        days_ago(&root.join(name), days);
    }
    fs::write(root.join("last-result.txt"), "Installed").unwrap();
    clean(&root, &target);
    let names = |folder: &Path| {
        let mut names: Vec<_> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    };
    assert_eq!(
        names(&fixture.0),
        [
            "DesktopPlus.b2.previous.exe",
            "DesktopPlus.exe",
            "DesktopPlus.my copy.previous.exe",
            "Other.a1.previous.exe",
            "Updates"
        ]
    );
    assert_eq!(names(&root), ["My files", "d4", "e5", "last-result.txt"]);
    // Nothing to clean on a first start.
    clean(&fixture.0.join("missing"), &fixture.0.join("missing/a.exe"));
}
#[test]
fn missing_download_cannot_damage_existing_installation() {
    let fixture = Fixture::new();
    let target = fixture.0.join("DesktopPlus.exe");
    fs::write(&target, b"original").unwrap();
    assert!(
        install(
            &target,
            &fixture.0.join("missing.exe"),
            "missing",
            || panic!("must not launch")
        )
        .is_err()
    );
    assert_eq!(fs::read(&target).unwrap(), b"original");
}

#[test]
fn restart_preserves_default_and_isolated_storage_locations() {
    assert_eq!(restart_settings(&Store::new(None)).unwrap(), None);
    let fixture = Fixture::new();
    let isolated = Store::new(Some(fixture.0.join("settings.json")));
    let restarted = Store::new(restart_settings(&isolated).unwrap());
    assert_eq!(isolated.path, restarted.path);
    assert_eq!(isolated.data, restarted.data);
    let default_override = Store::new(Some(Store::new(None).path));
    assert!(restart_settings(&default_override).unwrap().is_some());
}
#[test]
#[ignore = "Read-only integration check against the public GitHub release API"]
fn live_release_metadata_uses_windows_https() {
    let release: Release = json(&http::get(API, METADATA_LIMIT).unwrap()).unwrap();
    assert!(!release.draft && !release.prerelease);
    assert!(version(&release.tag_name).is_ok());
    assert!(!release.assets.is_empty());
    let sums = http::get(asset(&release, "SHA256SUMS.txt").unwrap(), METADATA_LIMIT).unwrap();
    assert!(!sums.is_empty());
}

/// Releases as the GitHub list returns them, newest first.
fn releases(versions: &[&str]) -> HashMap<String, Vec<u8>> {
    let mut responses = HashMap::new();
    let mut list = Vec::new();
    for version in versions {
        let mut bytes = executable();
        bytes.extend_from_slice(version.as_bytes());
        for (url, body) in release(package(&[("DesktopPlus.exe", &bytes)])) {
            // The checksum covers the package, which only differs in its name.
            let body = if url.ends_with(".zip") {
                body
            } else {
                String::from_utf8(body)
                    .unwrap()
                    .replace("2.1.0", version)
                    .into_bytes()
            };
            if url == API {
                list.push(json::<serde_json::Value>(&body).unwrap());
            } else {
                responses.insert(url.replace("2.1.0", version), body);
            }
        }
    }
    responses.insert(LIST.into(), serde_json::to_vec(&list).unwrap());
    responses
}
const LIST: &str = "https://api.github.com/repos/MadGapun/OpenDesktop/releases?per_page=100";
fn answer(
    responses: &HashMap<String, Vec<u8>>,
) -> impl Fn(&str, usize) -> Result<Vec<u8>, String> + '_ {
    |url, _| {
        responses
            .get(url)
            .cloned()
            .ok_or_else(|| "Unexpected URL".into())
    }
}
fn offline(_: &str, _: usize) -> Result<Vec<u8>, String> {
    Err("Network error".into())
}
fn names(list: &versions::List) -> Vec<(&str, bool)> {
    list.entries
        .iter()
        .map(|entry| (entry.version.as_str(), entry.saved))
        .collect()
}

#[test]
fn lists_only_released_versions_of_this_edition() {
    let fixture = Fixture::new();
    let mut responses = releases(&["2.4.101", "2.4.100", "2.3.101", "2.3.100", "2.4.0", "2.3.0"]);
    let mut list: serde_json::Value = json(&responses[LIST]).unwrap();
    list[0]["draft"] = true.into();
    list[1]["prerelease"] = true.into();
    responses.insert(LIST.into(), serde_json::to_vec(&list).unwrap());
    let list = versions::list_with(&fixture.0, "2.3.101", &answer(&responses));
    assert_eq!(names(&list), [("2.3.100", false)]);
    assert!(list.error.is_none());
    assert!(list.outdated("2.3.100"));
    assert!(!list.outdated("2.3.101"));
}
#[test]
fn a_chosen_older_version_is_downloaded_and_checked_like_an_update() {
    let fixture = Fixture::new();
    let target = fixture.0.join("installed.exe");
    let mut responses = releases(&["2.3.101", "2.3.100"]);
    let list = versions::list_with(&fixture.0, "2.3.101", &answer(&responses));
    let pending =
        versions::prepare_with(&fixture.0, &target, &list.entries[0], &answer(&responses)).unwrap();
    assert_eq!(pending.version, "2.3.100");
    assert!(pending.chosen);
    assert!(
        fs::read(pending.verify(&fixture.0).unwrap())
            .unwrap()
            .ends_with(b"2.3.100")
    );
    let sums = format!("{}v2.3.100/SHA256SUMS.txt", ASSET_ROOTS[0]);
    responses.insert(sums, vec![b'0'; 64]);
    assert!(
        versions::prepare_with(&fixture.0, &target, &list.entries[0], &answer(&responses)).is_err()
    );
}
#[test]
fn a_saved_version_can_be_restored_without_internet() {
    let fixture = Fixture::new();
    let target = fixture.0.join("installed.exe");
    versions::keep(&fixture.0, "2.3.100", &executable(), b"{}").unwrap();
    let list = versions::list_with(&fixture.0, "2.3.101", &offline);
    assert_eq!(names(&list), [("2.3.100", true)]);
    assert_eq!(list.error.as_deref(), Some("Network error"));
    assert!(list.outdated("2.3.100"));
    let pending = versions::prepare_with(&fixture.0, &target, &list.entries[0], &offline).unwrap();
    assert_eq!(
        fs::read(pending.verify(&fixture.0).unwrap()).unwrap(),
        executable()
    );
    // A damaged copy is neither offered nor installed.
    fs::write(
        fixture.0.join("Versions/2.3.100/DesktopPlus.exe"),
        b"damaged",
    )
    .unwrap();
    assert!(versions::prepare_with(&fixture.0, &target, &list.entries[0], &offline).is_err());
    assert!(
        versions::list_with(&fixture.0, "2.3.101", &offline)
            .entries
            .is_empty()
    );
}
#[test]
fn keeps_the_last_three_versions_with_their_settings() {
    let fixture = Fixture::new();
    for number in 100..105 {
        let settings = format!("{{\"number\":{number}}}");
        versions::keep(
            &fixture.0,
            &format!("2.3.{number}"),
            &executable(),
            settings.as_bytes(),
        )
        .unwrap();
    }
    versions::keep(&fixture.0, "0.0.1-dev", &executable(), b"{}").unwrap();
    let list = versions::list_with(&fixture.0, "2.3.105", &offline);
    assert_eq!(
        names(&list),
        [("2.3.104", true), ("2.3.103", true), ("2.3.102", true)]
    );
    assert_eq!(
        fs::read(fixture.0.join("Versions/2.3.102/settings.json")).unwrap(),
        b"{\"number\":102}"
    );
    assert_eq!(fs::read_dir(fixture.0.join("Versions")).unwrap().count(), 3);
}
#[test]
fn a_version_that_did_not_start_is_only_offered_by_a_manual_check() {
    let fixture = Fixture::new();
    let target = fixture.0.join("installed.exe");
    let responses = release(package(&[("DesktopPlus.exe", &executable())]));
    write_failure(
        &fixture.0,
        &Failure {
            version: "2.1.0".into(),
            reported: false,
        },
    );
    let check = |manual| {
        check_and_stage(&fixture.0, &target, "2.0.0", manual, &answer(&responses)).unwrap()
    };
    assert!(check(false).is_none());
    assert!(check(true).is_some());
    assert_eq!(unreported_failure(&fixture.0).as_deref(), Some("2.1.0"));
    assert_eq!(unreported_failure(&fixture.0), None);
    assert!(check(false).is_none());
}
#[test]
fn only_a_program_that_ends_with_an_error_counts_as_failed() {
    let run = |command: &str, ready: bool| {
        let mut child = Command::new("cmd").args(["/c", command]).spawn().unwrap();
        let result = watch(
            &mut child,
            |_| ready,
            Duration::from_millis(300),
            Duration::from_secs(3),
        );
        let _ = child.kill();
        let _ = child.wait();
        result
    };
    assert!(run("exit 3", false).is_err());
    assert!(run("exit 0", false).is_ok());
    assert!(run("ping -n 20 127.0.0.1 >nul", true).is_ok());
    // Still running without a window, for example while it shows a message.
    assert!(run("ping -n 20 127.0.0.1 >nul", false).is_ok());
}
