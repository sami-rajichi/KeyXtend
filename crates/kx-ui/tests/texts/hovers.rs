//! What a pointer that rests on a window ends there (`cpp/still.h`): only hovers that show a name or a light. A window
//! with a hover that starts, stops or keeps something never asks for it.

use crate::markup::code;
use crate::qml_files;
use std::collections::BTreeMap;

/// The element that makes a file a window's, and what a window says to have its hovers end.
const WINDOW: &str = "Window";
const ASKS: &str = "readonly property bool hoverEnds: true";
/// The code that looks for it, from this crate, and the name it reads.
const READER: &str = "cpp/still.h";
const NAME: &str = "hoverEnds";
/// How QML loads a part by its file, which `windows` cannot follow, and the one file that does: for the churn, which is
/// no window's part.
const BY_FILE: &str = ".qml\"";
const CHURNS: &str = "App.qml";
/// What every hover needs one of, and what a hover does something through.
const HOVERS: [&str; 2] = ["hoverEnabled: true", "HoverHandler {"];
const DOES: [&str; 4] = [
    "HoverHandler {",
    "onEntered:",
    "onExited:",
    "onPositionChanged:",
];
/// The one hover among those that only shows: the scroll pad's, for its outline.
const OUTLINE: &str = "DPad.qml";
/// What a hover's change may do: say a name, within this many lines.
const CHANGED: &str = "onContainsMouseChanged:";
const SAYS: [&str; 2] = ["tip(", "hint("];
const LINES: usize = 4;
/// The windows whose hover does something: the voice bar stays while the pointer is on it, Snip's editor previews a shape
/// between two clicks, and its overlay follows the pointer.
const KEPT: [&str; 3] = ["SnipEditor.qml", "SnipOverlay.qml", "VoiceBar.qml"];

/// Whether the code `text` makes an element `kind`.
fn uses(text: &str, kind: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
    let open = format!("{kind} {{");
    text.match_indices(&open)
        .any(|(i, _)| !text[..i].chars().next_back().is_some_and(word))
}

/// Each window's file with the code of the files it is made of, its own first and other windows' left out.
fn windows() -> BTreeMap<String, Vec<(String, String)>> {
    let strip = |t: String| t.lines().map(code).collect::<Vec<_>>().join("\n");
    let files: BTreeMap<_, _> = qml_files()
        .into_iter()
        .map(|(n, t)| (n, strip(t)))
        .collect();
    let is_window = |n: &str| files.get(n).is_some_and(|t| uses(t, WINDOW));
    let made_of = |window: &String| {
        let mut names = vec![window.clone()];
        let mut at = 0;
        while let Some(text) = names.get(at).and_then(|n| files.get(n)) {
            for name in files.keys() {
                let kind = name.trim_end_matches(".qml");
                if !names.contains(name) && !is_window(name) && uses(text, kind) {
                    names.push(name.clone());
                }
            }
            at += 1;
        }
        names
            .into_iter()
            .map(|n| (n.clone(), files[&n].clone()))
            .collect()
    };
    let own = files.keys().filter(|n| is_window(n));
    own.map(|n| (n.clone(), made_of(n))).collect()
}

/// Whether a hover in `file`, whose code is `text`, does more than show a name or a light. Work that hangs on
/// `containsMouse` itself, as a timer's `running`, and anything new in the scroll pad is for the reader to see.
fn does(file: &str, text: &str) -> bool {
    let says = |rest: &str| {
        rest.lines()
            .take(LINES)
            .any(|l| SAYS.iter().any(|s| l.contains(s)))
    };
    let acts = file != OUTLINE && DOES.iter().any(|d| text.contains(d));
    acts || text.split(CHANGED).skip(1).any(|rest| !says(rest))
}

#[test]
fn a_resting_pointer_ends_only_hovers_that_show_a_name_or_a_light() {
    let mut kept = Vec::new();
    for (window, files) in windows() {
        let asks = files[0].1.contains(ASKS);
        let hovers = files
            .iter()
            .any(|(_, t)| HOVERS.iter().any(|h| t.contains(h)));
        for (file, text) in &files {
            assert!(
                !asks || !does(file, text),
                "{window} asks, but {file} does something"
            );
        }
        assert!(!asks || hovers, "{window} asks with no hover to end");
        if hovers && !asks {
            kept.push(window);
        }
    }
    assert_eq!(kept, KEPT, "the windows with hovers that never end so");
}

/// `still.h` takes the word in any form, and the check above knows only one, in parts named by their kind.
#[test]
fn no_file_asks_or_loads_a_part_in_a_way_the_check_misses() {
    for (file, text) in qml_files() {
        let mut lines = text.lines().map(code);
        let other = lines.find(|l| l.contains(NAME) && l.trim() != ASKS);
        assert_eq!(other, None, "{file} asks in another way");
        let by_file = file != CHURNS && text.contains(BY_FILE);
        assert!(!by_file, "{file} loads a part by its file");
    }
}

#[test]
fn the_pointers_watch_reads_the_name_the_windows_use() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(READER);
    let reader = std::fs::read_to_string(path).expect("the watch reads");
    assert!(reader.contains(&format!("\"{NAME}\"")), "{READER}");
}
