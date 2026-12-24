//! The folder a browser of ours lives in while it runs. A command that was ended from outside leaves its own behind,
//! and the browser with it; the next command puts both away.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::json;

use super::{LOOK, LOOKS, socket_of, tab::Tab};
use crate::devtools::paths;

/// What the folders' names start with, before the command's own number.
const OURS: &str = "browser-";
/// The file a running command holds locked, and the browser's profile beside it.
const LOCK: &str = "lock";
const PROFILE: &str = "profile";
/// The folder the browser has for what it would leave in the person's own temp folder.
const TEMP: &str = "temp";
/// How long a browser that was left may take for an answer.
const PATIENCE: Duration = Duration::from_secs(5);
/// What the browser tells of itself, and where it says how it was started.
const ASKED: &str = "SystemInfo.getInfo";
const STARTED: &str = "commandLine";

/// A folder with an empty profile. It goes when this is dropped.
#[derive(Debug)]
pub(super) struct Home {
    dir: PathBuf,
    /// Held locked for as long as this lives; the system lets go of it however the command ends.
    lock: Option<File>,
}

impl Home {
    /// Makes the folder of browser `name` in `under`.
    pub(super) fn new(under: &Path, name: &str) -> io::Result<Self> {
        let dir = under.join(format!("{OURS}{name}"));
        for inside in [PROFILE, TEMP] {
            fs::create_dir_all(dir.join(inside))?;
        }
        let lock = File::create(dir.join(LOCK))?;
        lock.try_lock()?;
        Ok(Self {
            dir,
            lock: Some(lock),
        })
    }

    pub(super) fn profile(&self) -> PathBuf {
        self.dir.join(PROFILE)
    }

    pub(super) fn temp(&self) -> PathBuf {
        self.dir.join(TEMP)
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = self.lock.take();
        tell(forget(&self.dir));
    }
}

/// Puts away what commands that were ended from outside left in the folder `under`: their browsers and their folders.
/// What a running command holds stays.
pub(super) fn sweep(under: &Path) {
    for entry in fs::read_dir(under).into_iter().flatten().flatten() {
        let dir = entry.path();
        if entry.file_name().to_string_lossy().starts_with(OURS) && dir.is_dir() && !held(&dir) {
            close(&dir.join(PROFILE));
            tell(forget(&dir));
        }
    }
}

/// Whether a running command holds `dir`.
fn held(dir: &Path) -> bool {
    let lock = File::open(dir.join(LOCK));
    lock.is_ok_and(|lock| lock.try_lock().is_err())
}

/// Ends the browser that still runs with `profile`, once it says itself that it was started with it.
fn close(profile: &Path) {
    let Some(Ok(socket)) = socket_of(profile, PATIENCE) else {
        return;
    };
    let mut tab = Tab::over(socket);
    let said = tab.call(ASKED, &json!({})).unwrap_or_default();
    if said[STARTED]
        .as_str()
        .is_some_and(|line| line.contains(&paths::text(profile)))
    {
        tab.quit();
    }
}

/// Removes the folder `dir`. Windows may hold its files a moment after the browser's end, so it is tried again.
fn forget(dir: &Path) -> Result<(), String> {
    let mut last = None;
    for _ in 0..LOOKS {
        match fs::remove_dir_all(dir) {
            Err(e) if dir.exists() => last = Some(e),
            _ => return Ok(()),
        }
        std::thread::sleep(LOOK);
    }
    let why = last.map_or(String::new(), |e| e.to_string());
    Err(format!("{}: {why}", paths::text(dir)))
}

/// Says that a folder stays, which spoils nothing: the next command tries again.
fn tell(gone: Result<(), String>) {
    if let Err(why) = gone {
        println!("site: a test browser's folder could not be removed: {why}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn what_an_ended_command_left_goes_and_what_a_running_one_holds_stays() {
        let under = TempDir::new("browsers");
        let under = under.path();
        let mine = Home::new(under, "1").unwrap();
        // A command that was ended let go of its lock and left the rest; one may have been ended before it had a lock.
        for left in ["2", "3"] {
            fs::create_dir_all(under.join(format!("{OURS}{left}")).join(PROFILE)).unwrap();
        }
        fs::write(under.join(format!("{OURS}2")).join(LOCK), "").unwrap();
        fs::create_dir_all(under.join("stills")).unwrap();
        sweep(under);
        let mut names: Vec<_> = fs::read_dir(under)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert_eq!(names, ["browser-1", "stills"]);
        assert!(mine.profile().is_dir() && mine.temp().is_dir());
        drop(mine);
        assert!(!under.join("browser-1").exists());
    }

    #[test]
    fn a_folder_that_cannot_be_removed_is_told() {
        let under = TempDir::new("browser-file");
        let file = under.path().join("a file");
        fs::write(&file, "").unwrap();
        assert!(forget(&file).unwrap_err().contains("a file"));
    }
}
