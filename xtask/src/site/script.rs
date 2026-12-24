//! The site's scripts, joined into one in the order of their names. Their comments stay, as only a JavaScript reader could
//! tell a comment from the text of a string.

use super::faults::{self, Faults};
use super::sources::{File, end_line};

/// What would end the page's script or hide its end, and what starts a place no script has.
const ENDS: [&str; 3] = ["</script", "<script", "<!--"];
const PLACE: &str = "{{";
/// A quoted address without a scheme, and the schemes a browser reads as one also without their two slashes.
const HOSTS: [&str; 3] = ["\"//", "'//", "`//"];
const SCHEMES: [&str; 2] = ["http:", "https:"];
const SLASHES: &str = "//";
/// What quotes a string, and what joins it to another.
const QUOTES: [char; 3] = ['"', '\'', '`'];
const JOIN: char = '+';

/// The scripts of `files`, in their order; a name in `banned` may not stand in one.
pub(super) fn join(files: &[File], banned: &[String], faults: &mut Faults) -> String {
    let mut out = String::new();
    for file in files {
        for (at, line) in file.body.lines().enumerate() {
            check(&faults::line(&file.name, at + 1), line, banned, faults);
        }
        out.push_str(&file.body);
        end_line(&mut out);
    }
    out
}

/// Refuses what the page's script may not hold in `line`, which stands at `at`.
fn check(at: &str, line: &str, banned: &[String], faults: &mut Faults) {
    let small = line.to_lowercase();
    if ENDS.iter().any(|end| small.contains(end)) {
        faults.add(at, "this would end the page's script");
    }
    if line.contains(PLACE) {
        faults.add(
            at,
            "a {{ is left over, as facts and texts come in the page's data",
        );
    }
    if elsewhere(&small) {
        faults.add(at, "this would load from elsewhere");
    }
    for name in names(line).filter(|n| banned.iter().any(|b| b == n)) {
        let why = "may not stand in a script, as it can load, send, keep or run something";
        faults.add(at, format!("{name} {why}"));
    }
}

/// Whether `line`, in small letters, holds an address a browser would take from another host.
fn elsewhere(line: &str) -> bool {
    // A string may write each `/` as `\/`.
    let plain = line.replace("\\/", "/");
    let whole = |scheme: &str| {
        let mut found = line.match_indices(scheme);
        found.all(|(at, _)| {
            let after = &line[at + scheme.len()..];
            after.starts_with(SLASHES) || alone(&line[..at], after)
        })
    };
    HOSTS.iter().any(|start| plain.contains(start)) || !SCHEMES.into_iter().all(whole)
}

/// Whether a string holds only what stands between `before` and `after`, and is joined to nothing, as in a comparison.
fn alone(before: &str, after: &str) -> bool {
    QUOTES.iter().any(|&quote| {
        let ends = (before.strip_suffix(quote), after.strip_prefix(quote));
        let (Some(before), Some(after)) = ends else {
            return false;
        };
        !before.trim_end().ends_with(JOIN) && !after.trim_start().starts_with(JOIN)
    })
}

/// The names in a line of a script, in comments and strings too.
fn names(line: &str) -> impl Iterator<Item = &str> {
    line.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
}
