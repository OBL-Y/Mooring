//! "Export Diagnostics": a zip of everything useful for a bug report.
//!
//! It holds the logs, saved layouts and settings, and `system.json` with the
//! Mooring version, OS, displays and current status. It's saved to Downloads
//! and shown in Finder / Explorer, ready to attach to an issue.
//!
//! Because it's made for sharing, it has no window titles, desktop file names
//! or home folder path (which holds the user name).

use crate::engine::{now_secs, Engine};
use crate::{login, platform};
use serde_json::{json, Value};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

/// Builds the zip and returns where it was saved.
pub fn export(app: &AppHandle, engine: &Engine) -> Result<PathBuf, String> {
    let path = app.path();
    let out_dir = path
        .download_dir()
        .or_else(|_| path.desktop_dir())
        .map_err(|e| e.to_string())?;
    let time = platform::timestamp().unwrap_or_else(|| now_secs().to_string());
    let name = format!("Mooring diagnostics {time}.zip");
    let out = out_dir.join(&name);
    let home = path
        .home_dir()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let data_dir = path.app_data_dir().map_err(|e| e.to_string())?;
    let log_dir = path.app_log_dir().map_err(|e| e.to_string())?;

    let file = File::create(&out).map_err(|e| format!("Couldn't create {}: {e}", out.display()))?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();

    let system = serde_json::to_string_pretty(&system_info(app, engine)).unwrap_or_default();
    add_bytes(&mut zip, "system.json", system.as_bytes(), options)?;
    // A missing file (say, no layouts yet) is skipped.
    if let Ok(text) = std::fs::read_to_string(data_dir.join("settings.json")) {
        add_bytes(&mut zip, "settings.json", text.as_bytes(), options)?;
    }
    if let Ok(text) = std::fs::read_to_string(data_dir.join("layouts.json")) {
        let text = clean_layouts(&text, &home);
        add_bytes(&mut zip, "layouts.json", text.as_bytes(), options)?;
    }
    if let Ok(entries) = std::fs::read_dir(&log_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().is_some_and(|e| e == "log") {
                let name = format!("logs/{}", entry.file_name().to_string_lossy());
                if let Ok(bytes) = std::fs::read(&p) {
                    let text = clean_log(&String::from_utf8_lossy(&bytes), &home);
                    add_bytes(&mut zip, &name, text.as_bytes(), options)?;
                }
            }
        }
    }
    zip.finish().map_err(|e| e.to_string())?;

    log::info!("exported diagnostics: {name}");
    if let Err(e) = platform::reveal(&out) {
        log::warn!("could not show diagnostics file: {e}");
    }
    Ok(out)
}

fn system_info(app: &AppHandle, engine: &Engine) -> serde_json::Value {
    json!({
        "mooring_version": app.package_info().version.to_string(),
        "platform": platform::NAME,
        "os_version": platform::os_version(),
        "arch": std::env::consts::ARCH,
        "exported_at": now_secs(),
        "launch_at_login": login::is_enabled(app),
        "login_needs_approval": login::needs_approval(app),
        "displays": platform::displays(),
        "open_windows": platform::windows().len(),
        "status": engine.status(),
    })
}

fn add_bytes(
    zip: &mut ZipWriter<File>,
    name: &str,
    bytes: &[u8],
    options: SimpleFileOptions,
) -> Result<(), String> {
    zip.start_file(name, options).map_err(|e| e.to_string())?;
    zip.write_all(bytes).map_err(|e| e.to_string())
}

/// Layouts without desktop file names or the home folder path.
fn clean_layouts(text: &str, home: &str) -> String {
    let Ok(mut layouts) = serde_json::from_str::<Value>(text) else {
        return "(couldn't be read)".into();
    };
    for layout in layouts
        .as_object_mut()
        .into_iter()
        .flat_map(|m| m.values_mut())
    {
        let icons = layout.get_mut("icons").and_then(Value::as_array_mut);
        for (i, icon) in icons.into_iter().flatten().enumerate() {
            icon["name"] = format!("icon {}", i + 1).into();
        }
        let windows = layout.get_mut("windows").and_then(Value::as_array_mut);
        for window in windows.into_iter().flatten() {
            if let Some(app) = window["app"].as_str() {
                window["app"] = without_home(app, home).into();
            }
        }
    }
    serde_json::to_string_pretty(&layouts).unwrap_or_default()
}

/// A log without the home folder path, or the window titles that version 0.1.1
/// and earlier wrote in lines like `could not move Notes 'My title': reason`.
fn clean_log(text: &str, home: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let old_title = (line.contains("could not move ") || line.contains("could not place "))
            .then(|| line.find(" '").zip(line.rfind("': ")))
            .flatten()
            .filter(|(start, end)| start < end);
        let line = match old_title {
            Some((start, end)) => format!("{}{}", &line[..start], &line[end + 1..]),
            None => line.to_string(),
        };
        out.push_str(&without_home(&line, home));
        out.push('\n');
    }
    out
}

fn without_home(text: &str, home: &str) -> String {
    if home.is_empty() {
        return text.to_string();
    }
    text.replace(home, "~")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts_lose_file_names_and_the_user_name() {
        let text = r#"{"k": {"label": "2 displays",
            "windows": [{"app": "C:\\Users\\kevin\\AppData\\Slack.exe", "title": "t1:ab", "x": -5}],
            "icons": [{"name": "C:\\Users\\kevin\\Desktop\\Divorce.docx", "x": 1, "y": 2}]}}"#;
        let clean = clean_layouts(text, r"C:\Users\kevin");
        assert!(!clean.contains("kevin") && !clean.contains("Divorce"));
        let value: Value = serde_json::from_str(&clean).unwrap();
        assert_eq!(value["k"]["windows"][0]["app"], r"~\AppData\Slack.exe");
        assert_eq!(value["k"]["windows"][0]["x"], -5);
        assert_eq!(value["k"]["icons"][0]["name"], "icon 1");
        assert_eq!(clean_layouts("{oops", ""), "(couldn't be read)");
    }

    #[test]
    fn logs_lose_old_titles_and_the_user_name() {
        let log = "[WARN] could not move Notes 'Kate's secret': it's closed\n\
                   [WARN] could not move Notes: window has closed\n\
                   [INFO] exported diagnostics to /Users/kevin/Downloads/a.zip\n";
        assert_eq!(
            clean_log(log, "/Users/kevin"),
            "[WARN] could not move Notes: it's closed\n\
             [WARN] could not move Notes: window has closed\n\
             [INFO] exported diagnostics to ~/Downloads/a.zip\n"
        );
    }
}
