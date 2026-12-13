//! What the guard writes to one window and asks of the window manager, as plain numbers, so it is tested everywhere.
//! A guarded window keeps "above", skip-taskbar, skip-pager and sticky, an input hint of false and no
//! `WM_TAKE_FOCUS`, so Mutter and `KWin` never give it the focus (ADR-0074).

/// How the guard reaches a window's state.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    /// A window manager runs: it owns `_NET_WM_STATE` once a window maps (Mutter reads it at map only), so the guard
    /// sends it client messages, and it restacks on `_NET_RESTACK_WINDOW`.
    Manager,
    /// No window manager runs: the guard writes the state and restacks the window itself.
    Direct,
}

/// The numbers a plan uses: the kept states and `WM_TAKE_FOCUS` as atoms, and the table's EWMH and ICCCM numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Marks {
    /// The states every guarded window keeps: "above", skip-taskbar, skip-pager and sticky.
    pub states: Vec<u32>,
    /// `WM_TAKE_FOCUS`.
    pub take_focus: u32,
    /// The fields in `WM_HINTS`.
    pub hints_len: usize,
    /// The flag that marks the input hint as set.
    pub input_flag: u32,
    /// `_NET_WM_STATE`'s add action.
    pub add: u32,
    /// A request's source indication.
    pub source: u32,
}

/// The state slots of one `_NET_WM_STATE` message (`data.l[1]` and `data.l[2]` in the EWMH specification).
const SLOTS: usize = 2;

/// What a window holds now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Holds {
    /// Its `WM_HINTS` fields, empty when it has none.
    pub hints: Vec<u32>,
    /// Its `WM_PROTOCOLS` atoms.
    pub protocols: Vec<u32>,
    /// Its `_NET_WM_STATE` atoms.
    pub states: Vec<u32>,
}

/// One write to a window, or one request about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// Writes `WM_HINTS`.
    Hints(Vec<u32>),
    /// Writes `WM_PROTOCOLS`.
    Protocols(Vec<u32>),
    /// Writes `_NET_WM_STATE`, when no window manager runs.
    States(Vec<u32>),
    /// Sends the window manager a `_NET_WM_STATE` message with this data.
    Ask([u32; 5]),
}

/// The steps that make a window that holds `holds` a guarded one along `route`; none when it already is.
pub(crate) fn plan(holds: &Holds, route: Route, m: &Marks) -> Vec<Step> {
    let mut steps = Vec::new();
    if takes_input(&holds.hints, m.input_flag) {
        steps.push(Step::Hints(no_input(
            &holds.hints,
            m.hints_len,
            m.input_flag,
        )));
    }
    if let Some(kept) = without(&holds.protocols, m.take_focus) {
        steps.push(Step::Protocols(kept));
    }
    let lacking = missing(&holds.states, &m.states);
    if lacking.is_empty() {
        return steps;
    }
    match route {
        Route::Manager => steps.extend(asks(&lacking, m).into_iter().map(Step::Ask)),
        Route::Direct => steps.push(Step::States([holds.states.clone(), lacking].concat())),
    }
    steps
}

/// The `WM_HINTS` fields of the flags and of the input hint (ICCCM 4.1.2.4).
const FLAGS_AT: usize = 0;
/// See `FLAGS_AT`.
const INPUT_AT: usize = 1;

/// True unless `hints` set the input hint to false; with no hint the window manager may give the focus.
fn takes_input(hints: &[u32], flag: u32) -> bool {
    let set = hints.get(FLAGS_AT).is_some_and(|f| f & flag != 0);
    !(set && hints.get(INPUT_AT) == Some(&0))
}

/// `hints` padded to `len` fields, with the input hint set to false and every other field kept.
pub(crate) fn no_input(hints: &[u32], len: usize, flag: u32) -> Vec<u32> {
    let mut out = hints.to_vec();
    out.resize(len.max(out.len()).max(INPUT_AT + 1), 0);
    out[FLAGS_AT] |= flag;
    out[INPUT_AT] = 0;
    out
}

/// `protocols` without `drop`; `None` when it was not there.
pub(crate) fn without(protocols: &[u32], drop: u32) -> Option<Vec<u32>> {
    protocols
        .contains(&drop)
        .then(|| protocols.iter().copied().filter(|&p| p != drop).collect())
}

/// The atoms of `wanted` that `present` lacks, in `wanted`'s order.
pub(crate) fn missing(present: &[u32], wanted: &[u32]) -> Vec<u32> {
    wanted
        .iter()
        .copied()
        .filter(|w| !present.contains(w))
        .collect()
}

/// The `_NET_WM_STATE` messages that add `states`: action, two states, source; an unused state slot is 0.
pub(crate) fn asks(states: &[u32], m: &Marks) -> Vec<[u32; 5]> {
    states
        .chunks(SLOTS)
        .map(|pair| {
            let at = |i: usize| pair.get(i).copied().unwrap_or(0);
            [m.add, at(0), at(1), m.source, 0]
        })
        .collect()
}

/// A `_NET_RESTACK_WINDOW` message's data: source, sibling (0 for none) and the X stack mode.
pub(crate) fn restack(source: u32, sibling: u32, mode: u32) -> [u32; 5] {
    [source, sibling, mode, 0, 0]
}

/// A `_NET_ACTIVE_WINDOW` message's data: source, time (0 for now) and the window that has the focus.
pub(crate) fn activate(source: u32, time: u32, current: u32) -> [u32; 5] {
    [source, time, current, 0, 0]
}

#[cfg(test)]
mod tests;
