//! Native release updates. Only a verified, architecture-matched Rust executable
//! is staged. A copied helper replaces it after the owning process has exited.
mod http;
#[cfg(test)]
mod tests;
pub mod versions;

use crate::{
    config::{self, Store},
    model::Settings,
};
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Cursor, Read},
    os::windows::{ffi::OsStrExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant, SystemTime},
};
use windows_sys::Win32::{
    Foundation::*,
    Storage::FileSystem::ReplaceFileW,
    System::Threading::*,
    UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindowThreadProcessId, PostMessageW, SMTO_ABORTIFHUNG,
        SendMessageTimeoutW, WM_NULL,
    },
};

const API: &str = "https://api.github.com/repos/MadGapun/OpenDesktop/releases/latest";
// This edition only updates from its own releases, see FORK.md.
const ASSET_ROOTS: [&str; 1] = ["https://github.com/MadGapun/OpenDesktop/releases/download/"];
const METADATA_LIMIT: usize = 2 * 1024 * 1024;
const SETTINGS_COPY: &str = "settings-before-update.json";
const PACKAGE_LIMIT: usize = 128 * 1024 * 1024;
pub const INTERVAL_MS: u32 = 6 * 60 * 60 * 1000;
pub const RETRY_MS: u32 = 15 * 60 * 1000;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    version: String,
    runtime_identifier: String,
    implementation: String,
    configuration: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pending {
    pub version: String,
    directory: String,
    sha256: String,
    target: PathBuf,
    /// Picked by hand in the version list, so it may be older.
    #[serde(default)]
    chosen: bool,
}
/// A version that ended with an error right after its installation.
#[derive(Serialize, Deserialize)]
struct Failure {
    version: String,
    reported: bool,
}
#[derive(Serialize, Deserialize)]
struct Job {
    pending: Pending,
    parent: u32,
    original_sha256: String,
    settings: Option<PathBuf>,
    startup: bool,
}
pub struct ResultMessage {
    pub manual: bool,
    pub result: Result<Option<Pending>, String>,
}
#[derive(Default)]
pub struct Updater {
    receiver: Option<Receiver<ResultMessage>>,
    pub status: String,
}
impl Updater {
    pub fn start(&mut self, hwnd: usize, root: PathBuf, manual: bool) -> Result<bool, String> {
        if self.receiver.is_some() {
            return Ok(false);
        }
        let target = std::env::current_exe().map_err(|e| e.to_string())?;
        let (sender, receiver) = mpsc::channel();
        std::thread::Builder::new()
            .name("desktopplus-updates".into())
            .spawn(move || {
                let result = check_and_stage(
                    &root,
                    &target,
                    env!("DESKTOPPLUS_VERSION"),
                    manual,
                    &http::get,
                );
                let _ = sender.send(ResultMessage { manual, result });
                unsafe {
                    PostMessageW(hwnd as _, crate::worker::WAKE, 0, 0);
                }
            })
            .map_err(|e| e.to_string())?;
        self.receiver = Some(receiver);
        Ok(true)
    }
    pub fn poll(&mut self) -> Option<ResultMessage> {
        let receiver = self.receiver.as_ref()?;
        let result = match receiver.try_recv() {
            Ok(value) => value,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => ResultMessage {
                manual: false,
                result: Err("Update worker stopped unexpectedly.".into()),
            },
        };
        self.receiver = None;
        Some(result)
    }
}

fn runtime() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "win-x64",
        "aarch64" => "win-arm64",
        "x86" => "win-x86",
        _ => "unsupported",
    }
}
fn version(value: &str) -> Result<Version, String> {
    Version::parse(value.strip_prefix(['v', 'V']).unwrap_or(value)).map_err(|e| e.to_string())
}
fn newer(current: &str, remote: &str) -> Result<bool, String> {
    let current = version(current)?;
    let remote = version(remote)?;
    Ok(remote.pre.is_empty() && remote.cmp_precedence(&current).is_gt())
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn read_limited(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > limit {
        return Err("Update file exceeds the size limit.".into());
    }
    Ok(bytes)
}
fn asset<'a>(release: &'a Release, name: &str) -> Result<&'a str, String> {
    let mut matches = release.assets.iter().filter(|asset| asset.name == name);
    let found = matches
        .next()
        .ok_or_else(|| format!("Release is missing {name}."))?;
    let trusted = ASSET_ROOTS
        .iter()
        .any(|root| found.browser_download_url == format!("{root}{}/{name}", release.tag_name));
    if matches.next().is_some() || !trusted {
        return Err("Invalid or ambiguous release asset URL.".into());
    }
    Ok(&found.browser_download_url)
}
fn checksum(text: &str, name: &str) -> Result<String, String> {
    let mut found = None;
    for line in text.trim_start_matches('\u{feff}').lines() {
        let mut fields = line.split_whitespace();
        if let (Some(digest), Some(file)) = (fields.next(), fields.next()) {
            if file.trim_start_matches('*') == name {
                if found.is_some()
                    || digest.len() != 64
                    || !digest.bytes().all(|b| b.is_ascii_hexdigit())
                    || fields.next().is_some()
                {
                    return Err("Invalid or duplicate release checksum.".into());
                }
                found = Some(digest.to_ascii_lowercase());
            }
        }
    }
    found.ok_or_else(|| "Release checksum is missing.".into())
}
fn json<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    // PowerShell release metadata may start with a UTF-8 BOM.
    serde_json::from_slice(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes))
        .map_err(|e| e.to_string())
}
fn check_and_stage(
    root: &Path,
    target: &Path,
    current: &str,
    manual: bool,
    get: &impl Fn(&str, usize) -> Result<Vec<u8>, String>,
) -> Result<Option<Pending>, String> {
    let release: Release = json(&get(API, METADATA_LIMIT)?)?;
    if release.draft || release.prerelease || !newer(current, &release.tag_name)? {
        return Ok(None);
    }
    let release_version = version(&release.tag_name)?.to_string();
    // Only a manual check may try a version again that did not start.
    if !manual && failure(root).is_some_and(|failure| failure.version == release_version) {
        return Ok(None);
    }
    if let Ok(cached) = read_limited(&root.join("pending.json"), METADATA_LIMIT)
        .and_then(|bytes| json::<Pending>(&bytes))
    {
        if cached.version == release_version
            && cached.target == target
            && cached.verify(root).is_ok()
        {
            return Ok(Some(cached));
        }
    }
    let executable = download(&release, get)?;
    stage(root, target, release_version, &executable).map(Some)
}
/// Returns the program of a release after checking its manifest and checksum.
fn download(
    release: &Release,
    get: &impl Fn(&str, usize) -> Result<Vec<u8>, String>,
) -> Result<Vec<u8>, String> {
    let release_version = version(&release.tag_name)?.to_string();
    let manifest: Manifest = json(&get(
        asset(release, "release-manifest.json")?,
        METADATA_LIMIT,
    )?)?;
    if manifest.version != release_version
        || manifest.runtime_identifier != runtime()
        || manifest.implementation != "Rust / Win32"
        || manifest.configuration != "Release"
    {
        return Err("No compatible native release is available for this build.".into());
    }
    let name = format!("DesktopPlus-{release_version}-{}-portable.zip", runtime());
    let sums = get(asset(release, "SHA256SUMS.txt")?, METADATA_LIMIT)?;
    let expected = checksum(
        std::str::from_utf8(&sums).map_err(|e| e.to_string())?,
        &name,
    )?;
    let package = get(asset(release, &name)?, PACKAGE_LIMIT)?;
    if hash(&package) != expected {
        return Err("Update checksum verification failed.".into());
    }
    extract_executable(package)
}
fn stage(
    root: &Path,
    target: &Path,
    version: String,
    executable: &[u8],
) -> Result<Pending, String> {
    let pending = Pending {
        version,
        directory: crate::model::new_id(),
        sha256: hash(executable),
        target: target.to_owned(),
        chosen: false,
    };
    config::atomic_write(
        &root.join(&pending.directory).join("DesktopPlus.exe"),
        executable,
    )
    .map_err(|e| e.to_string())?;
    Ok(pending)
}

fn extract_executable(package: Vec<u8>) -> Result<Vec<u8>, String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(package)).map_err(|e| e.to_string())?;
    // No arbitrary archive paths are extracted, including symlinks or traversal.
    if zip
        .file_names()
        .filter(|name| *name == "DesktopPlus.exe")
        .count()
        != 1
    {
        return Err("Release must contain exactly one DesktopPlus.exe.".into());
    }
    let file = zip.by_name("DesktopPlus.exe").map_err(|e| e.to_string())?;
    if !file.is_file()
        || file
            .unix_mode()
            .is_some_and(|mode| mode & 0o170000 == 0o120000)
        || file.size() > PACKAGE_LIMIT as u64
    {
        return Err("Invalid executable in update package.".into());
    }
    let mut bytes = Vec::new();
    file.take(PACKAGE_LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > PACKAGE_LIMIT {
        return Err("Update executable exceeds the size limit.".into());
    }
    validate_pe(&bytes)?;
    Ok(bytes)
}
fn validate_pe(bytes: &[u8]) -> Result<(), String> {
    let invalid = || "Update is not a compatible native Windows executable.".to_owned();
    let u16_at = |offset| {
        bytes
            .get(offset..offset + 2)
            .map(|b| u16::from_le_bytes(b.try_into().unwrap()))
            .ok_or_else(invalid)
    };
    let u32_at = |offset| {
        bytes
            .get(offset..offset + 4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
            .ok_or_else(invalid)
    };
    if bytes.get(..2) != Some(b"MZ") {
        return Err(invalid());
    }
    let pe = u32_at(0x3c)? as usize;
    if pe > bytes.len().saturating_sub(264) || bytes.get(pe..pe + 4) != Some(b"PE\0\0") {
        return Err(invalid());
    }
    let machine = match runtime() {
        "win-x64" => 0x8664,
        "win-arm64" => 0xaa64,
        "win-x86" => 0x14c,
        _ => 0,
    };
    let magic = if runtime() == "win-x86" { 0x10b } else { 0x20b };
    let directories = pe + 24 + if magic == 0x20b { 112 } else { 96 };
    if u16_at(pe + 4)? != machine
        || u16_at(pe + 24)? != magic
        || u16_at(pe + 22)? & 0x2000 != 0
        || u32_at(directories + 14 * 8)? != 0
        || u32_at(directories + 14 * 8 + 4)? != 0
    {
        return Err(invalid());
    }
    Ok(())
}

impl Pending {
    fn executable(&self, root: &Path) -> Result<PathBuf, String> {
        if !is_id(&self.directory) {
            return Err("Invalid update staging directory.".into());
        }
        Ok(root.join(&self.directory).join("DesktopPlus.exe"))
    }
    fn verify(&self, root: &Path) -> Result<PathBuf, String> {
        let path = self.executable(root)?;
        let bytes = read_limited(&path, PACKAGE_LIMIT)?;
        if hash(&bytes) != self.sha256 {
            return Err("Staged update checksum verification failed.".into());
        }
        validate_pe(&bytes)?;
        Ok(path)
    }
}
pub fn remember(root: &Path, pending: &Pending) -> Result<(), String> {
    config::atomic_write(
        &root.join("pending.json"),
        &serde_json::to_vec(pending).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}
pub fn discard(root: &Path, pending: &Pending) {
    if let Ok(path) = pending.executable(root) {
        let _ = fs::remove_file(&path);
        if let Some(parent) = path.parent() {
            let _ = fs::remove_dir(parent);
        }
    }
}
fn is_id(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}
/// Removes what earlier updates left behind. The previous program and the files
/// of the newest update stay, so that it can still be undone by hand.
pub fn clean(root: &Path, target: &Path) {
    let day = Duration::from_secs(24 * 60 * 60);
    let prefix = format!(
        "{}.",
        target.file_stem().unwrap_or_default().to_string_lossy()
    );
    let previous = target.parent().map(|folder| {
        newest_first(folder, |name| {
            name.strip_prefix(&prefix)
                .and_then(|name| name.strip_suffix(".previous.exe"))
                .is_some_and(is_id)
        })
    });
    for (path, _) in previous.unwrap_or_default().iter().skip(1) {
        let _ = fs::remove_file(path);
    }
    // A helper or a download may still be using a recent folder.
    for (path, modified) in newest_first(root, is_id).iter().skip(1) {
        if modified.elapsed().is_ok_and(|age| age > day) {
            let _ = fs::remove_dir_all(path);
        }
    }
}
fn newest_first(folder: &Path, accept: impl Fn(&str) -> bool) -> Vec<(PathBuf, SystemTime)> {
    let mut found: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_str().is_some_and(&accept))
        .filter_map(|entry| Some((entry.path(), entry.metadata().ok()?.modified().ok()?)))
        .collect();
    found.sort_by_key(|(_, modified)| std::cmp::Reverse(*modified));
    found
}
pub fn clear_pending(root: &Path) {
    let _ = fs::remove_file(root.join("pending.json"));
}
pub fn pending(root: &Path) -> Result<Option<Pending>, String> {
    let path = root.join("pending.json");
    if !path.exists() {
        return Ok(None);
    }
    let pending: Pending = json(&read_limited(&path, METADATA_LIMIT)?)?;
    if !newer(env!("DESKTOPPLUS_VERSION"), &pending.version)? {
        clear_pending(root);
        discard(root, &pending);
        return Ok(None);
    }
    if pending.target != std::env::current_exe().map_err(|e| e.to_string())? {
        return Ok(None);
    }
    pending.verify(root)?;
    Ok(Some(pending))
}

fn failure(root: &Path) -> Option<Failure> {
    json(&read_limited(&root.join("failed.json"), METADATA_LIMIT).ok()?).ok()
}
fn write_failure(root: &Path, failure: &Failure) {
    if let Ok(bytes) = serde_json::to_vec(failure) {
        let _ = config::atomic_write(&root.join("failed.json"), &bytes);
    }
}
/// The version that was replaced again because it did not start. Reported once.
pub fn unreported_failure(root: &Path) -> Option<String> {
    let mut failure = failure(root).filter(|failure| !failure.reported)?;
    failure.reported = true;
    write_failure(root, &failure);
    Some(failure.version)
}

pub fn launch(
    store: &Store,
    settings: &Settings,
    pending: &Pending,
    startup: bool,
) -> Result<(), String> {
    let root = store.data.join("Updates");
    pending.verify(&root)?;
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    if pending.target != current
        || (!pending.chosen && !newer(env!("DESKTOPPLUS_VERSION"), &pending.version)?)
    {
        return Err("The prepared update does not match this application.".into());
    }
    store.save(settings)?;
    let directory = root.join(&pending.directory);
    // Preserve configuration and the exact previous binary before replacing anything.
    let saved_settings = fs::read(&store.path).map_err(|e| e.to_string())?;
    config::atomic_write(&directory.join(SETTINGS_COPY), &saved_settings)
        .map_err(|e| e.to_string())?;
    let executable = read_limited(&current, PACKAGE_LIMIT)?;
    versions::keep(
        &root,
        env!("DESKTOPPLUS_VERSION"),
        &executable,
        &saved_settings,
    )?;
    let helper = directory.join("update-helper.exe");
    fs::copy(&current, &helper).map_err(|e| e.to_string())?;
    let job = Job {
        pending: pending.clone(),
        parent: std::process::id(),
        original_sha256: hash(&executable),
        settings: restart_settings(store)?,
        startup,
    };
    let job_path = directory.join("job.json");
    config::atomic_write(
        &job_path,
        &serde_json::to_vec(&job).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    // Consume the automatic marker before starting: a failed installation must
    // never trap the user in a restart loop. A manual check can retry it.
    clear_pending(&root);
    Command::new(helper)
        .arg("--apply-update")
        .arg(&job_path)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Cannot start the update helper: {e}"))?;
    Ok(())
}

fn wide_path(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}
fn restart_settings(store: &Store) -> Result<Option<PathBuf>, String> {
    let default = Store::new(None);
    // Passing the default settings path as an override changes Store's data
    // directory. Keep the original storage mode across an update/restart.
    if store.path == default.path && store.data == default.data {
        Ok(None)
    } else {
        std::path::absolute(&store.path)
            .map(Some)
            .map_err(|e| e.to_string())
    }
}
fn restart(job: &Job) -> Result<Child, String> {
    let mut command = Command::new(&job.pending.target);
    if let Some(settings) = &job.settings {
        command.arg("--settings").arg(settings);
    }
    if job.startup {
        command.arg("--startup");
    }
    command
        .spawn()
        .map_err(|e| format!("Cannot restart DesktopPlus: {e}"))
}
/// True once the process has a program window that answers.
fn ready(process: u32) -> bool {
    unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> i32 {
        let search = unsafe { &mut *(data as *mut (u32, bool)) };
        let mut owner = 0;
        let mut class = [0u16; 64];
        let length = unsafe {
            GetWindowThreadProcessId(hwnd, &mut owner);
            GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32)
        };
        if owner == search.0
            && String::from_utf16_lossy(&class[..length.max(0) as usize]) == crate::ui::CLASS
        {
            let mut result = 0;
            search.1 = unsafe {
                SendMessageTimeoutW(hwnd, WM_NULL, 0, 0, SMTO_ABORTIFHUNG, 1000, &mut result)
            } != 0;
            return 0;
        }
        1
    }
    let mut search = (process, false);
    unsafe {
        EnumWindows(Some(visit), &mut search as *mut _ as LPARAM);
    }
    search.1
}
/// Waits until the started program has worked for `settle`. Only a program that
/// ends with an error counts as failed. One that shows an error message is given
/// `limit` until the person closes it, and is never ended from here.
fn watch(
    child: &mut Child,
    ready: impl Fn(u32) -> bool,
    settle: Duration,
    limit: Duration,
) -> Result<(), String> {
    let begin = Instant::now();
    let mut since = None;
    while begin.elapsed() < limit {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return if status.success() {
                Ok(())
            } else {
                Err(format!(
                    "The installed version ended with an error ({status})."
                ))
            };
        }
        if !ready(child.id()) {
            since = None;
        } else if since.get_or_insert_with(Instant::now).elapsed() >= settle {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}
struct AppLock(HANDLE);
impl AppLock {
    fn acquire() -> Result<Self, String> {
        unsafe {
            let handle = CreateMutexW(
                std::ptr::null(),
                0,
                crate::shell::wide("Local\\DesktopPlus.Native").as_ptr(),
            );
            if handle.is_null() {
                return Err(crate::shell::error_text());
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                CloseHandle(handle);
                return Err("Another DesktopPlus instance is running; update cancelled.".into());
            }
            Ok(Self(handle))
        }
    }
}
impl Drop for AppLock {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
fn replace(target: &Path, replacement: &Path, backup: Option<&Path>) -> Result<(), String> {
    let backup = backup.map(wide_path);
    if unsafe {
        ReplaceFileW(
            wide_path(target).as_ptr(),
            wide_path(replacement).as_ptr(),
            backup.as_ref().map_or(std::ptr::null(), |b| b.as_ptr()),
            0,
            std::ptr::null(),
            std::ptr::null(),
        )
    } == 0
    {
        return Err(crate::shell::error_text());
    }
    Ok(())
}
fn install(
    target: &Path,
    staged: &Path,
    id: &str,
    start: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let replacement = target.with_extension(format!("{id}.update.exe"));
    let backup = target.with_extension(format!("{id}.previous.exe"));
    fs::copy(staged, &replacement).map_err(|e| e.to_string())?;
    let mut result = Err("Cannot replace application.".into());
    for _ in 0..20 {
        result = replace(target, &replacement, Some(&backup));
        if result.is_ok() || !replacement.exists() || !target.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    if let Err(error) = result {
        // ReplaceFile can leave the original under its backup name on failure.
        if !target.exists() && backup.exists() {
            fs::rename(&backup, target).map_err(|e| format!("{error}; restore failed: {e}"))?;
        }
        let _ = fs::remove_file(replacement);
        return Err(error);
    }
    if let Err(error) = start() {
        // Windows or a virus scanner may hold the ended program for a moment.
        let mut attempts = 20;
        while let Err(restore) = replace(target, &backup, None) {
            attempts -= 1;
            if attempts == 0 || !backup.exists() {
                return Err(format!("{error}; rollback failed: {restore}"));
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        return Err(error);
    }
    Ok(())
}

pub fn apply_job(path: &Path) -> Result<(), String> {
    let job: Job = json(&read_limited(path, METADATA_LIMIT)?)?;
    let directory = path.parent().ok_or("Missing update directory")?;
    let root = directory.parent().ok_or("Missing update root")?;
    if root.join(&job.pending.directory) != directory || !job.pending.target.is_absolute() {
        return Err("Invalid update job paths.".into());
    }
    let result = (|| {
        let staged = job.pending.verify(root)?;
        unsafe {
            let parent = OpenProcess(SYNCHRONIZATION_SYNCHRONIZE, 0, job.parent);
            if !parent.is_null() {
                let wait = WaitForSingleObject(parent, 60_000);
                CloseHandle(parent);
                if wait != WAIT_OBJECT_0 {
                    return Err("DesktopPlus did not exit; update cancelled.".into());
                }
            } else if GetLastError() != ERROR_INVALID_PARAMETER {
                return Err(crate::shell::error_text());
            }
        }
        let lock = AppLock::acquire()?;
        if hash(&read_limited(&job.pending.target, PACKAGE_LIMIT)?) != job.original_sha256 {
            return Err("Application changed since the update was prepared.".into());
        }
        install(&job.pending.target, &staged, &job.pending.directory, || {
            drop(lock);
            restart(&job)
                .and_then(|mut child| {
                    watch(
                        &mut child,
                        ready,
                        Duration::from_secs(5),
                        Duration::from_secs(600),
                    )
                })
                .inspect_err(|_| {
                    // The failed version may have changed them.
                    if let Ok(settings) = fs::read(directory.join(SETTINGS_COPY)) {
                        let store = Store::new(job.settings.clone());
                        let _ = config::atomic_write(&store.path, &settings);
                    }
                    write_failure(
                        root,
                        &Failure {
                            version: job.pending.version.clone(),
                            reported: false,
                        },
                    );
                })
        })
    })();
    if result.is_ok() && failure(root).is_some_and(|failed| failed.version == job.pending.version) {
        let _ = fs::remove_file(root.join("failed.json"));
    }
    let report = match &result {
        Ok(()) => format!("Installed {}", job.pending.version),
        Err(error) => format!("Update failed: {error}"),
    };
    let _ = config::atomic_write(&root.join("last-result.txt"), report.as_bytes());
    if result.is_err() && job.pending.target.exists() {
        // The original program remains usable after a failed replace/relaunch.
        let restarted = restart(&job).is_ok();
        let restored = read_limited(&job.pending.target, PACKAGE_LIMIT)
            .is_ok_and(|bytes| hash(&bytes) == job.original_sha256);
        if restarted && restored && failure(root).is_some_and(|failure| !failure.reported) {
            // The restored program tells the person, so the helper stays silent.
            return Ok(());
        }
    }
    result
}
