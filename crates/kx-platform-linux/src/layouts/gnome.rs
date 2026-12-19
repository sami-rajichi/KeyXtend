//! GNOME's own switch (P15), planned with no desktop: its sources in the order the shell last used them, the one in
//! front first (gnome-shell 46, js/ui/status/keyboard.js, `_updateMruSources`), and the one press of a switch binding
//! that reaches a source: forward to the second, backward to the last (js/ui/switcherPopup.js, `_initialSelection`).

use super::Binding;
use crate::inject::{Op, taps};
use crate::keymap::Keymap;
use kx_module_api::Mono;
use std::time::Duration;

/// A GNOME input source: its type and id, such as `('xkb', 'fr+azerty')`.
pub(crate) type Source = (String, String);

/// Which of GNOME's two switch bindings a press uses.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    /// `switch-input-source`, which picks the second source.
    Forward,
    /// `switch-input-source-backward`, which picks the last.
    Backward,
}

/// What reaching a source takes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// It is in front already.
    Here,
    /// One press of a binding.
    Press(Way),
    /// More than one press, which nothing outside the shell can see through, so it is refused.
    Far,
}

/// The order our own press predicts, standing in until the shell writes its own.
#[derive(Clone, Debug)]
pub(crate) struct Predicted {
    /// When the press went.
    pub at: Mono,
    /// The shell's order as read before the press.
    pub read: Vec<Source>,
    /// The order the press makes.
    pub order: Vec<Source>,
}

/// The sources in the shell's order: those `mru` names that `sources` lists, each once in `mru`'s order, then the
/// rest of `sources` in theirs.
pub(crate) fn order(mru: &[Source], sources: &[Source]) -> Vec<Source> {
    let mut rest = sources.to_vec();
    let mut order = Vec::with_capacity(rest.len());
    for used in mru {
        if let Some(at) = rest.iter().position(|s| s == used) {
            order.push(rest.remove(at));
        }
    }
    order.extend(rest);
    order
}

/// The order to plan from: `predicted`'s while the shell's `read` is still the one read before the press and `keep`
/// has not passed since it, else `read`'s; each over `sources`.
pub(crate) fn current(
    read: &[Source],
    sources: &[Source],
    predicted: Option<&Predicted>,
    now: Mono,
    keep: Duration,
) -> Vec<Source> {
    let stands = |p: &&Predicted| p.read == read && now.saturating_since(p.at) < keep;
    match predicted.filter(stands) {
        Some(p) => order(&p.order, sources),
        None => order(read, sources),
    }
}

/// `order` with its source at `at` brought to the front, as the shell does at each switch.
pub(crate) fn to_front(mut order: Vec<Source>, at: usize) -> Vec<Source> {
    if at < order.len() {
        let front = order.remove(at);
        order.insert(0, front);
    }
    order
}

/// What reaching the source at `at` among `len` takes: nothing for the first, one press for the second or the last.
pub(crate) fn step(len: usize, at: usize) -> Step {
    match at {
        0 => Step::Here,
        1 => Step::Press(Way::Forward),
        _ if at + 1 == len => Step::Press(Way::Backward),
        _ => Step::Far,
    }
}

/// The presses of `binding` on `map` in `group`: its held keys around its key, each the first key giving that keysym
/// there or in another layout; `None` when one has no key.
pub(crate) fn presses(map: &Keymap, group: u32, binding: &Binding) -> Option<Vec<Op>> {
    let code = |sym: u32| map.shortcut_key(sym, group);
    let held: Vec<u8> = binding
        .held
        .iter()
        .map(|&s| code(s))
        .collect::<Option<_>>()?;
    Some(taps(&held, code(binding.key)?))
}
