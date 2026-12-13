use crate::files::{self, Loaded};
use crate::model::Layout;
use crate::titles::Titles;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

const DAY: u64 = 24 * 60 * 60;
/// Unlocked layouts not used for this long are forgotten (about six months).
const FORGET_AFTER: u64 = 183 * DAY;

/// Saved layouts, one per display setup, kept in `layouts.json`.
pub struct Store {
    path: PathBuf,
    layouts: BTreeMap<String, Layout>,
    /// The last save failed, so the file is behind what's in memory.
    unsaved: bool,
    /// The file couldn't be read or moved aside. Never write over it.
    blocked: bool,
    /// Something to tell the person, shown in Settings.
    problem: Option<String>,
}

impl Store {
    pub fn open(dir: PathBuf, titles: &Titles, now: u64) -> Self {
        let mut store = Self {
            path: dir.join("layouts.json"),
            layouts: BTreeMap::new(),
            unsaved: false,
            blocked: false,
            problem: None,
        };
        // Read each layout on its own, so one bad entry doesn't lose the rest.
        let entries: BTreeMap<String, Value> = match files::read_json(&store.path) {
            Loaded::Missing => return store,
            Loaded::Read(entries) => entries,
            Loaded::Damaged(aside) => {
                store.blocked = aside.is_none();
                store.problem = Some(match aside {
                    Some(_) => "Your saved layouts couldn't be read, so Mooring is starting fresh. The old file was kept.".into(),
                    None => "Your saved layouts couldn't be read, so Mooring can't save new ones. Check the file's permissions.".into(),
                });
                return store;
            }
        };

        let (mut bad, mut changed) = (0, false);
        for (key, value) in entries {
            match serde_json::from_value::<Layout>(value) {
                Ok(mut layout) => {
                    let count = layout.windows.len();
                    layout.windows.retain(|w| w.has_usable_size());
                    changed |= layout.windows.len() != count;
                    for window in &mut layout.windows {
                        changed |= titles.convert_saved(&mut window.title);
                    }
                    if layout.last_used == 0 {
                        // Saved before 0.1.2, which didn't record this: count from now.
                        layout.last_used = now;
                        changed = true;
                    }
                    store.layouts.insert(key, layout);
                }
                Err(e) => {
                    log::error!("could not read a saved layout: {e}");
                    bad += 1;
                }
            }
        }
        if bad > 0 {
            files::copy_aside(&store.path);
            store.problem = Some(format!(
                "{bad} saved layout{} couldn't be read. A copy of the old file was kept.",
                if bad == 1 { "" } else { "s" }
            ));
        }
        if changed || bad > 0 {
            store.flush();
        }
        store
    }

    pub fn get(&self, key: &str) -> Option<&Layout> {
        self.layouts.get(key)
    }

    pub fn all(&self) -> impl Iterator<Item = &Layout> {
        self.layouts.values()
    }

    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    /// Stores the layout, writing to disk only if windows or icons actually
    /// changed (or the last save failed). Keeps the existing pinned flag.
    /// Returns true when something changed, or why it couldn't be saved.
    pub fn put(&mut self, mut layout: Layout) -> Result<bool, String> {
        let mut changed = true;
        if let Some(old) = self.layouts.get(&layout.key) {
            layout.pinned = old.pinned;
            changed = old.windows != layout.windows || old.icons != layout.icons;
        }
        if changed {
            self.layouts.insert(layout.key.clone(), layout);
        }
        if changed || self.unsaved {
            self.flush();
        }
        match &self.problem {
            Some(problem) if self.unsaved => Err(problem.clone()),
            _ => Ok(changed),
        }
    }

    pub fn set_pinned(&mut self, key: &str, pinned: bool, now: u64) -> bool {
        match self.layouts.get_mut(key) {
            Some(layout) => {
                layout.pinned = pinned;
                // Unlocking an old layout shouldn't make it vanish at once.
                layout.last_used = now;
                self.flush();
                true
            }
            None => false,
        }
    }

    pub fn remove(&mut self, key: &str) -> bool {
        let removed = self.layouts.remove(key).is_some();
        if removed {
            self.flush();
        }
        removed
    }

    /// Notes that a display setup is in use, and forgets unlocked layouts that
    /// haven't been for a long time. Writes to disk at most once a day.
    pub fn touch(&mut self, key: &str, now: u64) {
        let Some(layout) = self.layouts.get_mut(key) else {
            return;
        };
        if now < layout.last_used.saturating_add(DAY) {
            return;
        }
        layout.last_used = now;
        let count = self.layouts.len();
        self.layouts
            .retain(|_, l| l.pinned || now < l.last_used.saturating_add(FORGET_AFTER));
        let forgotten = count - self.layouts.len();
        if forgotten > 0 {
            log::info!("forgot {forgotten} layouts not used for six months");
        }
        self.flush();
    }

    fn flush(&mut self) {
        if self.blocked {
            self.unsaved = true;
            return;
        }
        match files::write_json(&self.path, &self.layouts) {
            Ok(()) => {
                if self.unsaved {
                    log::info!("saving layouts works again");
                    self.problem = None;
                }
                self.unsaved = false;
            }
            Err(e) => {
                // This can repeat every few seconds; log only the first.
                if !self.unsaved {
                    log::error!("{e}");
                }
                self.unsaved = true;
                self.problem = Some(
                    "Your layouts can't be saved. Check that the disk isn't full.".to_string(),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::TestDir;
    use crate::model::{WinState, WindowState};

    const NOW: u64 = 1_800_000_000;

    fn win(title: &str, x: i32) -> WindowState {
        WindowState {
            id: 1,
            pid: 1,
            app: "Notes".into(),
            title: title.into(),
            class: "c".into(),
            x,
            y: -1080,
            width: 100,
            height: 100,
            state: WinState::Normal,
            order: 0,
        }
    }

    fn layout(key: &str, last_used: u64, windows: Vec<WindowState>) -> Layout {
        Layout {
            key: key.into(),
            label: key.into(),
            display_count: 1,
            saved_at: 1,
            last_used,
            pinned: false,
            windows,
            icons: Vec::new(),
        }
    }

    fn open(dir: &TestDir) -> Store {
        Store::open(dir.0.clone(), &Titles::open(&dir.0), NOW)
    }

    fn on_disk(dir: &TestDir) -> String {
        std::fs::read_to_string(dir.0.join("layouts.json")).unwrap()
    }

    #[test]
    fn keeps_the_lock_and_writes_only_changes() {
        let dir = TestDir::new();
        let mut store = open(&dir);
        assert_eq!(store.put(layout("a", NOW, vec![win("", 0)])), Ok(true));
        assert!(store.set_pinned("a", true, NOW));

        std::fs::remove_file(dir.0.join("layouts.json")).unwrap();
        assert_eq!(store.put(layout("a", NOW, vec![win("", 0)])), Ok(false));
        assert!(!dir.0.join("layouts.json").exists());

        assert_eq!(store.put(layout("a", NOW, vec![win("", 5)])), Ok(true));
        let again = open(&dir);
        assert!(again.get("a").unwrap().pinned);
        assert_eq!(again.get("a").unwrap().windows[0].x, 5);
        assert_eq!(again.get("a").unwrap().windows[0].y, -1080);
        assert_eq!(again.problem(), None);
    }

    #[test]
    fn a_damaged_file_is_kept_and_reported() {
        let dir = TestDir::new();
        std::fs::write(dir.0.join("layouts.json"), "{\"a\": {\"key\"").unwrap();
        let mut store = open(&dir);
        assert!(store.problem().is_some());
        store.put(layout("b", NOW, vec![win("", 0)])).unwrap();

        let damaged = dir.damaged();
        assert_eq!(damaged.len(), 1);
        let kept = std::fs::read_to_string(&damaged[0]).unwrap();
        assert_eq!(kept, "{\"a\": {\"key\"");
    }

    #[test]
    fn one_bad_layout_does_not_lose_the_others() {
        let dir = TestDir::new();
        let good = serde_json::to_value(layout("good", NOW, vec![win("", 0)])).unwrap();
        let both = serde_json::json!({ "good": good, "bad": { "key": 5 } });
        std::fs::write(dir.0.join("layouts.json"), both.to_string()).unwrap();
        let store = open(&dir);
        assert!(store.get("good").is_some());
        assert!(store.get("bad").is_none());
        assert!(store.problem().unwrap().starts_with("1 saved layout "));
        assert_eq!(dir.damaged().len(), 1);
    }

    #[test]
    fn upgrades_layouts_from_older_versions() {
        let dir = TestDir::new();
        let mut windows = vec![win("Salary review.docx", 0), win("Broken", 0)];
        windows[1].width = -5;
        let mut old = serde_json::to_value(layout("a", 0, windows)).unwrap();
        old.as_object_mut().unwrap().remove("last_used");
        let file = serde_json::json!({ "a": old });
        std::fs::write(dir.0.join("layouts.json"), file.to_string()).unwrap();

        let store = open(&dir);
        let saved = store.get("a").unwrap();
        assert_eq!(saved.last_used, NOW);
        assert_eq!(saved.windows.len(), 1);
        assert_eq!(
            saved.windows[0].title,
            Titles::open(&dir.0).fingerprint("Salary review.docx")
        );
        assert!(!on_disk(&dir).contains("Salary"));
        assert_eq!(store.problem(), None);
    }

    #[test]
    fn forgets_only_unlocked_layouts_long_unused() {
        let dir = TestDir::new();
        let mut store = open(&dir);
        let old = NOW - FORGET_AFTER - 1;
        for (key, used) in [
            ("hotel", old),
            ("locked", old),
            ("recent", NOW - 30 * DAY),
            ("desk", old),
        ] {
            store.put(layout(key, used, vec![win("", 0)])).unwrap();
        }
        store.layouts.get_mut("locked").unwrap().pinned = true;

        // An unknown setup doesn't trigger a clear-out.
        store.touch("new place", NOW);
        assert_eq!(store.all().count(), 4);

        // Using the desk again keeps it, however long it's been.
        store.touch("desk", NOW);
        let left: Vec<&str> = store.all().map(|l| l.key.as_str()).collect();
        assert_eq!(left, ["desk", "locked", "recent"]);
        assert_eq!(store.get("desk").unwrap().last_used, NOW);
    }

    #[test]
    fn a_failed_save_is_reported_and_retried() {
        let dir = TestDir::new();
        let mut store = open(&dir);
        // A folder in the way makes the final swap fail.
        std::fs::create_dir_all(dir.0.join("layouts.json/in-the-way")).unwrap();
        assert!(store.put(layout("a", NOW, vec![win("", 0)])).is_err());
        assert!(store.problem().is_some());

        std::fs::remove_dir_all(dir.0.join("layouts.json")).unwrap();
        // Nothing changed, but it's saved now that it can be.
        assert_eq!(store.put(layout("a", NOW, vec![win("", 0)])), Ok(false));
        assert!(on_disk(&dir).contains("\"a\""));
        assert_eq!(store.problem(), None);
    }
}
