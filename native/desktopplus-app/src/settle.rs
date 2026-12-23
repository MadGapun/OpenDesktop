//! Keeps new desktop items out of automatic sorting while they are being named
//! or written.
use std::{
    collections::{HashMap, HashSet},
    ffi::OsString,
    path::{Component, Path},
    time::{Duration, Instant},
};

/// How long an item has to stay unchanged before it is sorted automatically.
pub const QUIET: Duration = Duration::from_secs(30);

#[derive(Default)]
pub struct Settling {
    changed: HashMap<OsString, Instant>,
}
impl Settling {
    /// Records a change at `path`. A change within a desktop folder counts for
    /// that folder. Returns whether the path belongs to the desktop.
    pub fn note(&mut self, desktop: &Path, path: &Path, now: Instant) -> bool {
        let Ok(inner) = path.strip_prefix(desktop) else {
            return false;
        };
        let Some(Component::Normal(name)) = inner.components().next() else {
            return false;
        };
        self.changed.insert(name.to_owned(), now);
        true
    }
    /// Forgets the items that have settled and returns the names that have not.
    pub fn waiting(&mut self, now: Instant) -> HashSet<OsString> {
        self.changed
            .retain(|_, changed| now.saturating_duration_since(*changed) < QUIET);
        self.changed.keys().cloned().collect()
    }
    /// Time until the next item settles.
    pub fn next(&self, now: Instant) -> Option<Duration> {
        self.changed
            .values()
            .min()
            .map(|changed| (*changed + QUIET).saturating_duration_since(now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_change_starts_the_wait_of_that_item_again() {
        let desktop = Path::new("C:\\Desktop");
        let start = Instant::now();
        let after = |seconds| start + Duration::from_secs(seconds);
        let mut settling = Settling::default();
        assert_eq!(settling.next(start), None);
        assert!(!settling.note(desktop, Path::new("C:\\Other\\a.txt"), start));
        assert!(!settling.note(desktop, desktop, start));

        assert!(settling.note(desktop, &desktop.join("a.txt"), start));
        assert!(settling.note(desktop, &desktop.join("New folder"), after(5)));
        // Something is saved into the new folder.
        assert!(settling.note(desktop, &desktop.join("New folder\\b.txt"), after(20)));
        assert_eq!(settling.next(after(20)), Some(Duration::from_secs(10)));

        // A busy item does not hold back the others.
        assert_eq!(
            settling.waiting(after(30)),
            HashSet::from(["New folder".into()])
        );
        assert_eq!(settling.next(after(30)), Some(Duration::from_secs(20)));
        assert!(settling.waiting(after(50)).is_empty());
        assert_eq!(settling.next(after(50)), None);
    }
}
