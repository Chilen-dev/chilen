//! Tracks the last Chilen version the user has seen.
//!
//! Kept out of settings so it's written when the setup screen finishes, not whenever settings are
//! saved.

use std::{fs::read_to_string, io::ErrorKind, path::PathBuf, sync::LazyLock};

use log::{debug, warn};

use crate::VERSION;

static LAST_VERSION_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    let mut data_dir = crate::DATA_DIR
        .clone()
        .read()
        .unwrap()
        .as_ref()
        .unwrap()
        .clone();
    data_dir.push("last_version");
    data_dir
});

/// The version recorded in the marker file, or [`None`] when it's absent or unreadable.
///
/// [`None`] means the setup screen should be shown.
fn last_version() -> Option<String> {
    match read_to_string(LAST_VERSION_FILE.clone()) {
        Ok(content) => Some(content.trim().to_string()),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => {
            warn!("Couldn't read the last opened version; showing the setup screen: {e}");
            None
        }
    }
}

/// Whether the setup screen has been finished.
pub fn setup_finished() -> bool {
    last_version().is_some()
}

/// Records [`VERSION`] as seen.
pub fn mark_current() -> Result<(), String> {
    debug!("Recording the last opened version as {VERSION}");
    let writer = crate::writer()?;
    writer.schedule_write(bg_atomic_writer::SaveJob {
        path: LAST_VERSION_FILE.clone(),
        bytes: VERSION.as_bytes().to_vec(),
    });
    Ok(())
}
