//! A layout by its XKB names, its stable id, and the three lists that name layouts: X11's XKB names property, GNOME's
//! input sources and KDE's kxkbrc. Each parser keeps only names made of the table's characters.

use super::Table;
use crate::keymap::Rmlvo;
use kx_module_api::ports::LayoutId;
use std::fmt;

/// FNV-1a's 64-bit offset basis and prime (the FNV specification), for an id that stays the same at every start.
const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
/// The byte between a layout and its variant in what the id hashes, which no name holds.
const GAP: u8 = 0;

/// One layout: its XKB layout and variant names, such as `fr` and `azerty`; the variant is empty for the basic one.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Name {
    pub layout: String,
    pub variant: String,
}

/// Layout names are public, so a log may show which one failed.
impl fmt::Debug for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}({})", self.layout, self.variant)
    }
}

impl Name {
    /// The layout `layout` with `variant`, when both hold only `chars` and the layout is not empty.
    pub(crate) fn new(layout: &str, variant: &str, chars: &str) -> Option<Self> {
        let fit = |s: &str| fits(s, chars, "");
        (!layout.is_empty() && fit(layout) && fit(variant)).then(|| Self {
            layout: layout.to_owned(),
            variant: variant.to_owned(),
        })
    }

    /// The id this layout has at every start: FNV-1a over its layout, a gap and its variant.
    pub(crate) fn id(&self) -> LayoutId {
        let bytes = self.layout.bytes().chain([GAP]).chain(self.variant.bytes());
        let hash = bytes.fold(FNV_BASIS, |h, b| (h ^ u64::from(b)).wrapping_mul(FNV_PRIME));
        LayoutId::new(hash)
    }

    /// The names that compile this layout alone, with the server's rules, model and options from `server`.
    pub(crate) fn alone(&self, server: &Rmlvo) -> Rmlvo {
        Rmlvo {
            layout: self.layout.clone(),
            variant: self.variant.clone(),
            ..server.clone()
        }
    }
}

/// The layout of `listed` that `same` says types as the one in front, the one at the keyboard's `group` tried first, so
/// two that type alike resolve by place; `None` when none does.
pub(crate) fn in_front(listed: &[Name], group: u32, same: impl Fn(&Name) -> bool) -> Option<&Name> {
    let at = usize::try_from(group).ok().and_then(|g| listed.get(g));
    at.into_iter().chain(listed).find(|n| same(n))
}

/// The XKB names in X11's property `bytes` (rules, model, layouts, variants, options, each ending in a NUL), rules,
/// model and each option kept only when made of the table's characters; `None` when no layout or an odd one is there.
pub(crate) fn from_x11(bytes: &[u8], table: &Table) -> Option<Rmlvo> {
    let mut fields = bytes.split(|&b| b == 0).map(String::from_utf8_lossy);
    let mut next = || fields.next().unwrap_or_default();
    let (rules, model, layout, variant, options) = (next(), next(), next(), next(), next());
    let x = &table.x11;
    let chars = &table.name_chars;
    let listed = |s: &str| s.split(x.split.as_str()).all(|n| fits(n, chars, ""));
    if layout.is_empty() || !listed(&layout) || !listed(&variant) {
        return None;
    }
    let kept = |s: &str| {
        if fits(s, chars, "") {
            s.to_owned()
        } else {
            String::new()
        }
    };
    let options: Vec<&str> = options
        .split(x.split.as_str())
        .filter(|o| fits(o, chars, &x.option_mark))
        .collect();
    Some(Rmlvo {
        rules: kept(&rules),
        model: kept(&model),
        layout: layout.into_owned(),
        variant: variant.into_owned(),
        options: options.join(&x.split),
    })
}

/// True when every character of `s` is one of `chars` or `more`.
fn fits(s: &str, chars: &str, more: &str) -> bool {
    s.chars().all(|c| chars.contains(c) || more.contains(c))
}

/// The layouts `names` holds, each at its XKB group: its layouts beside its variants, a missing variant being the basic
/// one, and a name with other characters `None`, so the places still match the groups.
pub(crate) fn split(names: &Rmlvo, table: &Table) -> Vec<Option<Name>> {
    paired(&names.layout, &names.variant, &table.x11.split, table)
}

/// `layouts` beside `variants`, both split by `mark`, each place kept.
fn paired(layouts: &str, variants: &str, mark: &str, table: &Table) -> Vec<Option<Name>> {
    let mut variants = variants.split(mark);
    let pairs = layouts
        .split(mark)
        .map(|l| (l, variants.next().unwrap_or_default()));
    pairs
        .map(|(l, v)| Name::new(l.trim(), v.trim(), &table.name_chars))
        .collect()
}

/// GNOME's XKB input sources among `sources`, each a type and an id such as `('xkb', 'fr+azerty')`, in order.
pub(crate) fn from_gnome(sources: &[(String, String)], table: &Table) -> Vec<Name> {
    sources
        .iter()
        .filter_map(|s| gnome_name(s, table))
        .collect()
}

/// The layout of GNOME input source `source`; `None` for a source that is not XKB's or holds other characters.
pub(crate) fn gnome_name((kind, id): &(String, String), table: &Table) -> Option<Name> {
    let g = &table.gnome;
    if *kind != g.xkb {
        return None;
    }
    let (layout, variant) = id.split_once(g.variant_mark.as_str()).unwrap_or((id, ""));
    Name::new(layout, variant, &table.name_chars)
}

/// KDE's layouts in kxkbrc's `text`, each at its place in KDE's list; `None` when its layouts are not in use or it lists
/// none.
pub(crate) fn from_kxkbrc(text: &str, table: &Table) -> Option<Vec<Option<Name>>> {
    let kde = &table.kde;
    let header = format!("[{}]", kde.section);
    let mut lines = text.lines().map(str::trim);
    lines.find(|l| *l == header)?;
    let entries: Vec<(&str, &str)> = lines
        .take_while(|l| !l.starts_with('['))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim(), v.trim()))
        .collect();
    let value = |key: &str| entries.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    if value(&kde.use_key)? != kde.yes {
        return None;
    }
    let variants = value(&kde.variants).unwrap_or_default();
    let names = paired(value(&kde.layouts)?, variants, &kde.split, table);
    names.iter().any(Option::is_some).then_some(names)
}
