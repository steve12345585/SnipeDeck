//! The stable settings folder by the platform's convention, shared with `snipedeck-cli`, which
//! finds the open window's agent connection and the agent settings there (`app_dirs.rs` has the
//! whole resolution, Nightly profiles included).

use std::ffi::OsString;
use std::path::PathBuf;

/// The platform's settings directory. Read from the environment every call, so tests can vary it.
pub fn platform_dir(env: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let dir = if cfg!(target_os = "macos") {
        env("HOME").map(|h| PathBuf::from(h).join("Library/Application Support/SnipeDeck"))
    } else if cfg!(windows) {
        env("APPDATA").map(|a| PathBuf::from(a).join("SnipeDeck"))
    } else {
        // An empty or relative XDG_CONFIG_HOME is ignored, as the XDG Base Directory spec says.
        env("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|c| c.is_absolute())
            .or_else(|| env("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|c| c.join("snipedeck"))
    };
    dir.map(|d| legacy_dir(&d).unwrap_or(d))
}

/// The DeckCraft-era settings folder, adopted when it exists and `dir` does not yet, so an
/// upgrade keeps its settings instead of starting empty.
fn legacy_dir(dir: &PathBuf) -> Option<PathBuf> {
    let legacy = match dir.file_name()?.to_str()? {
        "SnipeDeck" => "DeckCraft",
        "snipedeck" => "deckcraft",
        _ => return None,
    };
    let old = dir.with_file_name(legacy);
    (!dir.exists() && old.is_dir()).then_some(old)
}
