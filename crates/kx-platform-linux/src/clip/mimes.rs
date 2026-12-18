//! The mime names a Wayland copy is read by, numbered as the shared format rules want: each name's place in one list of
//! the targets read and the marks `clip.toml` names. Pure, so tested everywhere.

use super::Table;
use kx_platform::clip::Formats;

/// Every name a copy is read or kept out by, numbered by its place, with the formats and the marks by number.
pub(super) struct Mimes {
    names: Vec<String>,
    /// The kinds kept and their formats.
    pub(super) formats: Formats,
    /// Our run's token.
    pub(super) own: u32,
    /// The password managers' hint.
    pub(super) hint: u32,
    /// Our lent paste's mark.
    pub(super) lent: u32,
}

impl Mimes {
    /// The names of table `t`; `None` when a format has no name.
    pub(super) fn of(t: &Table) -> Option<Self> {
        let (n, m) = (&t.targets, &t.marks);
        let read = [&n.text, &n.html, &n.rtf, &n.png, &n.files];
        let mut names: Vec<String> = read.into_iter().flatten().cloned().collect();
        names.extend([m.own.clone(), m.hint.clone(), m.lent.clone()]);
        let number = |name: &str| place(&names, name);
        let formats = n.formats(number)?;
        let (own, hint, lent) = (number(&m.own)?, number(&m.hint)?, number(&m.lent)?);
        Some(Self {
            names,
            formats,
            own,
            hint,
            lent,
        })
    }

    /// The numbers of the names `offered` holds; a name never read is left out.
    pub(super) fn held(&self, offered: &[String]) -> Vec<u32> {
        offered
            .iter()
            .filter_map(|o| place(&self.names, o))
            .collect()
    }

    /// The name numbered `id`.
    pub(super) fn name(&self, id: u32) -> Option<&str> {
        let at = usize::try_from(id).ok()?;
        self.names.get(at).map(String::as_str)
    }
}

/// The place of `name` in `names`, the first when it shows twice.
fn place(names: &[String], name: &str) -> Option<u32> {
    let at = names.iter().position(|n| n == name)?;
    u32::try_from(at).ok()
}
