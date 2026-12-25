//! The command itself: reads what is asked for, says what it will take and how long, and refuses what cannot work before
//! anything opens or changes.

use std::time::Instant;

use kx_mod_mouse::{ID as MOUSE, MouseSettings, SPEC as MOUSE_SPEC};
use kx_module_api::ports::{LayoutId, LayoutSource};
use kx_platform::ui::SystemLook;
use kx_platform_windows::{WinLayouts, WinLook};
use kx_settings::peek_section;
use serde_json::{Value, json};

use super::clear::live;
use super::harvest::{MEASURED, Out};
use super::keep::Keep;
use super::plan::{Pace, Plan};
use super::rig::Here;
use super::shelf::Shelf;
use super::table::{Lang, Shots};
use super::{COMMAND, ask, rehearse, session};
use crate::config::GatesConfig;
use crate::mouseguard::Mouse;
use crate::out::{self, say};
use crate::{capture, cli, config, fit};

/// What a run is called in the results.
const NAME: &str = "book";
/// Seconds in a minute.
const MINUTE: f64 = 60.0;

/// The mouse settings the test build starts with: the shipped ones under the table's own.
pub fn mouse(table: &Shots) -> Result<MouseSettings, String> {
    peek_section(Some(&table.app.settings), MOUSE, &MOUSE_SPEC)
        .map_err(|e| format!("the mouse settings: {e}"))
}

/// How long the hand and the app take, by the settings.
fn pace(cfg: &GatesConfig) -> Result<Pace, String> {
    Ok(Pace {
        go: cfg.shots.time.go_ms,
        click: cfg.sim.click_ms.saturating_add(cfg.timing.poll_ms),
        hold: u64::from(mouse(&cfg.shots)?.hold_ms),
    })
}

/// The first installed layout of each of `langs`; refused, naming the language, before anything changes.
fn layouts(langs: &[&Lang], source: &dyn LayoutSource) -> Result<Vec<LayoutId>, String> {
    let find = |l: &&Lang| {
        capture::find(source, &l.name).ok_or_else(|| {
            format!(
                "no keyboard layout for {} is installed, so nothing was taken",
                l.name
            )
        })
    };
    langs.iter().map(find).collect()
}

/// The folders the pictures go to, which must be there and hold lists that read.
fn folders(cfg: &GatesConfig, keep: Option<&std::path::Path>) -> Result<Out, String> {
    let table = &cfg.shots;
    let site = out::full(&cfg.dir.join(&table.site));
    Ok(Out {
        shelf: Shelf::open(&site, &table.pictures, &table.list)?,
        keep: keep.map(Keep::open).transpose()?,
        palette: table.palette,
        rest_ms: table.time.settle_ms,
    })
}

/// Runs the command with the words `rest` after its name.
pub fn run(rest: &[String]) -> Result<Value, String> {
    let ask = ask::parse(rest)?;
    if ask.windows {
        return Ok(live::told());
    }
    let cfg = config::load()?;
    let plan = Plan::new(&cfg.shots, &ask, pace(&cfg)?)?;
    say!("{}", plan.said());
    if ask.plan {
        let mut told = plan.told();
        let held = rehearsed(&cfg, &plan);
        told["holds"] = held.map_or_else(|why| json!(why), |()| json!(true));
        return Ok(told);
    }
    if ask.again {
        let (out, here) = (folders(&cfg, ask.keep.as_deref())?, here(&cfg)?);
        rehearse::each(here.set(), &plan, |played, job, of| {
            out.again(played, job, of)
        })?;
        return Ok(json!({ "again": plan.told() }));
    }
    fit::held_fits(&cfg, COMMAND, plan.ms)?;
    let layouts = layouts(&plan.langs, &WinLayouts)?;
    let out = folders(&cfg, ask.keep.as_deref())?;
    cli::guarded(&cfg, (COMMAND, NAME), Mouse::Drives, |ctx| {
        let began = Instant::now();
        let got = session::take(ctx, &plan, &layouts, &out);
        let took = began.elapsed().as_secs_f64() / MINUTE;
        say!("took {took:.1} min, {} were expected", plan.minutes());
        Ok(told(&plan, &out, &got, took))
    })
}

/// This PC for the table of `cfg`.
fn here(cfg: &GatesConfig) -> Result<Here<'_>, String> {
    Here::read(&cfg.dir, &cfg.shots, &WinLook.read())
}

/// Plays all of `plan` on a made-up stage for this screen: why a picture could not hold what the page needs.
fn rehearsed(cfg: &GatesConfig, plan: &Plan) -> Result<(), String> {
    rehearse::all(here(cfg)?.set(), plan)
}

/// The result: what was asked and taken, how long it took, and a pass only when nothing is missing and every part, size and
/// pointer was measured as wanted. A run that broke off says why beside all that it has.
fn told(plan: &Plan, out: &Out, got: &session::Taken, took: f64) -> Value {
    let names = plan
        .jobs
        .iter()
        .flat_map(|j| &j.shots)
        .map(|s| s.name.as_str());
    let (uneven, why) = match out.shelf.uneven(names) {
        Ok(uneven) => (uneven, None),
        Err(why) => (Vec::new(), Some(why)),
    };
    let of = |p: &'_ Value| MEASURED.map(|what| p.get(what).cloned());
    let measured = got.pictures.iter().flat_map(of).flatten();
    let mut all = got.parts.iter().cloned().chain(measured);
    let true_all = all.all(|v| v["true"] == json!(true));
    // A run that measured no part of the keyboard proves nothing of it.
    let whole = uneven.is_empty() && got.missed.is_empty() && !got.parts.is_empty() && true_all;
    let error = got.error.clone().or(why);
    let mut told = json!({
        "gate": COMMAND.to_uppercase(), "name": NAME, "asked": plan.told(), "minutes": took,
        "facts": got.facts, "parts": got.parts, "pictures": got.pictures, "films": got.films, "missed": got.missed,
        "uneven": uneven, "copies": got.copies, "pass": out::pass(error.is_none(), whole),
    });
    if let Some(why) = error {
        told["error"] = json!(why);
    }
    told
}

#[cfg(test)]
mod tests {
    use kx_platform_fake::FakeLayoutSource;
    use kx_test_support::tempdir::TempDir;

    use super::*;
    use crate::shots::table::tests::shipped;

    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_string).collect()
    }

    #[test]
    fn the_plan_alone_says_what_a_run_would_take_and_opens_nothing() {
        let got = run(&words("--plan --only mouse-ring --lang en --look day")).expect("a plan");
        assert_eq!((&got["pictures"], &got["minutes"]), (&json!(1), &json!(1)));
        assert_eq!(got["scenes"][0]["takes"], json!(["mouse-ring"]));
        assert!(got["holds"] == json!(true) || got["holds"].is_string());
        assert!(run(&words("--plan --only none")).is_err());
    }

    #[test]
    fn the_windows_alone_are_listed_without_a_run() {
        let got = run(&words("--windows")).expect("a list");
        assert!(got["seen"].is_array() && got.get("pass").is_none(), "{got}");
    }

    #[test]
    fn a_language_without_a_layout_is_named_before_anything_changes() {
        let table = shipped();
        let langs: Vec<_> = table.lang.iter().collect();
        let why = layouts(&langs, &FakeLayoutSource::new(Vec::new())).expect_err("none installed");
        assert!(why.contains("en"), "{why}");
    }

    #[test]
    fn the_folders_lie_where_the_website_is() {
        let cfg = config::load().expect("settings");
        let dir = TempDir::new("shots-run").expect("a folder");
        let mut own = cfg.clone();
        own.shots.site = dir.path().into();
        assert!(folders(&own, Some(&dir.path().join("keep"))).is_ok());
        assert!(dir.path().join("pictures/shots").is_dir());
        let site = out::full(&cfg.dir.join(&cfg.shots.site));
        assert!(
            site.join("shell.html").is_file() && site.join("pages").is_dir(),
            "{} is not the website's folder",
            site.display()
        );
        own.shots.site = dir.path().join("none");
        assert!(folders(&own, None).is_err());
    }

    #[test]
    fn the_mouse_settings_are_the_shipped_ones_under_the_tables() {
        let mut table = shipped();
        let shipped = MouseSettings::from_defaults().expect("defaults");
        assert_eq!(mouse(&table), Ok(shipped));
        let own = "[mouse]\nhold_ms = 900".parse().expect("TOML");
        table.app.settings = own;
        assert_eq!(mouse(&table).map(|m| m.hold_ms), Ok(900));
    }

    /// What `run` tells of a whole plan after `got`.
    fn told_of(got: &session::Taken) -> Value {
        let table = shipped();
        let pace = Pace {
            go: 1,
            click: 1,
            hold: 1,
        };
        let plan = Plan::new(&table, &ask::Ask::default(), pace).expect("a plan");
        let dir = TempDir::new("shots-run").expect("a folder");
        let mut cfg = config::load().expect("settings");
        cfg.shots.site = dir.path().into();
        let out = folders(&cfg, None).expect("folders");
        told(&plan, &out, got, 1.0)
    }

    #[test]
    fn a_part_or_a_size_that_is_off_makes_it_no_full_pass() {
        let pass = |part: Value, picture: &Value| {
            let got = session::Taken {
                parts: vec![json!({ "true": part })],
                pictures: vec![picture.clone()],
                ..Default::default()
            };
            told_of(&got)["pass"].clone()
        };
        let (yes, no, part) = (
            json!({ "true": true }),
            json!({ "true": false }),
            json!(true),
        );
        let (full, partial) = (json!(true), json!(out::PARTIAL));
        let mut good = json!({});
        assert_eq!(pass(part.clone(), &good), full, "nothing to measure");
        for what in MEASURED {
            good[what] = yes.clone();
        }
        assert_eq!(pass(part.clone(), &good), full);
        for (what, value) in MEASURED.iter().flat_map(|w| [(w, &no), (w, &Value::Null)]) {
            let mut bad = good.clone();
            bad[what] = value.clone();
            assert_eq!(pass(part.clone(), &bad), partial, "{what} {value}");
        }
        assert_eq!(pass(json!(false), &good), partial);
        assert_eq!(pass(Value::Null, &good), partial, "a part not measured");
        let none = told_of(&session::Taken {
            pictures: vec![good],
            ..Default::default()
        });
        assert_eq!(none["pass"], partial, "no part was measured at all");
    }

    #[test]
    fn an_extra_picture_that_was_missed_is_told() {
        let missed = session::Taken {
            missed: vec![json!({ "still": "ring-full" })],
            ..Default::default()
        };
        let told = told_of(&missed);
        assert_eq!(told["pass"], json!(out::PARTIAL));
        assert_eq!(told["missed"][0]["still"], json!("ring-full"));
    }

    #[test]
    fn a_run_that_broke_off_gives_back_all_it_has_and_its_reason() {
        let told = told_of(&session::Taken {
            error: Some("the screen went away".into()),
            facts: json!({ "hz": 60 }),
            films: vec![json!({ "try": 1, "longest_ms": 90.0 })],
            copies: vec![json!({ "gone": "quit" })],
            ..Default::default()
        });
        assert_eq!(told["error"], json!("the screen went away"));
        assert_eq!(told["pass"], json!(false));
        assert_eq!(told["facts"]["hz"], json!(60));
        assert_eq!(told["films"][0]["try"], json!(1));
        assert_eq!(told["copies"][0]["gone"], json!("quit"));
    }
}
