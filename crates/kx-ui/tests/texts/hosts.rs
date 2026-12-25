//! Per-host texts (ADR-0065): each system reads its own text, a key ending in its name, before the plain one; the
//! bottom row's Ctrl, system key and Alt read as that system's keyboards print them; the Windows-only notices are
//! Windows' alone, and Snip's no-video note gives Windows' own advice there.

use crate::files::keys_of;
use kx_module_api::HostOs::{self, Linux, MacOs, Windows};
use kx_module_api::keys::{HIDDEN_RUN, SIMPLE_INSTALLED, SIMPLE_PORTABLE};
use kx_module_api::ports::Dim;
use kx_ui::i18n::keys::{SNIP_DIM, START_FAILED, snip_dim_id};
use kx_ui::{I18n, LANGS};

/// The bottom row's Ctrl, system key and Alt, by their board ids.
const ROW: [&str; 3] = ["ctrl", "win", "alt"];
/// What each host's keys print in each language (decision 3).
const PRINTED: [(&str, HostOs, [&str; 3]); 9] = [
    ("en", Windows, ["Ctrl", "Win", "Alt"]),
    ("en", MacOs, ["control", "cmd", "option"]),
    ("en", Linux, ["Ctrl", "Super", "Alt"]),
    ("fr", Windows, ["Ctrl", "Win", "Alt"]),
    ("fr", MacOs, ["ctrl", "cmd", "alt"]),
    ("fr", Linux, ["Ctrl", "Super", "Alt"]),
    ("ar", Windows, ["Ctrl", "Win", "Alt"]),
    ("ar", MacOs, ["control", "cmd", "option"]),
    ("ar", Linux, ["Ctrl", "Super", "Alt"]),
];
/// What readers hear of each host's keys in each language.
const HEARD: [(&str, HostOs, [&str; 3]); 9] = [
    ("en", Windows, ["Ctrl", "Windows key", "Alt"]),
    ("en", MacOs, ["Control", "Command", "Option"]),
    ("en", Linux, ["Ctrl", "Super key", "Alt"]),
    ("fr", Windows, ["Ctrl", "Touche Windows", "Alt"]),
    ("fr", MacOs, ["Contrôle", "Commande", "Option"]),
    ("fr", Linux, ["Ctrl", "Touche Super", "Alt"]),
    ("ar", Windows, ["مفتاح Ctrl", "مفتاح Windows", "مفتاح Alt"]),
    (
        "ar",
        MacOs,
        ["مفتاح Control", "مفتاح Command", "مفتاح Option"],
    ),
    ("ar", Linux, ["مفتاح Ctrl", "مفتاح Super", "مفتاح Alt"]),
];
/// The texts only Windows' code raises, which have no plain text (decision 5).
const WINDOWS_ONLY: [&str; 4] = [HIDDEN_RUN, SIMPLE_INSTALLED, SIMPLE_PORTABLE, START_FAILED];

/// The texts of language `tag` on `os`.
fn on(tag: &str, os: HostOs) -> I18n {
    I18n::new(kx_ui::find(tag).expect("a shipped language"), os)
}

/// Checks each row of `table` against group `group`'s texts for the bottom row's keys.
fn check(group: &str, table: &[(&str, HostOs, [&str; 3])]) {
    for (tag, os, want) in table {
        let t = on(tag, *os);
        let got = ROW.map(|id| t.text(&format!("{group}.{id}")));
        assert_eq!(got, *want, "{tag} {os:?} {group}");
    }
}

#[test]
fn the_bottom_rows_keys_print_as_each_systems_keyboards() {
    check("label", &PRINTED);
}

#[test]
fn readers_hear_each_systems_own_key_names() {
    check("key", &HEARD);
}

/// The host `key` names and its plain key, when it is a per-host text such as `label.win-macos`.
fn split(key: &str) -> Option<(HostOs, String)> {
    HostOs::owner(key).map(|(os, base)| (os, base.to_owned()))
}

/// `key`, or for a per-host text the plain key the code names, which each host reads as its own.
pub fn plain(key: String) -> String {
    split(&key).map_or(key, |(_, base)| base)
}

/// Each per-host key's plain key, by the host it names.
pub fn hosted(tag: &str) -> Vec<(HostOs, String)> {
    let lang = kx_ui::find(tag).expect("a shipped language");
    let keys = lang.files().flat_map(keys_of).collect::<Vec<_>>();
    keys.iter().filter_map(|k| split(k)).collect()
}

#[test]
fn every_per_host_text_reads_on_every_host_but_windows_own_notices() {
    for lang in &LANGS {
        let bases = hosted(lang.tag);
        assert!(
            bases.len() >= ROW.len(),
            "{}: the system key's texts",
            lang.tag
        );
        for (named, base) in bases {
            for os in HostOs::ALL {
                let only = WINDOWS_ONLY.contains(&base.as_str()) && os != Windows;
                let has = on(lang.tag, os).has(&base);
                assert_eq!(has, !only, "{} {os:?}: {base} ({named:?})", lang.tag);
            }
        }
        let t = on(lang.tag, Windows);
        assert!(WINDOWS_ONLY.iter().all(|k| t.has(k)), "{}", lang.tag);
    }
}

#[test]
fn a_hosts_own_text_comes_first_and_the_plain_one_serves_the_rest() {
    for lang in &LANGS {
        let (mac, linux) = (on(lang.tag, MacOs), on(lang.tag, Linux));
        assert_ne!(
            mac.text("label.ctrl"),
            linux.text("label.ctrl"),
            "{}",
            lang.tag
        );
        assert_eq!(
            linux.text("label.ctrl"),
            on(lang.tag, Windows).text("label.ctrl")
        );
        assert_eq!(mac.host(), MacOs);
    }
}

#[test]
fn no_video_gives_windows_own_advice_there_and_the_plain_note_elsewhere() {
    let key = format!("{SNIP_DIM}{}", snip_dim_id(Dim::NoVideo));
    for lang in &LANGS {
        let all = HostOs::ALL.map(|os| on(lang.tag, os));
        assert!(all.iter().all(|t| t.has(&key)), "{}", lang.tag);
        let [windows, mac, linux] = all.map(|t| t.text(&key));
        assert_eq!(mac, linux, "{}", lang.tag);
        assert_ne!(windows, mac, "{}: Windows' own advice", lang.tag);
    }
}
