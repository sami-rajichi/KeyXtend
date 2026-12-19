//! Which copy holds each button and key down. One hand may move one device and press another, as a head pointer beside
//! a switch, so a release goes to the copy that holds it, whichever device it came from. Pure, so every system tests it.

use super::Table;
use super::acts::report;
use super::frame::Raw;

/// The keys and buttons down, each with the id of the device whose copy holds it.
#[derive(Debug, Default)]
pub(super) struct Held(Vec<(u16, u64)>);

impl Held {
    /// `raws` of device `dev` as writes, in order and each ended with a report: a release on the copy that holds it,
    /// all else on `dev`'s own. Follows what goes down and up on the way.
    pub(super) fn route(&mut self, t: &Table, dev: u64, raws: Vec<Raw>) -> Vec<(u64, Vec<Raw>)> {
        let end = report(t);
        let mut out: Vec<(u64, Vec<Raw>)> = Vec::new();
        for raw in raws {
            let on = self.follow(t, dev, raw);
            match out.last_mut() {
                Some((_, w)) if raw == end => close(w, end),
                Some((last, w)) if *last == on => w.push(raw),
                _ if raw == end => {}
                _ => {
                    if let Some((_, w)) = out.last_mut() {
                        close(w, end);
                    }
                    out.push((on, vec![raw]));
                }
            }
        }
        if let Some((_, w)) = out.last_mut() {
            close(w, end);
        }
        out
    }

    /// Forgets what the copy of device `dev` held, as it went with the device.
    pub(super) fn forget(&mut self, dev: u64) {
        self.0.retain(|&(_, d)| d != dev);
    }

    /// The device whose copy takes `raw` of `dev`, noting a press there or taking a release off.
    fn follow(&mut self, t: &Table, dev: u64, raw: Raw) -> u64 {
        if raw.kind != t.types.key || !matches!(raw.value, 0 | 1) {
            return dev;
        }
        let own = (raw.code, dev);
        if raw.value == 1 {
            if !self.0.contains(&own) {
                self.0.push(own);
            }
            return dev;
        }
        let mine = self.0.iter().position(|&h| h == own);
        let any = || self.0.iter().position(|&(code, _)| code == raw.code);
        mine.or_else(any).map_or(dev, |i| self.0.remove(i).1)
    }
}

/// Ends the write `w` with the report `end`, once.
fn close(w: &mut Vec<Raw>, end: Raw) {
    if w.last() != Some(&end) {
        w.push(end);
    }
}
