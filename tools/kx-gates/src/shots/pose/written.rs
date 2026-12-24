//! How a pose is written: as TOML, by the names that the test build reads (`apps/keyxtend/src/posed/pose.rs`).

use kx_module_api::ports::Rect;
use toml::{Table, Value};

use super::{Found, GROUND, Page, Told, Under};
use crate::shots::table::Lists;

impl Told {
    /// It as the test build reads it, with its `number`.
    pub(super) fn text(&self, number: i64) -> String {
        let sides = match self.page {
            Page::None => None,
            Page::Unseen => Some(Vec::new()),
            Page::At(r) => Some(vec![r.x, r.y, r.w, r.h]),
        };
        let mut all = Table::new();
        let mut put = |key: &str, value: Value| all.insert(key.into(), value);
        put("number", number.into());
        put("secret", self.secret.into());
        put("before", self.before.clone().into());
        put("emails", self.emails.clone().into());
        if let Some(version) = &self.version {
            put("version", version.clone().into());
        }
        if let Some(past) = self.past {
            put("past", past.to_vec().into());
        }
        if let Some(sides) = sides {
            put("page", sides.into());
        }
        self.strip(&mut put);
        self.lists(&mut put);
        self.beside(&mut put);
        if let Some((line, letters)) = &self.typed {
            let all = [line.name()].into_iter().map(Into::into);
            let all: Vec<String> = all.chain(letters.iter().cloned()).collect();
            put("typed", all.into());
        }
        all.to_string()
    }

    /// Hands `put` what the strip finds.
    fn strip(&self, put: &mut impl FnMut(&str, Value) -> Option<Value>) {
        let Some((found, screen, dpi)) = self.strip else {
            return;
        };
        let sides = |r: Rect| vec![r.x, r.y, r.w, r.h];
        match found {
            Found::Marked(at) => put("marked", sides(at).into()),
            Found::Caret(at) => put("caret", sides(at).into()),
        };
        let mut on: Vec<Value> = sides(screen).into_iter().map(Value::from).collect();
        on.push(i64::from(dpi).into());
        put("screen", on.into());
        if self.copied {
            put("copied", true.into());
        }
    }

    /// Hands `put` what comes up beside the keyboard.
    fn beside(&self, put: &mut impl FnMut(&str, Value) -> Option<Value>) {
        if let Some(note) = self.note {
            put("note", note.name().into());
        }
        if let Some((at, speaks)) = &self.menu {
            put("menu", vec![at.x, at.y].into());
            put("speaks", speaks.clone().into());
        }
        if let Some((page, lang, said)) = &self.voice {
            let own = [("shows", page.as_str()), ("iso", lang)];
            let all = own.into_iter().chain(said.each());
            let all: Table = all.map(|(k, v)| (k.into(), v.into())).collect();
            put("voice", all.into());
        }
        if let Some((page, under)) = &self.snip {
            put("snip", snipped(page, under).into());
        }
    }

    /// Hands `put` what the lists hold; nothing for empty ones.
    fn lists(&self, put: &mut impl FnMut(&str, Value) -> Option<Value>) {
        let (lists, backed) = &self.lists;
        if *lists == Lists::default() {
            return;
        }
        let pinned = i64::try_from(lists.pinned).unwrap_or_default();
        put("copies", lists.copies.clone().into());
        put("pinned", pinned.into());
        put("logins", rows(&lists.logins));
        put("people", rows(&lists.people));
        put("places", rows(&lists.places));
        put("backed", (*backed).into());
    }
}

/// The page `shows` of Snip with what lies `under` it.
fn snipped(shows: &str, under: &Under) -> Table {
    let mut all = Table::new();
    let mut put = |key: &str, value: Value| all.insert(key.into(), value);
    put("shows", shows.into());
    put("picture", GROUND.into());
    put("dpi", i64::from(under.dpi).into());
    let boxes = [
        ("screen", Some(under.screen)),
        ("part", Some(under.part)),
        ("editor", under.editor),
        ("cover", under.cover),
    ];
    for (key, r) in boxes {
        if let Some(r) = r {
            put(key, vec![r.x, r.y, r.w, r.h].into());
        }
    }
    all
}

/// `all`, each a list of its own.
fn rows<const N: usize>(all: &[[String; N]]) -> Value {
    let each = all.iter().map(|row| Value::from(row.to_vec()));
    each.collect::<Vec<_>>().into()
}
