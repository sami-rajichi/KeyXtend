//! The uncut folder, for the film about the keyboard: whole boxes at every moment, the films, and a list that says what
//! each shows and when. It is written only when the command line names a folder.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::moment::Pick;
use super::shelf::{EXT, stem, write};
use super::table::Moment;
use crate::out::say;

/// The folders for the pictures, the films and the test build's logs.
const PICTURES: &str = "pictures";
const FILMS: &str = "films";
const LOGS: &str = "logs";
/// What the name of a scene that failed gets, which no other name may end in, and what its line gives the reason by.
pub const FAILED_END: &str = "-failed";
const FAILED: &str = "failed";
/// The list.
const LIST: &str = "list.json";
/// Where the list holds its lines, what names each, and what its picture was taken by.
const LINES: &str = "files";
const FILE: &str = "file";
const STAMP: &str = "stamp";
/// What the list says of the films, once.
const NOTE: &str = "Times are in ms after the press, or after the first picture when nothing was pressed. A film is an \
                    animated PNG: every picture is whole and keeps its own time; browsers play pictures of 10 ms or \
                    less more slowly, ffmpeg does not.";

/// Whose a kept picture or film is.
#[derive(Debug, Clone, Copy)]
pub struct Of<'a> {
    /// The shot's, still's or scene's name.
    pub name: &'a str,
    /// Its language.
    pub lang: &'a str,
    /// Its look.
    pub look: &'a str,
}

/// The folder.
#[derive(Debug, Clone)]
pub struct Keep {
    dir: PathBuf,
}

/// The name of the file for `of` in `folder`, as the list has it.
fn file(folder: &str, of: Of) -> String {
    format!("{folder}/{}.{EXT}", stem(of.name, of.lang, of.look))
}

/// The name of what is kept of the scene `name` when it failed.
fn failed(name: &str) -> String {
    format!("{name}{FAILED_END}")
}

/// `at_us` in ms after `from_us`.
pub fn ms(at_us: i64, from_us: i64) -> f64 {
    let us = i32::try_from(at_us - from_us).unwrap_or(i32::MAX);
    f64::from(us) / 1000.0
}

/// How many pictures of the screen went by unseen, for a list; unknown when nobody can say.
pub fn lost_told(lost: Option<u32>) -> Value {
    lost.map_or_else(|| json!("unknown"), |n| json!(n))
}

/// `m` in words.
fn said(m: &Moment) -> String {
    match m {
        Moment::End => "at rest, at the scene's end".into(),
        Moment::Mark(name) => format!("at the mark {name}"),
        Moment::Hold(share) => format!("{:.0} % of the ring's time", share * 100.0),
        Moment::Burst(share) => format!("{:.0} % of the burst's time", share * 100.0),
    }
}

impl Keep {
    /// The folder `dir`, made with its parts when missing; its list must read.
    pub fn open(dir: &Path) -> Result<Self, String> {
        for part in [PICTURES, FILMS, LOGS] {
            let part = dir.join(part);
            fs::create_dir_all(&part).map_err(|e| format!("the uncut folder: {e}"))?;
        }
        let keep = Self {
            dir: dir.to_path_buf(),
        };
        keep.lines()?;
        Ok(keep)
    }

    /// The lines of the list as it is; none when there is no list yet, and refused when the file is another program's.
    fn lines(&self) -> Result<Vec<Value>, String> {
        let text = match fs::read_to_string(self.dir.join(LIST)) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("{LIST}: {e}")),
        };
        let list: Value = serde_json::from_str(&text).map_err(|e| format!("{LIST}: {e}"))?;
        let lines = list[LINES].as_array().cloned();
        lines.ok_or_else(|| format!("{LIST} is no list of kept pictures: name another folder"))
    }

    /// Writes the list with `lines`, sorted by their files.
    fn write(&self, mut lines: Vec<Value>) -> Result<(), String> {
        lines.sort_by_key(|l| l[FILE].as_str().map(str::to_string));
        let list = json!({ "note": NOTE, LINES: lines });
        let list = serde_json::to_string_pretty(&list).map_err(|e| format!("{LIST}: {e}"))?;
        write(&self.dir.join(LIST), list.as_bytes())
    }

    /// Writes `bytes` as `folder/<stem>.png` and its `line` into the list, in place of the last one: the file's name there.
    fn put(&self, folder: &str, of: Of, bytes: &[u8], mut line: Value) -> Result<String, String> {
        let file = file(folder, of);
        line[FILE] = json!(file);
        line["lang"] = json!(of.lang);
        line["look"] = json!(of.look);
        let mut lines = self.lines()?;
        lines.retain(|l| l[FILE] != line[FILE]);
        lines.push(line);
        write(&self.dir.join(&file), bytes)?;
        self.write(lines)?;
        Ok(file)
    }

    /// Keeps `log`, what the test build in the look `name` logged, in place of the last one; an empty one is not kept.
    pub fn log(&self, name: &str, log: &str) -> Result<(), String> {
        if log.is_empty() {
            return Ok(());
        }
        write(
            &self.dir.join(LOGS).join(format!("{name}.log")),
            log.as_bytes(),
        )
    }

    /// Keeps the whole box at a moment: what it shows, `about`, the moment, what it was taken by, `stamp`, and its times
    /// from `from_us`.
    pub fn picture(
        &self,
        of: Of,
        bytes: &[u8],
        (about, moment, stamp): (&str, &Moment, &str),
        (pick, from_us): (&Pick, i64),
    ) -> Result<(), String> {
        let line = json!({
            "shows": about, "moment": said(moment), "asked_ms": ms(pick.wanted_us, from_us),
            "shown_ms": ms(pick.shown_us, from_us), STAMP: stamp,
        });
        self.put(PICTURES, of, bytes, line).map(drop)
    }

    /// The bytes of the whole box that `picture` kept `of` a shot by the same `stamp`; one from before there were stamps is
    /// given with a word.
    pub fn uncut(&self, of: Of, stamp: &str) -> Result<Vec<u8>, String> {
        let file = file(PICTURES, of);
        let line = self.lines()?.into_iter().find(|l| l[FILE] == file);
        match line.as_ref().and_then(|l| l[STAMP].as_str()) {
            Some(own) if own != stamp => {
                return Err(format!(
                    "{file}: the scene or the app changed since, so it must be taken anew"
                ));
            }
            Some(_) => {}
            None => say!("{file} has no stamp: see whether its marks still fit"),
        }
        fs::read(self.dir.join(&file)).map_err(|e| format!("{file}: {e}"))
    }

    /// Keeps the film of a scene: what its pictures show, the time of each from `from_us`, and how many were lost.
    pub fn film(
        &self,
        of: Of,
        bytes: &[u8],
        about: &[&str],
        (times, from_us): (&[i64], i64),
        lost: Option<u32>,
    ) -> Result<(), String> {
        let at: Vec<f64> = times.iter().map(|t| ms(*t, from_us)).collect();
        let line = json!({
            "shows": about, "moment": "the whole scene", "lost": lost_told(lost), "at_ms": at,
        });
        self.put(FILMS, of, bytes, line).map(drop)
    }

    /// Keeps the last `picture` and the whole `film` of a scene that failed for `why`, with the time of each picture from
    /// `from_us`, in place of the last such ones: the film's name in the folder.
    pub fn failed(
        &self,
        of: Of,
        (picture, film): (&[u8], &[u8]),
        why: &str,
        (times, from_us): (&[i64], i64),
    ) -> Result<String, String> {
        let name = &failed(of.name);
        let of = Of { name, ..of };
        let at: Vec<f64> = times.iter().map(|t| ms(*t, from_us)).collect();
        self.put(PICTURES, of, picture, json!({ FAILED: why }))?;
        self.put(FILMS, of, film, json!({ FAILED: why, "at_ms": at }))
    }

    /// Takes away what `failed` kept of a scene that now passed: each file that stays, as another program holds it, and why.
    pub fn passed(&self, of: Of) -> Result<Vec<String>, String> {
        let name = &failed(of.name);
        let (mut gone, mut left) = (Vec::new(), Vec::new());
        for file in [PICTURES, FILMS].map(|folder| file(folder, Of { name, ..of })) {
            match fs::remove_file(self.dir.join(&file)) {
                Err(e) if e.kind() != ErrorKind::NotFound => left.push(format!("{file}: {e}")),
                _ => gone.push(json!(file)),
            }
        }
        let mut lines = self.lines()?;
        let all = lines.len();
        lines.retain(|l| !gone.contains(&l[FILE]));
        if lines.len() < all {
            self.write(lines)?;
        }
        Ok(left)
    }
}

#[cfg(test)]
mod tests {
    use kx_test_support::tempdir::TempDir;

    use super::*;

    const RING: Of = Of {
        name: "ring-half",
        lang: "en",
        look: "day",
    };
    const PICK: Pick = Pick {
        index: 3,
        wanted_us: 1_825_000,
        shown_us: 1_819_500,
    };

    fn list(dir: &TempDir) -> Value {
        let text = fs::read_to_string(dir.path().join(LIST)).expect("the list");
        serde_json::from_str(&text).expect("JSON")
    }

    #[test]
    fn a_kept_picture_says_what_it_shows_and_when() {
        let dir = TempDir::new("shots-keep").expect("a folder");
        let keep = Keep::open(dir.path()).expect("opens");
        let half = Moment::Hold(0.5);
        for _ in 0..2 {
            keep.picture(RING, b"png", ("The ring", &half, "a1"), (&PICK, 1_000_000))
                .expect("kept");
        }
        let files = &list(&dir)["files"];
        assert_eq!(
            files.as_array().map(Vec::len),
            Some(1),
            "taken again, it stands once"
        );
        assert_eq!(files[0]["file"], "pictures/ring-half-en-day.png");
        assert_eq!(files[0]["moment"], "50 % of the ring's time");
        assert_eq!(
            (&files[0]["asked_ms"], &files[0]["shown_ms"]),
            (&json!(825.0), &json!(819.5))
        );
        assert!(dir.path().join("pictures/ring-half-en-day.png").is_file());
    }

    #[test]
    fn a_kept_film_lists_the_time_of_each_picture() {
        let dir = TempDir::new("shots-keep").expect("a folder");
        let keep = Keep::open(dir.path()).expect("opens");
        let times = [900_000, 1_000_000, 1_006_900];
        keep.film(RING, b"film", &["The ring"], (&times, 1_000_000), Some(2))
            .expect("kept");
        let line = &list(&dir)["files"][0];
        assert_eq!(line["at_ms"], json!([-100.0, 0.0, 6.9]));
        assert_eq!(
            (&line["lost"], &line["file"]),
            (&json!(2), &json!("films/ring-half-en-day.png"))
        );
    }

    #[test]
    fn the_test_builds_log_is_kept_by_its_look() {
        let dir = TempDir::new("shots-keep").expect("a folder");
        let keep = Keep::open(dir.path()).expect("opens");
        for log in ["first", "second", ""] {
            keep.log("day", log).expect("kept");
        }
        let kept = fs::read_to_string(dir.path().join("logs/day.log"));
        assert_eq!(kept.expect("a log"), "second", "an empty one says nothing");
    }

    #[test]
    fn a_list_that_does_not_read_is_refused_before_a_run() {
        let dir = TempDir::new("shots-keep").expect("a folder");
        let list = dir.path().join(LIST);
        for other in ["no list", r#"{ "songs": [] }"#, "[]"] {
            fs::write(&list, other).expect("written");
            assert!(Keep::open(dir.path()).is_err(), "{other}");
        }
        fs::remove_file(&list).expect("removed");
        fs::create_dir(&list).expect("a folder in its place");
        assert!(Keep::open(dir.path()).is_err(), "one that is no file");
    }
}
