use crate::files::{self, Loaded};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Put windows back automatically when the display setup changes.
    pub auto_restore: bool,
    /// Also restore when displays are removed (undocking), not only when added.
    pub restore_on_undock: bool,
    /// Save and restore desktop icon positions (Windows only).
    pub restore_desktop_icons: bool,
    /// Seconds to wait for displays to settle before restoring.
    pub settle_delay_secs: u64,
    /// Seconds between automatic snapshots.
    pub snapshot_interval_secs: u64,
    /// Look for a new version when Mooring starts and once a day after that.
    pub check_for_updates: bool,
    /// After a restore, put windows of apps opened later in their saved spot.
    pub place_late_windows: bool,
    /// Also restore which window is in front of which. On macOS this briefly
    /// brings each app forward, so it's off by default there.
    pub restore_stacking: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            auto_restore: true,
            restore_on_undock: true,
            restore_desktop_icons: true,
            settle_delay_secs: 3,
            snapshot_interval_secs: 5,
            check_for_updates: true,
            place_late_windows: true,
            restore_stacking: cfg!(windows),
        }
    }
}

pub struct LoadedSettings {
    pub settings: Settings,
    /// No settings file existed yet.
    pub first_run: bool,
    /// Something to tell the person, shown in Settings.
    pub problem: Option<String>,
}

impl Settings {
    pub fn path(dir: &Path) -> PathBuf {
        dir.join("settings.json")
    }

    pub fn load(dir: &Path) -> LoadedSettings {
        let (settings, first_run, problem) = match files::read_json::<Self>(&Self::path(dir)) {
            Loaded::Read(settings) => (settings.clamp(), false, None),
            Loaded::Missing => (Self::default(), true, None),
            // Not a first run: don't turn things back on that were turned off.
            Loaded::Damaged(_) => (
                Self::default(),
                false,
                Some("Your settings couldn't be read, so Mooring is using the defaults.".into()),
            ),
        };
        LoadedSettings {
            settings,
            first_run,
            problem,
        }
    }

    pub fn save(&self, dir: &Path) -> Result<(), String> {
        files::write_json(&Self::path(dir), self)
    }

    pub fn clamp(mut self) -> Self {
        self.settle_delay_secs = self.settle_delay_secs.clamp(1, 30);
        self.snapshot_interval_secs = self.snapshot_interval_secs.clamp(2, 300);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::TestDir;

    #[test]
    fn saves_and_loads() {
        let dir = TestDir::new();
        assert!(Settings::load(&dir.0).first_run);
        let settings = Settings {
            auto_restore: false,
            settle_delay_secs: 8,
            ..Settings::default()
        };
        settings.save(&dir.0).unwrap();
        let loaded = Settings::load(&dir.0);
        assert!(!loaded.first_run && loaded.problem.is_none());
        assert!(!loaded.settings.auto_restore);
        assert_eq!(loaded.settings.settle_delay_secs, 8);
    }

    #[test]
    fn a_damaged_file_is_kept_and_is_not_a_first_run() {
        let dir = TestDir::new();
        std::fs::write(Settings::path(&dir.0), "{\"auto_restore\": fal").unwrap();
        let loaded = Settings::load(&dir.0);
        assert!(!loaded.first_run);
        assert!(loaded.problem.is_some());
        assert_eq!(dir.damaged().len(), 1);
    }

    #[test]
    fn fills_in_missing_settings_and_limits_odd_ones() {
        let dir = TestDir::new();
        std::fs::write(Settings::path(&dir.0), r#"{"settle_delay_secs": 9999}"#).unwrap();
        let settings = Settings::load(&dir.0).settings;
        assert_eq!(settings.settle_delay_secs, 30);
        assert!(settings.auto_restore);
    }
}
