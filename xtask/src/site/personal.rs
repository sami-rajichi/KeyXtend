//! Finds personal data in a source and in each finished text, so none is published: an e-mail address, a person's folder,
//! or a web address that is neither on the site's list nor `example.com`. A fault never repeats what it found.

use kx_module_api::is_hidden;

use super::address::{Links, made_up};
use super::faults::{self, Faults};

/// The folders that hold each person's own, with `/` between their parts and in small letters.
const FOLDERS: [&str; 2] = ["/users/", "/home/"];
const AT: char = '@';
/// What starts a note in a text file, which no page shows.
const NOTE: char = '#';
/// The letters' joiners, which draw nothing either, but which words need.
const JOINERS: [char; 2] = ['\u{200c}', '\u{200d}'];

/// What `text` holds that no page may; in `prose`, a bare host counts too.
pub(super) fn found(text: &str, prose: bool, links: &Links) -> Vec<&'static str> {
    let host = "holds a web address off the site's list; in a text any name.ending counts, unless the \
                table lists it as a kind of file";
    // Both as it stands and as a person sees it, since a hidden character may split a word or part two.
    let seen = seen(text);
    let any = |check: &dyn Fn(&str) -> bool| check(text) || check(&seen);
    let all = [
        (any(&mail), "holds an e-mail address"),
        (any(&folder), "holds a person's folder"),
        (any(&|t| links.strange_in(t, prose)), host),
    ];
    all.into_iter()
        .filter_map(|(is, why)| is.then_some(why))
        .collect()
}

/// `text` as a person sees it, without the characters that draw nothing and take no room.
fn seen(text: &str) -> String {
    let unseen = |c: char| !c.is_whitespace() && (is_hidden(c) || JOINERS.contains(&c));
    text.chars().filter(|&c| !unseen(c)).collect()
}

/// Refuses each line of `body`, the source called `name`, that holds personal data. In `prose` a bare host counts too,
/// but not in a note, which may name a text as `welcome.hold`.
pub(super) fn check(name: &str, body: &str, prose: bool, links: &Links, faults: &mut Faults) {
    for (at, line) in body.lines().enumerate() {
        let mut why = found(line, false, links);
        if prose && !line.starts_with(NOTE) {
            why.extend(found(&typed(line), true, links));
        }
        for why in why {
            faults.add(faults::line(name, at + 1), why);
        }
    }
}

/// The words typed in `line` of a text file, without its places, whose names have dots of their own.
fn typed(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some((before, after)) = rest.split_once('{') {
        let Some((_, next)) = after.split_once('}') else {
            break;
        };
        out.extend([before, " "]);
        rest = next;
    }
    out + rest
}

/// Whether `line` holds an e-mail address that is not made up.
fn mail(line: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || "._%+-".contains(c);
    line.match_indices(AT).any(|(at, _)| {
        let after = &line[at + AT.len_utf8()..];
        let host = after.split(|c| !part(c)).next().unwrap_or_default();
        let host = host.trim_end_matches('.');
        line[..at].ends_with(part) && host.contains('.') && !made_up(host)
    })
}

/// Whether `line` holds the path of a folder inside a person's own.
fn folder(line: &str) -> bool {
    // A script writes each `\` twice.
    let line = line.to_lowercase().replace("\\\\", "/").replace('\\', "/");
    let named = |folder: &str| {
        line.match_indices(folder).any(|(at, _)| {
            !line[..at].ends_with(char::is_alphanumeric)
                && line[at + folder.len()..].starts_with(char::is_alphanumeric)
        })
    };
    FOLDERS.iter().any(|f| named(f))
}
