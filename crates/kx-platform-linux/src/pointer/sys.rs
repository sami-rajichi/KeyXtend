//! What the system lists of each input device for everyone, read before the hook opens it: its name and abilities.
//! A device the system refuses to open then counts only when it is a mouse.

use super::Table;
use super::caps::{Caps, ours};
use std::path::Path;

/// False for one of our copies or a device that does not point, as the system lists `node` under `root`; true when it
/// will not say, so the device is opened to find out.
pub(super) fn may_point(t: &Table, root: &Path, node: &Path) -> bool {
    let Some(file) = node.file_name() else {
        return true;
    };
    let (s, dir) = (&t.devices.sys, root.join(file));
    let read = |f: &Path| std::fs::read_to_string(dir.join(f)).ok();
    let name = read(Path::new(&s.name));
    if name.is_some_and(|n| ours(n.trim_end(), &t.devices.mark)) {
        return false;
    }
    let [key, rel, abs] = s
        .kinds
        .each_ref()
        .map(|k| read(&Path::new(&s.caps).join(k)));
    // Linux's `long`, in which the system writes its words, is as wide as a pointer.
    let listed = key
        .zip(rel)
        .zip(abs)
        .and_then(|((k, r), a)| Caps::sys(&k, &r, &a, usize::BITS));
    listed.is_none_or(|c| c.points(t))
}
