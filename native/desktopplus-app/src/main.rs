#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about;
mod backup;
mod config;
mod desktop_icons;
mod desktop_items;
mod grid;
mod index;
mod locale;
mod metadata;
mod model;
mod picture;
mod push;
mod settle;
mod shell;
mod snap;
mod sort;
mod startup;
mod text_encoding;
mod ui;
mod update;
mod watcher;
mod worker;

/// Visible name of this edition. File names, data folders and internal
/// identifiers keep the original name so that settings and updates still work.
pub const APP_NAME: &str = "DesktopPlus M";

fn main() {
    if let Err(error) = start() {
        eprintln!("{APP_NAME}: {error}");
        if std::env::args_os()
            .nth(1)
            .is_some_and(|arg| arg == "--configure-startup")
        {
            std::process::exit(1);
        }
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
                std::ptr::null_mut(),
                shell::wide(&error).as_ptr(),
                shell::wide(APP_NAME).as_ptr(),
                windows_sys::Win32::UI::WindowsAndMessaging::MB_OK
                    | windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONERROR,
            );
        }
        std::process::exit(1);
    }
}
fn start() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--apply-update")
    {
        args.next();
        let job = args.next().ok_or("--apply-update requires a job file")?;
        if args.next().is_some() {
            return Err("--apply-update does not accept additional arguments".into());
        }
        return update::apply_job(std::path::Path::new(&job));
    }
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--configure-startup")
    {
        args.next();
        let enabled = match args.next().as_deref().and_then(|arg| arg.to_str()) {
            Some("enable") => true,
            Some("disable") => false,
            // Used by the uninstaller. An earlier program in the same folder
            // rejects it here without a message box, which could block Setup.
            Some("return-desktop-items") if args.len() == 0 => {
                let store = config::Store::new(None);
                let mut settings = store.load(true)?;
                std::process::exit(ui::return_desktop_items(&store, &mut settings)?);
            }
            _ => return Err("--configure-startup requires enable or disable".into()),
        };
        if args.next().is_some() {
            return Err("--configure-startup does not accept additional arguments".into());
        }
        return startup::configure(enabled);
    }
    let mut path = None;
    let mut smoke = None;
    let mut startup = false;
    let mut uninstall = false;
    let mut language = None;
    let mut folders = Vec::new();
    let mut layout = None;
    while let Some(argument) = args.next() {
        match argument.to_str() {
            Some("--settings") => {
                path = Some(std::path::PathBuf::from(
                    args.next().ok_or("--settings requires a file path")?,
                ))
            }
            Some("--smoke-test") => {
                smoke = Some(std::path::PathBuf::from(
                    args.next().ok_or("--smoke-test requires a report path")?,
                ))
            }
            Some("--open") => folders.push(std::path::PathBuf::from(
                args.next().ok_or("--open requires a folder")?,
            )),
            Some("--layout") => {
                layout = Some(
                    args.next()
                        .ok_or("--layout requires a name")?
                        .to_string_lossy()
                        .into_owned(),
                )
            }
            Some("--startup") => startup = true,
            Some("--restore-before-uninstall") => uninstall = true,
            Some(value) if value.starts_with("--language=") => {
                language = Some(value[11..].to_owned())
            }
            Some("--version") => {
                println!("{APP_NAME} {} (Rust / Win32)", env!("DESKTOPPLUS_VERSION"));
                return Ok(());
            }
            Some("--help") => {
                println!(
                    "DesktopPlus [--settings FILE] [--open FOLDER] [--layout NAME] [--startup] [--smoke-test REPORT]\nDesktopPlus --configure-startup enable|disable"
                );
                return Ok(());
            }
            _ => return Err(format!("Unknown argument: {}", argument.to_string_lossy())),
        }
    }
    if smoke.is_some() && path.is_none() {
        return Err("Smoke tests require an isolated --settings path.".into());
    }
    let import = path.is_none();
    let store = config::Store::new(path);
    let (mut settings, recovery) = store.open(import)?;
    if let Some(recovery) = recovery {
        locale::configure(&settings.language, &store.data.join("Languages"));
        let text = locale::text(if recovery.found {
            "The settings file was damaged. The last good state was loaded instead. Newer changes may be missing. The damaged file was kept as:"
        } else {
            "The settings file was damaged and no earlier state was found. The program starts with default settings. The damaged file was kept as:"
        });
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
                std::ptr::null_mut(),
                shell::wide(format!("{text}\n{}", recovery.damaged.display())).as_ptr(),
                shell::wide(APP_NAME).as_ptr(),
                windows_sys::Win32::UI::WindowsAndMessaging::MB_OK
                    | windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONWARNING,
            );
        }
    }
    if uninstall {
        std::process::exit(ui::restore_before_uninstall(
            &store,
            &settings,
            language.as_deref(),
        )?);
    }
    for folder in folders {
        if !folder.is_dir() {
            return Err(format!("Folder does not exist: {}", folder.display()));
        }
        settings.windows.push(model::Panel::folder(&folder));
    }
    ui::run(store, settings, startup, smoke, layout)
}
