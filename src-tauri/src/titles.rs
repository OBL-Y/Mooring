//! Scrambled window titles.
//!
//! Titles can hold private text: email subjects, document names, web pages.
//! Mooring only ever asks whether two titles are the same, so it keeps a one-way
//! fingerprint instead of the text. The key that goes into each fingerprint is
//! random and stays on this computer (`title-key`, never exported), so a
//! fingerprint in a bug report can't be checked against guessed titles.

use crate::model::WindowState;
use sha2::{Digest, Sha256};
use std::path::Path;

const PREFIX: &str = "t1:";
const KEY_LEN: usize = 32;

pub struct Titles {
    key: [u8; KEY_LEN],
}

impl Titles {
    /// Loads this computer's key, making one the first time.
    pub fn open(dir: &Path) -> Self {
        let path = dir.join("title-key");
        if let Ok(Ok(key)) = std::fs::read(&path).map(<[u8; KEY_LEN]>::try_from) {
            return Self { key };
        }
        let mut key = [0u8; KEY_LEN];
        if let Err(e) = getrandom::fill(&mut key) {
            log::error!("could not make a title key: {e}");
        }
        let saved = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&path, key));
        if let Err(e) = saved {
            // Titles still match until Mooring restarts; after that it falls
            // back to matching by app.
            log::error!("could not save the title key: {e}");
        }
        Self { key }
    }

    /// The same title always gives the same fingerprint. No title stays empty.
    pub fn fingerprint(&self, title: &str) -> String {
        if title.is_empty() {
            return String::new();
        }
        let hash = Sha256::new()
            .chain_update(self.key)
            .chain_update(title.as_bytes())
            .finalize();
        let hex: String = hash[..16].iter().map(|b| format!("{b:02x}")).collect();
        format!("{PREFIX}{hex}")
    }

    /// Scrambles titles just read from the screen.
    pub fn scramble(&self, mut windows: Vec<WindowState>) -> Vec<WindowState> {
        for window in &mut windows {
            window.title = self.fingerprint(&window.title);
        }
        windows
    }

    /// Scrambles a title saved by version 0.1.1 or earlier. True if it changed.
    pub fn convert_saved(&self, title: &mut String) -> bool {
        let done = title.is_empty()
            || title
                .strip_prefix(PREFIX)
                .is_some_and(|hex| hex.len() == 32 && hex.bytes().all(|b| b.is_ascii_hexdigit()));
        if !done {
            *title = self.fingerprint(title);
        }
        !done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::TestDir;

    #[test]
    fn same_title_same_fingerprint_and_no_text() {
        let dir = TestDir::new();
        let titles = Titles::open(&dir.0);
        let print = titles.fingerprint("Payslip November.pdf");
        assert_eq!(print, titles.fingerprint("Payslip November.pdf"));
        assert_ne!(print, titles.fingerprint("Payslip December.pdf"));
        assert!(!print.contains("Payslip"));
        assert_eq!(titles.fingerprint(""), "");
        // The key survives a restart.
        assert_eq!(
            print,
            Titles::open(&dir.0).fingerprint("Payslip November.pdf")
        );
    }

    /// Saved layouts hold these, so they must come out the same in every version.
    #[test]
    fn fingerprints_never_change() {
        let titles = Titles {
            key: std::array::from_fn(|i| i as u8),
        };
        assert_eq!(
            titles.fingerprint("Inbox — Kevin"),
            "t1:b046e8b29eedf654f9572fa5a2cf6516"
        );
    }

    #[test]
    fn each_computer_has_its_own_fingerprints() {
        let (a, b) = (TestDir::new(), TestDir::new());
        assert_ne!(
            Titles::open(&a.0).fingerprint("Inbox"),
            Titles::open(&b.0).fingerprint("Inbox")
        );
    }

    #[test]
    fn converts_old_titles_once() {
        let dir = TestDir::new();
        let titles = Titles::open(&dir.0);
        let mut title = "Inbox".to_string();
        assert!(titles.convert_saved(&mut title));
        assert_eq!(title, titles.fingerprint("Inbox"));
        assert!(!titles.convert_saved(&mut title));
        assert!(!titles.convert_saved(&mut String::new()));
    }
}
