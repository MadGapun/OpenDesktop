//! Released versions of this edition to switch to, and the copies of earlier
//! versions that every update leaves on this computer.
use super::*;

/// The first release of this edition. Earlier versions belong to the original.
const FIRST: Version = Version::new(2, 3, 100);
/// Saved versions in addition to the installed one.
const KEEP: usize = 3;
const LIST: &str = "https://api.github.com/repos/MadGapun/OpenDesktop/releases?per_page=100";

#[derive(Serialize, Deserialize)]
struct Saved {
    sha256: String,
    saved: u64,
}
pub struct Entry {
    pub version: String,
    /// A verified copy exists on this computer, no download is needed.
    pub saved: bool,
    release: Option<Release>,
}
pub struct List {
    /// Newest first, without the installed version.
    pub entries: Vec<Entry>,
    /// Why the releases could not be loaded. Saved versions are listed anyway.
    pub error: Option<String>,
    newest: Option<Version>,
}
impl List {
    /// True if automatic updates would replace this version again.
    pub fn outdated(&self, chosen: &str) -> bool {
        version(chosen).is_ok_and(|chosen| self.newest.as_ref().is_some_and(|v| *v > chosen))
    }
}

fn ours(value: &str) -> Option<Version> {
    let version = version(value).ok()?;
    (version.pre.is_empty()
        && version.build.is_empty()
        && version >= FIRST
        && version.patch >= FIRST.patch)
        .then_some(version)
}
fn directory(root: &Path, version: &Version) -> PathBuf {
    root.join("Versions").join(version.to_string())
}
fn details(directory: &Path) -> Result<Saved, String> {
    json(&read_limited(
        &directory.join("version.json"),
        METADATA_LIMIT,
    )?)
}
fn executable(directory: &Path) -> Result<Vec<u8>, String> {
    let details = details(directory)?;
    let bytes = read_limited(&directory.join("DesktopPlus.exe"), PACKAGE_LIMIT)?;
    if hash(&bytes) != details.sha256 {
        return Err("Saved version checksum verification failed.".into());
    }
    validate_pe(&bytes)?;
    Ok(bytes)
}
fn saved(root: &Path) -> Vec<Version> {
    fs::read_dir(root.join("Versions"))
        .into_iter()
        .flatten()
        .filter_map(|entry| ours(entry.ok()?.file_name().to_str()?))
        .collect()
}

/// Saves the program and its settings before another version replaces it.
pub(super) fn keep(
    root: &Path,
    current: &str,
    executable: &[u8],
    settings: &[u8],
) -> Result<(), String> {
    let Some(version) = ours(current) else {
        return Ok(()); // Development builds are not versions to return to.
    };
    let directory = directory(root, &version);
    let details = Saved {
        sha256: hash(executable),
        saved: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64,
    };
    for (name, bytes) in [
        ("DesktopPlus.exe", executable),
        ("settings.json", settings),
        (
            "version.json",
            &serde_json::to_vec(&details).map_err(|e| e.to_string())?,
        ),
    ] {
        config::atomic_write(&directory.join(name), bytes)
            .map_err(|e| format!("Cannot save the installed version: {e}"))?;
    }
    let mut others: Vec<_> = saved(root)
        .into_iter()
        .filter(|other| *other != version)
        .collect();
    others.sort_by_key(|other| {
        let saved = details_time(root, other);
        std::cmp::Reverse((saved, other.clone()))
    });
    for other in others.iter().skip(KEEP - 1) {
        let _ = fs::remove_dir_all(self::directory(root, other));
    }
    Ok(())
}
fn details_time(root: &Path, version: &Version) -> u64 {
    details(&directory(root, version)).map_or(0, |details| details.saved)
}

pub fn list(root: &Path) -> List {
    list_with(root, env!("DESKTOPPLUS_VERSION"), &http::get)
}
pub(super) fn list_with(
    root: &Path,
    current: &str,
    get: &impl Fn(&str, usize) -> Result<Vec<u8>, String>,
) -> List {
    let (releases, error) =
        match get(LIST, METADATA_LIMIT).and_then(|bytes| json::<Vec<Release>>(&bytes)) {
            Ok(releases) => (releases, None),
            Err(error) => (Vec::new(), Some(error)),
        };
    let mut found = std::collections::BTreeMap::new();
    for release in releases {
        if release.draft || release.prerelease {
            continue;
        }
        if let Some(version) = ours(&release.tag_name) {
            found.insert(version, Some(release));
        }
    }
    for version in saved(root) {
        found.entry(version).or_insert(None);
    }
    let current = version(current).ok();
    let newest = found.keys().next_back().cloned().max(current.clone());
    let entries = found
        .into_iter()
        .rev()
        .filter(|(version, _)| Some(version) != current.as_ref())
        .filter_map(|(version, release)| {
            let saved = executable(&directory(root, &version)).is_ok();
            (saved || release.is_some()).then(|| Entry {
                version: version.to_string(),
                saved,
                release,
            })
        })
        .collect();
    List {
        entries,
        error,
        newest,
    }
}

/// Stages the chosen version, from this computer if possible.
pub fn prepare(root: &Path, entry: &Entry) -> Result<Pending, String> {
    let target = std::env::current_exe().map_err(|e| e.to_string())?;
    prepare_with(root, &target, entry, &http::get)
}
pub(super) fn prepare_with(
    root: &Path,
    target: &Path,
    entry: &Entry,
    get: &impl Fn(&str, usize) -> Result<Vec<u8>, String>,
) -> Result<Pending, String> {
    let chosen = ours(&entry.version).ok_or("This version cannot be installed.")?;
    let bytes = match (executable(&directory(root, &chosen)), &entry.release) {
        (Ok(bytes), _) => bytes,
        (Err(_), Some(release)) => download(release, get)?,
        (Err(error), None) => return Err(error),
    };
    let mut pending = stage(root, target, chosen.to_string(), &bytes)?;
    pending.chosen = true;
    Ok(pending)
}
