//! Which of our windows a guard run keeps, the order it raises them in, and when another window covers them: pure, so
//! tested everywhere. Windows are listed bottom to top, as `_NET_CLIENT_LIST_STACKING` and `QueryTree` list them.

use kx_platform::ui::UiError;

/// One of our shown windows as a guard run sees it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct Seen {
    /// The X window.
    pub id: u32,
    /// The window it is transient for (`WM_TRANSIENT_FOR`), when that is one of ours shown.
    pub owner: Option<u32>,
    /// Its title is one the run spares.
    pub spare: bool,
    /// Its title is the one that lands in front.
    pub top: bool,
}

/// Every top-level window, bottom to top: the `managed` ones as listed, then each of the `free` ones, which no window
/// manager lists and X keeps over them, not listed yet.
pub(crate) fn all(managed: Vec<u32>, free: &[u32]) -> Vec<u32> {
    let mut all = managed;
    for &w in free {
        if !all.contains(&w) {
            all.push(w);
        }
    }
    all
}

/// Which of `seen` a guard run leaves alone: a spared one, the window that owns it, as its shadow, and the windows
/// it owns, as its tip; as the Windows guard spares them.
pub(crate) fn spared(seen: &[Seen]) -> Vec<bool> {
    let named = || seen.iter().filter(|s| s.spare);
    let owns_one = |id: u32| named().any(|n| n.owner == Some(id));
    let owned = |o: Option<u32>| o.is_some_and(|o| named().any(|n| n.id == o));
    seen.iter()
        .map(|s| s.spare || owns_one(s.id) || owned(s.owner))
        .collect()
}

/// The order a run raises `kept`, listed bottom to top, each to the top of its layer: families bottom first, each
/// window after the one that owns it, siblings as they were, and the family of the window titled `top` last, so a
/// tip or a pop-up stays above the keyboard.
pub(crate) fn raise_order(kept: &[Seen]) -> Vec<u32> {
    let lines: Vec<Vec<usize>> = (0..kept.len()).map(|i| lineage(kept, i)).collect();
    let root = |i: usize| lines[i].last().copied().unwrap_or(i);
    let tops: Vec<usize> = (0..kept.len()).filter(|&j| kept[j].top).map(root).collect();
    let mut order: Vec<usize> = (0..kept.len()).collect();
    order.sort_by_key(|&i| (tops.contains(&root(i)), root(i), lines[i].len(), i));
    order.into_iter().map(|i| kept[i].id).collect()
}

/// The windows of `seen` that come up with window `id`: itself and each one it owns, straight or through others.
pub(crate) fn family(seen: &[Seen], id: u32) -> Vec<Seen> {
    let of = |&i: &usize| lineage(seen, i).iter().any(|&l| seen[l].id == id);
    (0..seen.len()).filter(of).map(|i| seen[i]).collect()
}

/// Window `i` of `kept`, then each window of `kept` that owns the last, up to one that has no such owner; an owner
/// loop stops where it closes.
fn lineage(kept: &[Seen], i: usize) -> Vec<usize> {
    let at = |id: u32| kept.iter().position(|s| s.id == id);
    let mut chain = vec![i];
    while let Some(up) = chain.last().and_then(|&c| kept[c].owner).and_then(at) {
        if chain.contains(&up) {
            break;
        }
        chain.push(up);
    }
    chain
}

/// True when a window `ours` does not claim lies above one of `guarded` in `stack`, bottom to top. Only a window in
/// our layer or a `higher` one can lie there, as our windows keep "above"; a higher one never counts, as no raise
/// passes it.
pub(crate) fn covered(
    stack: &[u32],
    guarded: &[u32],
    ours: impl Fn(u32) -> bool,
    higher: impl Fn(u32) -> bool,
) -> bool {
    let Some(low) = stack.iter().position(|w| guarded.contains(w)) else {
        return false;
    };
    stack[low..].iter().any(|&w| !ours(w) && !higher(w))
}

/// True when a window of types `kinds` and states `states` lies in a layer above ours: one of `higher_kinds`, such as a
/// notification, or in one of `higher_states`, as the active full-screen window is.
pub(crate) fn beyond(
    kinds: &[u32],
    states: &[u32],
    higher_kinds: &[u32],
    higher_states: &[u32],
) -> bool {
    kinds.iter().any(|k| higher_kinds.contains(k))
        || states.iter().any(|s| higher_states.contains(s))
}

/// Runs `act` on each of `items` in turn and gives those it reached; one refused as `gone`, destroyed meanwhile, is
/// skipped, and any other refusal stops the run.
///
/// # Errors
/// The first refusal other than `gone`.
pub(crate) fn each(
    items: &[u32],
    gone: i32,
    mut act: impl FnMut(u32) -> Result<(), UiError>,
) -> Result<Vec<u32>, UiError> {
    let mut reached = Vec::with_capacity(items.len());
    for &item in items {
        match act(item) {
            Ok(()) => reached.push(item),
            Err(UiError::Refused(code)) if code == gone => {}
            Err(e) => return Err(e),
        }
    }
    Ok(reached)
}

/// The window the focus goes back to after the front window became `active`: it, when `typable`; none when no X11
/// window has the focus, as while a Wayland app has it; else still `last`, as when one of ours took the focus.
pub(crate) fn front_after(active: Option<u32>, typable: bool, last: Option<u32>) -> Option<u32> {
    match active {
        None => None,
        Some(w) if typable => Some(w),
        Some(_) => last,
    }
}

/// True when the focus may go back to another app's shown window of types `kinds` and states `states`: not one of the
/// `untypable` types, panels and the desktop, and not `hidden`, as a minimised window is.
pub(crate) fn reachable(kinds: &[u32], states: &[u32], untypable: &[u32], hidden: u32) -> bool {
    !kinds.iter().any(|k| untypable.contains(k)) && !states.contains(&hidden)
}

#[cfg(test)]
mod tests;
