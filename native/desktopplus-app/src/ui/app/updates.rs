use super::*;
use crate::update;

impl App {
    pub(super) fn configure_updates(&mut self) {
        unsafe {
            KillTimer(self.main, UPDATE_TIMER);
        }
        if self.settings.auto_check_updates && self.smoke.is_none() && !cfg!(debug_assertions) {
            unsafe {
                SetTimer(self.main, UPDATE_TIMER, 60_000, None);
            }
        } else if !self.settings.auto_check_updates {
            let root = self.store.data.join("Updates");
            if let Ok(Some(pending)) = update::pending(&root) {
                update::discard(&root, &pending);
            }
            update::clear_pending(&root);
        }
    }
    pub(super) fn update_status(&mut self, status: &str) {
        self.updater.status = status.into();
        form::status(control(self.main, dashboard::form_id(GENERAL)), status);
    }
    pub(super) fn check_updates(&mut self, manual: bool) -> Result<(), String> {
        if cfg!(debug_assertions) || self.smoke.is_some() {
            self.update_status(&crate::locale::text(
                "Updates are disabled in test and debug builds.",
            ));
            return Ok(());
        }
        if self
            .updater
            .start(self.main as usize, self.store.data.join("Updates"), manual)?
        {
            self.update_status(&crate::locale::text(
                "Checking for updates and preparing the download…",
            ));
        }
        Ok(())
    }
    /// Lists the released and saved versions and installs the chosen one.
    pub(super) fn other_version(&mut self) -> Result<(), String> {
        if cfg!(debug_assertions) || self.smoke.is_some() {
            self.update_status(&crate::locale::text(
                "Updates are disabled in test and debug builds.",
            ));
            return Ok(());
        }
        let text = |source: &str| crate::locale::text(source);
        let root = self.store.data.join("Updates");
        let search = root.clone();
        let mut list = dialog::work(self.main, "Use another version", move || {
            Ok(update::versions::list(&search))
        })?;
        if list.entries.is_empty() {
            let reason = match &list.error {
                Some(error) => format!(
                    "{} {}",
                    text("The versions could not be loaded from GitHub:"),
                    text(error)
                ),
                None => text("There is no other version yet."),
            };
            message(self.main, &reason);
            return Ok(());
        }
        let choices = list
            .entries
            .iter()
            .map(|entry| {
                text(if entry.saved {
                    "{version} (saved on this computer)"
                } else {
                    "{version} (download from GitHub)"
                })
                .replace("{version}", &entry.version)
            })
            .collect();
        let subtitle = text(if list.error.is_some() {
            "Installed: {version}. GitHub cannot be reached, only saved versions are shown."
        } else {
            "Installed: {version}. Your settings are kept."
        })
        .replace("{version}", env!("DESKTOPPLUS_VERSION"));
        let Some(answer) = form::show_with(
            self.main,
            "Use another version",
            &subtitle,
            vec![form::Page {
                name: "General",
                fields: vec![form::Input::Choice("Version".into(), choices, 0)],
            }],
            "Install",
            &|_| Ok(()),
        ) else {
            return Ok(());
        };
        let index = answer.values[0]
            .parse::<usize>()
            .ok()
            .filter(|index| *index < list.entries.len())
            .ok_or("Select a version.")?;
        let entry = list.entries.swap_remove(index);
        // An older version does not know that it was chosen on purpose. Only this
        // setting keeps every version from updating itself again.
        let stop_updates = self.settings.auto_check_updates && list.outdated(&entry.version);
        let mut question = text("Install version {version} and restart DesktopPlus?")
            .replace("{version}", &entry.version);
        if stop_updates {
            question.push_str("\n\n");
            question.push_str(&text(
                "Automatic updates will be switched off so that this version stays. You can switch them on again under General.",
            ));
        }
        if !confirm(self.main, &question) {
            return Ok(());
        }
        let staging = root.clone();
        let pending = dialog::work(self.main, "Use another version", move || {
            update::versions::prepare(&staging, &entry)
        })?;
        self.capture_geometry();
        saving::wait();
        if let Err(error) = update::launch(&self.store, &self.settings, &pending, false) {
            update::discard(&root, &pending);
            return Err(error);
        }
        // The helper installs only after this program has ended.
        self.exiting = true;
        if stop_updates {
            self.settings.auto_check_updates = false;
            self.store.save(&self.settings)?;
        }
        Ok(())
    }
    /// Says once that a new version did not start and was replaced again.
    pub(super) fn report_failed_update(&mut self) {
        if self.smoke.is_some() {
            return;
        }
        if let Some(version) = update::unreported_failure(&self.store.data.join("Updates")) {
            let text = crate::locale::text(
                "Version {version} did not start. The previous version and its settings were restored.",
            )
            .replace("{version}", &version);
            self.update_status(&text);
            message(self.main, &text);
        }
    }
    pub(super) fn update_results(&mut self) {
        let Some(result) = self.updater.poll() else {
            return;
        };
        let failed = result.result.is_err();
        if self.settings.auto_check_updates {
            unsafe {
                SetTimer(
                    self.main,
                    UPDATE_TIMER,
                    if failed {
                        update::RETRY_MS
                    } else {
                        update::INTERVAL_MS
                    },
                    None,
                );
            }
        }
        let root = self.store.data.join("Updates");
        let outcome = (|| -> Result<(), String> {
            match result.result? {
                None => self.update_status(&crate::locale::text("DesktopPlus is up to date.")),
                Some(pending) => {
                    if self.settings.auto_check_updates {
                        update::remember(&root, &pending)?;
                    }
                    let install = result.manual
                        && confirm(
                            self.main,
                            &crate::locale::text(
                                "Version {version} is ready. Install now and restart DesktopPlus?",
                            )
                            .replace("{version}", &pending.version),
                        );
                    if install {
                        self.capture_geometry();
                        saving::wait();
                        update::launch(&self.store, &self.settings, &pending, false)?;
                        self.exiting = true;
                    } else if self.settings.auto_check_updates {
                        self.update_status(
                            &crate::locale::text(
                                "Version {version} will be installed at the next start.",
                            )
                            .replace("{version}", &pending.version),
                        );
                    } else {
                        update::discard(&root, &pending);
                        self.update_status(&crate::locale::text("Update installation cancelled."));
                    }
                }
            }
            Ok(())
        })();
        if let Err(error) = outcome {
            let status = format!(
                "{} {}",
                crate::locale::text("Update failed:"),
                crate::locale::text(&error)
            );
            self.update_status(&status);
            let _ =
                crate::config::atomic_write(&root.join("last-check-error.txt"), status.as_bytes());
            if result.manual {
                message(self.main, &status);
            }
        }
    }
}
