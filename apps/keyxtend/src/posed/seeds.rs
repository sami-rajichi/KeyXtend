//! Lays the made-up lists of a pose where the modules look for theirs, in the modules' own form.

use super::made::Made;
use super::places::placed;
use super::swap::shelf;
use kx_crypto::{MemoryShelf, MemoryStore};
use kx_mod_clipboard::entry::{Entry as Copied, EntryConfig, Place};
use kx_mod_clipboard::order::History;
use kx_mod_clipboard::store::{Store as Copies, StoreConfig};
use kx_mod_vault::backup::{BackupStore, Kept, Site};
use kx_mod_vault::book::{Limits, Notebook};
use kx_mod_vault::entry::{Draft, Entry, Stamp};
use kx_mod_vault::store::Store as Notes;
use kx_module_api::ports::{
    ClipPart, EntryKind, ImageCodec, Label, LocalTime, MAX_BLOB_BYTES, Padlock, Pixels, SealedError,
};
use kx_module_api::{Redacted, Zeroizing};
use std::sync::Arc;

/// The made-up picture: its width and height, and its sky, its hill and its sun as red, green, blue and opacity.
const PICTURE: [u32; 2] = [96, 64];
const SKY: [u8; 4] = [142, 196, 232, 255];
const HILL: [u8; 4] = [92, 158, 92, 255];
const SUN: [u8; 4] = [250, 206, 84, 255];
/// The sun's middle and its radius, and where the hill begins at the left and how far each column lifts it.
const SUN_AT: [u32; 2] = [68, 18];
const SUN_R: u32 = 10;
const HILL_TOP: u32 = 50;
/// A person's field that the picture tool gives.
const EMAIL: &str = "email";
/// What a seed that a module refuses says; never with its texts.
const REFUSED: &str = "a made-up entry was refused";

/// The made-up picture's pixels.
fn picture() -> Option<Pixels> {
    let [wide, high] = PICTURE;
    let dot = |x: u32, y: u32| {
        let [sx, sy] = SUN_AT;
        let near = x.abs_diff(sx).pow(2) + y.abs_diff(sy).pow(2) <= SUN_R.pow(2);
        let hill = y + x / 4 >= HILL_TOP;
        match (hill, near) {
            (true, _) => HILL,
            (_, true) => SUN,
            _ => SKY,
        }
    };
    let rows = (0..high).flat_map(|y| (0..wide).map(move |x| (x, y)));
    let rgba: Vec<u8> = rows.flat_map(|(x, y)| dot(x, y)).collect();
    Pixels::new(wide, high, rgba, wide.max(high))
}

/// A shelf with the copies of `made`, all made `now`.
pub fn copies(made: &Made, now: &LocalTime) -> Result<MemoryShelf, SealedError> {
    let on = Arc::new(shelf());
    let [wide, high] = PICTURE;
    let cfg = StoreConfig {
        thumb_px: wide.max(high),
        blob_bytes: MAX_BLOB_BYTES,
    };
    let mut store = Copies::new(on.clone(), cfg);
    let mut history = History::default();
    let whole = EntryConfig {
        title_chars: usize::MAX,
        search_chars: usize::MAX,
    };
    // The newest is added last.
    let mut ids = Vec::new();
    for text in made.copies.iter().rev() {
        let parts = [part(text)];
        let id = history.add(Copied::new(&parts, None, now, &whole));
        let entry = history.get(id).cloned().ok_or(SealedError::Io)?;
        let count = store.put(&entry, &parts)?;
        if let Some(thumb) = picture().filter(|_| text.is_empty()) {
            store.put_thumb(&entry, &thumb)?;
            history.update(id, |e| e.thumb = true);
        }
        history.update(id, |e| e.parts = count);
        ids.push(id);
    }
    store.save(&history)?;
    for id in ids.iter().rev().take(made.pinned) {
        let from = history.pin(*id).unwrap_or(Place::Pinned);
        store.moved(&history, *id, from)?;
    }
    drop(store);
    Arc::try_unwrap(on).map_err(|_| SealedError::Io)
}

/// The copy of `text`, or of the picture when it is empty; nobody opens the picture itself.
fn part(text: &str) -> ClipPart {
    if text.is_empty() {
        let bytes = picture().map_or_else(Vec::new, |p| p.rgba().expose().to_vec());
        return ClipPart::Image {
            codec: ImageCodec::Png,
            bytes: Redacted::new(bytes),
        };
    }
    ClipPart::Text(Redacted::new(text.to_owned()))
}

/// The entry `id` of `kind` called `name` with `values` in the fields of these labels.
fn entry(
    id: usize,
    (kind, name): (EntryKind, &str),
    values: &[(&str, &str)],
    at: Stamp,
) -> Option<Entry> {
    let mut draft = Draft::new(kind);
    draft.name = Redacted::new(name.to_owned());
    for (label, value) in values {
        let own =
            |f: &&mut kx_mod_vault::entry::Field| f.label == Label::Table((*label).to_owned());
        draft.fields.iter_mut().find(own)?.value =
            Redacted::new(Zeroizing::new((*value).to_owned()));
    }
    let limits = Limits {
        field_chars: usize::MAX,
        max_entries: usize::MAX,
        max_fields: usize::MAX,
        max_bytes: MAX_BLOB_BYTES,
    };
    Entry::new(u64::try_from(id).ok()?, draft, at, &limits).ok()
}

/// The backup in each place of `made`, written `at` that time.
fn backed(made: &Made, at: Stamp) -> Kept {
    let sites = placed(&made.places).into_iter().map(|place| Site {
        place,
        written: Some(at),
        mark: None,
        len: 0,
        waiting: false,
    });
    // Nothing is ever locked with it, as no place here takes a file.
    let padlock = Padlock {
        recipient: Redacted::new(String::new()),
        locked: Redacted::new(Vec::new()),
    };
    Kept {
        sites: sites.collect(),
        padlock: Some(padlock),
        offered: true,
        ..Kept::default()
    }
}

/// A store with the entries of `made` and, when it has one, its backup, both as they are `now`.
pub fn notes(made: &Made, now: &LocalTime) -> Result<MemoryStore, String> {
    let (on, at) = (Arc::new(MemoryStore::new()), Stamp::of(now));
    let logins = made
        .logins
        .iter()
        .enumerate()
        .map(|(n, [name, user, password])| {
            let values = [("user", &**user), ("password", &**password)];
            entry(n + 1, (EntryKind::Login, name), &values, at)
        });
    let people = made.people.iter().zip(made.logins.len() + 1..);
    let people = people
        .map(|([name, email], id)| entry(id, (EntryKind::Person, name), &[(EMAIL, email)], at));
    let all: Option<Vec<Entry>> = logins.chain(people).collect();
    let refused = |e| format!("{REFUSED}: {e}");
    let mut store = Notes::new(on.clone());
    store.load().map_err(refused)?;
    store
        .save(&Notebook::new(all.ok_or(REFUSED)?))
        .map_err(refused)?;
    drop(store);
    if made.backed {
        let mut backup = BackupStore::new(on.clone());
        backup.load().map_err(refused)?;
        backup.save(&backed(made, at)).map_err(refused)?;
    }
    Arc::try_unwrap(on).map_err(|_| REFUSED.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_mod_vault::order::{Uses, sorted};
    use std::collections::BTreeMap;
    use toml::Table;

    /// The lists that the picture tool lays into the filmed copy.
    const MADE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tools/kx-gates/kx-gates-shots-made.toml"
    ));

    /// Each of them by name and language.
    fn shipped() -> BTreeMap<String, Made> {
        let all: Table = MADE.parse().expect("TOML");
        let mut each = BTreeMap::new();
        for (name, langs) in all["made"].as_table().expect("lists") {
            for (lang, list) in langs.as_table().expect("languages") {
                let mut made = Made::default();
                for (key, value) in list.as_table().expect("a list") {
                    made.take(key, value).expect("a list the app takes");
                }
                each.insert(format!("{name} {lang}"), made);
            }
        }
        each
    }

    fn now() -> LocalTime {
        LocalTime::at(crate::posed::NOW_MS, 0).expect("a time")
    }

    #[test]
    fn the_history_finds_the_copies_in_their_order_with_the_first_ones_pinned() {
        for (name, made) in shipped() {
            let shelf = Arc::new(copies(&made, &now()).expect("laid"));
            let cfg = StoreConfig {
                thumb_px: PICTURE[0],
                blob_bytes: MAX_BLOB_BYTES,
            };
            let mut store = Copies::new(shelf, cfg);
            let found = store.load().expect("loads");
            let all = found.history.entries();
            assert_eq!(all.len(), made.copies.len(), "{name}");
            for (n, (entry, text)) in all.iter().zip(&made.copies).enumerate() {
                assert_eq!(entry.title.expose(), text, "{name}");
                assert_eq!(
                    (entry.pinned(), entry.thumb),
                    (n < made.pinned, text.is_empty()),
                    "{name}"
                );
                let thumb = store.thumb(entry).expect("reads");
                assert_eq!(thumb.is_some(), text.is_empty(), "{name}");
                assert!(store.parts(entry).expect("reads").is_some(), "{name}");
            }
        }
    }

    #[test]
    fn quick_fill_finds_the_login_before_the_person_and_each_place_with_its_backup() {
        for (name, mut made) in shipped() {
            made.backed = true;
            let on = Arc::new(notes(&made, &now()).expect("laid"));
            let book = Notes::new(on.clone()).load().expect("loads").book;
            let names: Vec<_> = sorted(book.entries(), &Uses::new())
                .iter()
                .map(|e| e.name().expose().clone())
                .collect();
            let logins = made.logins.iter().map(|l| &l[0]);
            let want: Vec<_> = logins
                .chain(made.people.iter().map(|p| &p[0]))
                .cloned()
                .collect();
            assert_eq!(names, want, "{name}");
            let kept = BackupStore::new(on).load().expect("loads").kept;
            assert_eq!(kept.sites.len(), made.places.len(), "{name}");
            assert!(
                kept.sites
                    .iter()
                    .all(|s| s.written == Some(Stamp::of(&now())))
            );
        }
    }
}
