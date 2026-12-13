use crate::model::{Display, IconState, WindowState};
use std::path::Path;

pub const NAME: &str = "other";
pub const SUPPORTS_ICONS: bool = false;

pub fn displays() -> Vec<Display> {
    Vec::new()
}
pub fn windows() -> Vec<WindowState> {
    Vec::new()
}
pub fn apply(_target: &WindowState, _current: &WindowState) -> Result<(), String> {
    Err("unsupported platform".into())
}
pub fn set_stacking(_front_to_back: &[WindowState]) -> usize {
    0
}

pub fn existing_windows() -> std::collections::HashSet<u64> {
    std::collections::HashSet::new()
}

pub fn desktop_icons() -> Vec<IconState> {
    Vec::new()
}
pub fn set_desktop_icons(_icons: &[IconState]) -> Result<usize, String> {
    Err("unsupported platform".into())
}
pub fn has_permission() -> bool {
    true
}
pub fn request_permission() {}
pub fn timestamp() -> Option<String> {
    None
}
pub fn os_version() -> String {
    std::env::consts::OS.into()
}
pub fn reveal(_path: &Path) -> std::io::Result<()> {
    Ok(())
}
