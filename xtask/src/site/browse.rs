//! Opens the test page in a browser without a window: runs the page's own tests, saves pictures of named moments,
//! measures how long things take, or draws what stands in for pictures of the app. What there is to do stands in
//! `site/tests/`; this only opens the page and tells.

mod speed;
mod standins;

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::Deserialize;

use self::speed::Table;
use self::standins::StandIns;
use super::browser::{self, Browser, BrowserConfig, Room, Tab};
use super::shots::Shot;
use crate::devtools::paths;

/// What the test page is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Job {
    /// Its tests.
    Test,
    /// A picture of each of its named moments.
    Stills,
    /// How long things take in it.
    Speed,
    /// Pictures that stand in for those of the running app until these are taken.
    StandIns,
}

impl Job {
    /// Its name in the page's scripts.
    fn key(self) -> &'static str {
        match self {
            Self::Test => "test",
            Self::Stills => "stills",
            Self::Speed => "speed",
            Self::StandIns => "standIns",
        }
    }
}

/// One line the page answers with.
#[derive(Debug, Clone, PartialEq, Deserialize)]
struct Told {
    name: String,
    /// What is wrong, if anything.
    fault: Option<String>,
    /// What was measured, and the most it may be.
    value: Option<f64>,
    most: Option<f64>,
    /// The picture of the app that was drawn.
    shot: Option<Shot>,
}

/// What was done so far: how many tests or times, how many red, and the times themselves.
#[derive(Default)]
struct Score {
    done: usize,
    red: usize,
    table: Table,
    shots: Vec<Shot>,
}

impl Score {
    /// Counts what the page `told` in `room`, and prints what is red.
    fn take(&mut self, room: &Room, told: &[Told]) {
        for one in told {
            self.done += 1;
            self.table.add(&room.name, one);
            self.shots.extend(one.shot.clone());
            if let Some(why) = &one.fault {
                self.red += 1;
                println!("red: {}: {}: {why}", room.name, one.name);
            }
        }
    }

    /// Adds what was done beside this.
    fn join(&mut self, other: Self) {
        self.done += other.done;
        self.red += other.red;
        self.table.join(other.table);
        self.shots.extend(other.shots);
    }

    /// The summary of `job`, or why it is red.
    fn end(self, job: Job) -> Result<String, String> {
        let red = self.red + self.table.print();
        let line = format!("{}: {} done, {red} red", job.key(), self.done);
        if red > 0 || self.done == 0 {
            return Err(format!("site {line}"));
        }
        Ok(line)
    }
}

/// Does `job` on the test page in the folder `dir`, in the rooms whose names start with `only`; gives the summary, or why
/// it is red. The site's sources lie in `from`.
pub(super) fn run(
    job: Job,
    only: &str,
    config: &BrowserConfig,
    (dir, from): (&Path, &Path),
) -> Result<String, String> {
    browser::sweep(dir);
    let drawn = StandIns::read(from)?;
    let work = Work {
        job,
        url: address(&dir.join(&config.page)),
        pictures: match job {
            Job::StandIns => drawn.folder.clone(),
            _ => dir.join(&config.stills),
        },
        left: Mutex::default(),
    };
    let mut first = Browser::start(config, dir, 0)?;
    let mut all = rooms(&mut first.tab, &work.url, job)?;
    all.retain(|room| room.name.starts_with(only));
    if job == Job::StandIns {
        all.retain(|room| !drawn.is_real(&room.name));
    }
    // Two browsers side by side would slow each other, so the times are taken by one.
    let most = if job == Job::Speed { 1 } else { config.at_once };
    let many = most.min(all.len());
    work.left
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .extend(all);
    let work = &work;
    std::thread::scope(|scope| {
        let beside: Vec<_> = (1..many)
            .map(|n| scope.spawn(move || work.all(&mut Browser::start(config, dir, n)?.tab)))
            .collect();
        let mut score = work.all(&mut first.tab)?;
        for one in beside {
            score.join(one.join().map_err(|_| "a browser's thread stopped")??);
        }
        if job == Job::StandIns {
            drawn.write(std::mem::take(&mut score.shots))?;
        }
        score.end(job)
    })
}

/// What the browsers share: what they are asked for, and the rooms nobody has taken yet.
struct Work {
    job: Job,
    url: String,
    pictures: PathBuf,
    left: Mutex<VecDeque<Room>>,
}

impl Work {
    /// Takes room after room in `tab` until none is left.
    fn all(&self, tab: &mut Tab) -> Result<Score, String> {
        let mut score = Score::default();
        let next = || {
            let mut left = self.left.lock().unwrap_or_else(PoisonError::into_inner);
            left.pop_front()
        };
        while let Some(room) = next() {
            for _ in 0..room.times {
                score.take(&room, &self.one(tab, &room)?);
            }
        }
        Ok(score)
    }

    /// Opens the page in `room` once, and gives what it told and what the browser complained of.
    fn one(&self, tab: &mut Tab, room: &Room) -> Result<Vec<Told>, String> {
        tab.open(&self.url, room)?;
        let asked = format!("Tests.run(\"{}\", \"{}\")", self.job.key(), room.name);
        let mut told: Vec<Told> = serde_json::from_value(tab.ask(&asked)?)
            .map_err(|e| format!("its answer did not read: {e}"))?;
        if matches!(self.job, Job::Stills | Job::StandIns) {
            save(&self.pictures, &room.name, &tab.picture()?)?;
        }
        told.extend(tab.leave()?.into_iter().map(complaint));
        Ok(told)
    }
}

/// The window in which the page is only asked what there is to do.
const ASKED_IN: (u32, u32) = (800, 600);

/// The rooms the page at `url` has something for `job` in.
fn rooms(tab: &mut Tab, url: &str, job: Job) -> Result<Vec<Room>, String> {
    let first = Room {
        name: String::new(),
        wide: ASKED_IN.0,
        high: ASKED_IN.1,
        sharp: 1.0,
        dark: false,
        still: true,
        times: 1,
    };
    tab.open(url, &first)?;
    let rooms = tab.ask(&format!("Tests.rooms(\"{}\")", job.key()))?;
    serde_json::from_value(rooms).map_err(|e| format!("the page's rooms did not read: {e}"))
}

/// What the browser complained of, as a line of the page's.
fn complaint(why: String) -> Told {
    Told {
        name: "the browser's own complaint".to_owned(),
        fault: Some(why),
        value: None,
        most: None,
        shot: None,
    }
}

/// Writes the picture `name` into the folder `dir`.
fn save(dir: &Path, name: &str, picture: &[u8]) -> Result<(), String> {
    let file = dir.join(format!("{name}.png"));
    let done = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&file, picture));
    done.map_err(|e| format!("{}: {e}", paths::text(&file)))?;
    println!("{}", paths::text(&file));
    Ok(())
}

/// `file` as an address a browser opens.
fn address(file: &Path) -> String {
    let whole: PathBuf = file.canonicalize().unwrap_or_else(|_| file.to_path_buf());
    let text = paths::text(&whole).replace('\\', "/");
    // Windows starts a whole path with `\\?\`, which no browser reads.
    let text = text.trim_start_matches("//?/").trim_start_matches('/');
    let safe = |c: char| c.is_ascii_alphanumeric() || "/:._-~".contains(c);
    let mut out = String::from("file:///");
    for c in text.chars() {
        if safe(c) {
            out.push(c);
            continue;
        }
        for byte in c.encode_utf8(&mut [0; 4]).bytes() {
            // Writing to a string cannot fail.
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_becomes_an_address_with_its_odd_letters_written_out() {
        assert_eq!(
            address(Path::new("/no such/é.html")),
            "file:///no%20such/%C3%A9.html"
        );
        assert_eq!(address(Path::new("C:\\a\\b.html")), "file:///C:/a/b.html");
    }
}
