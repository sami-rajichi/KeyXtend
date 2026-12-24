//! Quick-fill's pages of the book: its list, the login's page, New with its kinds and then its form filled, the two places
//! for a backup, that one's password as it is typed, and the Backup page with both written.

use super::{caret, made, now, word};
use kx_module_api::ports::{
    BackupSheet, BoxState, EditSheet, EntryKind, EntryRow, EntrySheet, FieldLine, FieldValue,
    FillFilter, FillPage, Hint, Label, Pages, PasswordAsk, PasswordSheet, PlaceKind, PlaceRow,
    RowButton, Sheet, Spot, Typing,
};
use kx_module_api::{Redacted, Secret, Zeroizing};
use toml::{Table, Value};

/// The list that Quick-fill's pictures show.
const LIST: &str = "saved";
/// The fewest characters of a backup's password, as `[vault] box_min_chars` ships them.
const MIN: u8 = 8;

/// The rows of texts of `key` in `list`.
fn rows(list: &Table, key: &str) -> Vec<Vec<String>> {
    let texts = |row: &Value| {
        let all = row.as_array().expect("a row").iter();
        all.map(|t| t.as_str().expect("a text").to_owned())
            .collect()
    };
    let all = list[key].as_array().expect("rows");
    all.iter().map(texts).collect()
}

fn shown(text: &str) -> Redacted<String> {
    Redacted::new(text.to_owned())
}

fn secret(text: &str) -> Secret {
    Secret::new(Zeroizing::new(text.to_owned()))
}

/// One page of `sheet`, with nothing searched and its first row highlighted.
fn page(sheet: Sheet) -> FillPage {
    FillPage {
        round: 1,
        sheet,
        filter: FillFilter::All,
        search: shown(""),
        caret: Redacted::new(0),
        pages: Pages { at: 0, count: 1 },
        highlight: Some(0),
        note: None,
        waiting: None,
        empty: false,
    }
}

/// The list's rows: the login, then the person.
fn entries(list: &Table) -> Vec<EntryRow> {
    let plain = |t: &str| FieldValue::new(secret(t), false, false);
    let logins = rows(list, "logins").into_iter().map(|l| {
        let hint = Hint::Values(vec![plain(&l[1]), FieldValue::masked()]);
        let buttons = vec![
            RowButton::User,
            RowButton::Password,
            RowButton::Both,
            RowButton::Open,
        ];
        (EntryKind::Login, l[0].clone(), hint, buttons)
    });
    let people = rows(list, "people").into_iter().map(|p| {
        let buttons = vec![RowButton::Insert, RowButton::Open];
        (
            EntryKind::Person,
            p[0].clone(),
            Hint::Values(vec![plain(&p[1])]),
            buttons,
        )
    });
    let all = (1..).zip(logins.chain(people));
    let rows = all.map(|(id, (kind, name, hint, buttons))| EntryRow {
        id,
        kind,
        name: shown(&name),
        hint,
        buttons,
    });
    rows.collect()
}

/// The two places, as the list names them.
fn places(list: &Table) -> Vec<Spot> {
    let of = |p: Vec<String>| Spot {
        kind: if p[0] == "stick" {
            PlaceKind::Removable
        } else {
            PlaceKind::Folder
        },
        name: shown(&p[1]),
    };
    rows(list, "places").into_iter().map(of).collect()
}

/// The login's two fields, with `value` making a field of a text that is hidden or not.
fn fields(
    login: &[String],
    value: impl Fn(&str, bool) -> FieldValue,
    make: bool,
) -> Vec<FieldLine> {
    let line = |label: &str, text: &str, hidden| FieldLine {
        label: Label::Table(label.to_owned()),
        value: value(text, hidden),
        make: make && hidden,
    };
    vec![
        line("user", &login[1], false),
        line("password", &login[2], true),
    ]
}

/// The page of `login`, its password hidden.
fn entry(login: &[String]) -> EntrySheet {
    let value = |t: &str, hidden| FieldValue::new(secret(t), hidden, false);
    EntrySheet {
        kind: EntryKind::Login,
        name: shown(&login[0]),
        fields: fields(login, value, false),
    }
}

/// New, before a kind is picked.
fn new() -> EditSheet {
    EditSheet {
        new: true,
        kind: None,
        name: shown(""),
        fields: Vec::new(),
        typing: None,
        caret: caret(""),
        confirm: false,
    }
}

/// New's form after `login` was typed into it, up to its password; the line for a website stays empty.
fn form(login: &[String]) -> FillPage {
    let value = |t: &str, hidden| FieldValue::edit(secret(t), hidden, false);
    let mut fields = fields(login, value, true);
    let last = fields.len() - 1;
    fields.push(FieldLine {
        label: Label::Table("website".to_owned()),
        value: value("", false),
        make: false,
    });
    let at = u8::try_from(last).expect("a row");
    let sheet = EditSheet {
        kind: Some(EntryKind::Login),
        name: shown(&login[0]),
        fields,
        typing: Some(Typing::Value(at)),
        caret: caret(&login[2]),
        ..new()
    };
    FillPage {
        highlight: Some(at),
        ..page(Sheet::Edit(sheet))
    }
}

/// The page that asks for a new backup password, with `typed` in its line.
fn password(typed: &str) -> FillPage {
    typing(page(Sheet::Password(PasswordSheet {
        ask: PasswordAsk::New { min: MIN },
        caret: caret(typed),
        text: secret(typed),
    })))
}

/// `page` with its caret in a line of its own, so no row of it is highlighted.
fn typing(page: FillPage) -> FillPage {
    FillPage {
        highlight: None,
        ..page
    }
}

/// The pages in language `tag`, by the names of their views.
pub(super) fn pages(tag: &str) -> Vec<(&'static str, FillPage)> {
    let list = made(LIST, tag);
    let login = rows(&list, "logins").remove(0);
    let backup = BackupSheet {
        places: places(&list).into_iter().map(written).collect(),
        checks: true,
        ask: None,
    };
    vec![
        ("fill-list", page(Sheet::List(entries(&list)))),
        ("fill-entry", page(Sheet::Entry(entry(&login)))),
        ("fill-kinds", typing(page(Sheet::Edit(new())))),
        ("fill-form", form(&login)),
        ("fill-places", page(Sheet::Places(places(&list)))),
        ("fill-password", password(&word("boats", tag))),
        ("fill-backup", page(Sheet::Backup(backup))),
    ]
}

/// `place` with a backup from now.
fn written(place: Spot) -> PlaceRow {
    PlaceRow {
        place,
        state: BoxState::Updated(now()),
    }
}
