//! What a write of ours puts on the clipboard: its items, the first with the token, the marks and every part's types,
//! then one for each further file. Pure over how a path is named as a URL, so tested everywhere.

use super::Table;
use kx_module_api::Zeroizing;
use kx_module_api::ports::{ClipPart, ImageCodec};
use kx_platform::clip::Write;
use std::path::Path;

/// One type and its bytes, wiped when dropped.
type Offered = (String, Zeroizing<Vec<u8>>);

/// One item: the types one thing is offered as.
pub(super) type Item = Vec<Offered>;

/// The items of a `write` of `parts` with this run's `token`, each path named by `url`; `None` when no type can hold
/// them.
pub(super) fn items(
    t: &Table,
    parts: &[ClipPart],
    write: Write,
    token: Option<&[u8]>,
    url: impl Fn(&Path) -> Option<String>,
) -> Option<Vec<Item>> {
    let mut first: Item = parts.iter().flat_map(|p| types(t, p)).collect();
    let urls = parts.iter().flat_map(|p| urls(p, &url));
    let mut files = urls.map(|u| each(&t.types.files, u.as_bytes()));
    first.extend(files.next().into_iter().flatten());
    if first.is_empty() && !parts.is_empty() {
        return None;
    }
    let mut marked = marks(t, write, token);
    marked.extend(first);
    let mut all = vec![marked];
    all.extend(files);
    all.retain(|item| !item.is_empty());
    Some(all)
}

/// The marks of a `write`; a kept one has none.
fn marks(t: &Table, write: Write, token: Option<&[u8]>) -> Item {
    let m = &t.marks;
    let mut all = Item::new();
    if write != Write::Kept {
        let own = token.map(|held| each(std::slice::from_ref(&m.own), held));
        all.extend(own.into_iter().flatten());
        all.extend(each(&m.hints, &[]));
    }
    if write == Write::Lent {
        all.extend(each(std::slice::from_ref(&m.lent), &[]));
    }
    all
}

/// The same `bytes` under each of `names`.
fn each(names: &[String], bytes: &[u8]) -> Item {
    let one = |name: &String| (name.clone(), Zeroizing::new(bytes.to_vec()));
    names.iter().map(one).collect()
}

/// The types that offer `part`; files go by `urls`, and a Windows bitmap has none, as its PNG goes beside it.
fn types(t: &Table, part: &ClipPart) -> Item {
    let n = &t.types;
    match part {
        ClipPart::Text(text) => each(&n.text, text.expose().as_bytes()),
        ClipPart::Html(b) => each(&n.html, b.expose()),
        ClipPart::Rtf(b) => each(&n.rtf, b.expose()),
        ClipPart::Image { codec, bytes } => match codec {
            ImageCodec::Png => each(&n.png, bytes.expose()),
            ImageCodec::Dib => Item::new(),
        },
        ClipPart::Files(_) => Item::new(),
    }
}

/// The URLs of the files in `part`; a path that has none is left out.
fn urls(part: &ClipPart, url: &impl Fn(&Path) -> Option<String>) -> Vec<String> {
    let ClipPart::Files(paths) = part else {
        return Vec::new();
    };
    paths.expose().iter().filter_map(|p| url(p)).collect()
}
