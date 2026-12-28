//! The folders F1 picks (Tools: SUSPECT FOLDER, SHADER CACHE FOLDER), from Darner's
//! `crate::panels::f1::base::core::folders`.
//!
//! The menu writes them to `%LOCALAPPDATA%\suspect\folders.txt` (in the Darner folder itself where
//! that is named from outside, [`file`]): the settings
//! live in the Darner folder, so they cannot say where that folder is. At a start, [`apply`]
//! puts them into the environment and, the first start after a pick, moves what was in the old
//! folders. The Darner folder (`SUSPECT_NATIVE_HOME`, default `%LOCALAPPDATA%\suspect`) holds the data
//! folder (`<home>\data`: settings, saves; `SUSPECT_NATIVE_DATA_DIR`) and, unless a shader cache folder
//! is picked, the shader cache (`<home>\cache-next`; `SUSPECT_NATIVE_CACHE_DIR`). If the home copy fails,
//! that run uses the old home and the next start retries. A variable set in Windows
//! (`setx SUSPECT_NATIVE_HOME ...`, a bench's own) wins over the file, and then nothing is moved.
//!
//! The file's lines (`KEY=value`), the same as Darner's:
//! - `SUSPECT_NATIVE_HOME`, `SUSPECT_NATIVE_CACHE_DIR`: the picked folders, empty for the default;
//! - `MOVE_HOME_FROM`, `MOVE_CACHE_FROM`: the folders in use when the pick was saved, until the
//!   next start has moved their files.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The file's name, in `%LOCALAPPDATA%\suspect`.
pub const FILE: &str = "folders.txt";
/// Set beside a variable when [`apply`] put it there, so a restart (which inherits the
/// environment) reads the file again instead of taking the variable as set in Windows.
pub const PICKED_HOME: &str = "SUSPECT_NATIVE_HOME_PICKED";
pub const PICKED_CACHE: &str = "SUSPECT_NATIVE_CACHE_DIR_PICKED";
pub const PICKED_DATA: &str = "SUSPECT_NATIVE_DATA_DIR_PICKED";
pub const HOME: &str = "SUSPECT_NATIVE_HOME";
pub const CACHE: &str = "SUSPECT_NATIVE_CACHE_DIR";
pub const DATA: &str = "SUSPECT_NATIVE_DATA_DIR";
/// The cache's folder in a Darner folder (`crate::config`'s default name).
pub const MOVE_HOME_FROM: &str = "MOVE_HOME_FROM";
pub const MOVE_CACHE_FROM: &str = "MOVE_CACHE_FROM";
pub const CACHE_IN_HOME: &str = "cache-next";

/// `%LOCALAPPDATA%\suspect`: the default Darner folder, where [`FILE`] is.
pub fn default_home() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()).map(|base| PathBuf::from(base).join("suspect-native"))
}

/// `%LOCALAPPDATA%\suspect\folders.txt`; in the Darner folder itself where that is named from outside (`SUSPECT_NATIVE_HOME` set in Windows or by a
/// launcher: an installation of its own, whose picks are not another's). The same place `suspect_core::folders::file` reads at a start.
pub fn file() -> Option<PathBuf> {
    file_for(outside(HOME).then(|| std::env::var_os(HOME)).flatten().map(PathBuf::from))
}

/// [`file`] for a Darner folder named from outside as `named` (none: it is not).
fn file_for(named: Option<PathBuf>) -> Option<PathBuf> {
    named.or_else(default_home).map(|home| home.join(FILE))
}

/// The Darner folder in use: `SUSPECT_NATIVE_HOME`, else [`default_home`].
pub fn home() -> Option<PathBuf> {
    std::env::var_os(HOME).filter(|v| !v.is_empty()).map(PathBuf::from).or_else(default_home)
}

/// The file's `KEY=value` lines (the last of a key wins).
pub fn parse(text: &str) -> Vec<(String, String)> {
    let mut all: Vec<(String, String)> = Vec::new();
    for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
        let (k, v) = (k.trim().to_owned(), v.trim().to_owned());
        if k.starts_with('#') {
            continue;
        }
        all.retain(|(old, _)| *old != k);
        all.push((k, v));
    }
    all
}

pub fn value<'a>(lines: &'a [(String, String)], key: &str) -> Option<&'a str> {
    lines.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

/// The file's lines as they are now (none without the file).
pub fn read() -> Vec<(String, String)> {
    file().and_then(|f| fs::read_to_string(f).ok()).map(|t| parse(&t)).unwrap_or_default()
}

/// The file's text for `lines`.
pub fn text(lines: &[(String, String)]) -> String {
    let mut text = String::from("# The folders picked in F1 (TOOLS). Empty: the default.\r\n");
    for (k, v) in lines {
        text.push_str(&format!("{k}={v}\r\n"));
    }
    text
}

fn picked(marker: &str) -> bool {
    std::env::var_os(marker).is_some_and(|v| v == "1")
}

/// Set from the outside: present and not put there by [`apply`].
pub fn outside(var: &str) -> bool {
    let marker = match var {
        HOME => PICKED_HOME,
        CACHE => PICKED_CACHE,
        _ => PICKED_DATA,
    };
    std::env::var_os(var).is_some_and(|v| !v.is_empty()) && !picked(marker)
}



/// Writes `text` to `path` through a new file put in its place.
pub fn write_whole(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let new = path.with_extension(format!("new-{}", std::process::id()));
    {
        let mut f = fs::File::create(&new)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
    }
    fs::rename(&new, path).inspect_err(|_| drop(fs::remove_file(&new)))
}


/// Writes the picks `picked` (`(SUSPECT_NATIVE_HOME or SUSPECT_NATIVE_CACHE_DIR, folder)`, empty for the default)
/// and, for the next start to move from, the folders this run uses (`home`, `cache`): an earlier
/// pick's, when no start has moved it yet, is kept. A cache in the Darner folder goes along when
/// that folder moves.
pub fn save_picks(picked: &[(&str, String)], home: &Path, cache: Option<&Path>) -> io::Result<()> {
    let Some(file) = file() else { return Err(io::Error::other("no %LOCALAPPDATA%")) };
    let mut lines = read();
    for (key, value) in picked {
        let from = if *key == HOME { MOVE_HOME_FROM } else { MOVE_CACHE_FROM };
        lines.retain(|(k, _)| k != key);
        lines.push(((*key).to_owned(), value.clone()));
        let now = if *key == HOME { Some(home) } else { cache };
        if let Some(now) = now
            && !lines.iter().any(|(k, _)| k == from)
        {
            lines.push((from.to_owned(), now.display().to_string()));
        }
    }
    if let Some(cache) = cache
        && picked.iter().any(|(k, _)| *k == HOME)
        && !lines.iter().any(|(k, _)| k == MOVE_CACHE_FROM)
    {
        lines.push((MOVE_CACHE_FROM.to_owned(), cache.display().to_string()));
    }
    write_whole(&file, &text(&lines))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_suspect_folder_named_from_outside_keeps_its_own_picks() {
        let named = PathBuf::from(r"D:\Suspect\data\native");
        assert_eq!(file_for(Some(named.clone())), Some(named.join(FILE)));
        // Not named: Darner's own place, as ever.
        assert_eq!(file_for(None), default_home().map(|home| home.join(FILE)));
    }
}
