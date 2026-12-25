//! Snip's windows as the book's pictures show them, each made of the types the product draws them by and of one frozen
//! picture of made-up ground, so nothing here ever looks at a screen, records, keeps or opens anything. kx-ui's texts test
//! takes in this file too and writes the same pages for the Qt Quick tests (`qmltest/fixtures/booksnip.js`).

use kx_module_api::ports::{
    BGRX_BYTES, BarKey, CaptureSheet, CloseAsk, Crop, Drawing, Editor, FolderPath, Frame,
    FrozenScreen, Ink, Keycap, Mark, Part, Picking, PictureEdit, Point, RecKey, Recording, Rect,
    Shape, Shot, SnipKeyboard, SnipPage, SnipSheet, SnipSpot, SnipStage, Speed, StripKey, Taken,
    Tool,
};

/// The keys under a picture, under the choice of a video, and under a recorded one.
const PICTURE: [StripKey; 4] = [
    StripKey::Copy,
    StripKey::Edit,
    StripKey::Save,
    StripKey::Close,
];
const READY: [StripKey; 4] = [
    StripKey::Record,
    StripKey::Mic,
    StripKey::Sound,
    StripKey::Close,
];
const VIDEO: [StripKey; 5] = [
    StripKey::Play,
    StripKey::Speed,
    StripKey::Copy,
    StripKey::Save,
    StripKey::Close,
];
/// How long the made-up recording runs, how long the recorded video is, and how fast it plays.
const RUNS_MS: u32 = 12_000;
const LONG_MS: u32 = 42_000;
const USUAL: u8 = 1;
/// The step of a drawing's thickness that a new editor has.
const THICK: u8 = 1;
/// The arrow from its tail to its head, and the numbers, as shares of the picture.
const ARROW: [[f64; 2]; 2] = [[0.78, 0.8], [0.6, 0.5]];
const STEPS: [[f64; 2]; 2] = [[0.06, 0.24], [0.84, 0.84]];
/// The folder that nobody has.
pub const FOLDER: &str = r"D:\Pictures";

/// What lies under Snip's windows, in the desktop's pixels: the made-up ground as a frozen screen, the part that is taken,
/// where the editor opens, and what its cover hides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Under {
    /// The ground's box.
    pub screen: Rect,
    /// Its scale.
    pub dpi: u32,
    /// The part.
    pub part: Rect,
    /// The editor's box.
    pub editor: Option<Rect>,
    /// The covered box.
    pub cover: Option<Rect>,
    /// The ground's picture, as large as its box.
    pub shot: Shot,
}

/// A page that shows nothing.
#[must_use]
pub fn none() -> SnipPage {
    SnipPage {
        round: 0,
        frozen: Vec::new(),
        stage: SnipStage::Idle,
        ask: None,
        note: None,
        panel: None,
        dialog: false,
    }
}

/// The page that `shows` names over `under`; none for another name, or for a part that is not on the ground. `place` is
/// how this system writes a path, which the pictures show as Windows does: a folder must be of its own system's kind.
#[must_use]
pub fn page(shows: &str, under: &Under, place: fn(&str) -> String) -> Option<SnipPage> {
    let still = |stage| {
        let screen = FrozenScreen::new(under.screen, under.dpi, under.shot.clone())?;
        Some(SnipPage {
            frozen: vec![screen],
            stage,
            ..none()
        })
    };
    let live = |stage| Some(SnipPage { stage, ..none() });
    match shows {
        "pick" => still(pick(under)),
        "frame" => still(strip(under, &PICTURE, true)?),
        "strip" => still(strip(under, &PICTURE, false)?),
        "ask" => {
            let ask = Some(CloseAsk { save_dim: None });
            Some(SnipPage {
                ask,
                ..still(strip(under, &PICTURE, false)?)?
            })
        }
        "ready" => still(strip(under, &READY, true)?),
        "recording" => live(recording(under)?),
        "done" => live(recorded(under)?),
        "editor" => live(editor(under, Tool::Steps, drawn(under))?),
        "tools" => live(editor(under, Tool::Pen, drawn(under))?),
        "cover" => live(editor(under, Tool::Cover, vec![covered(under)?])?),
        "panel" => {
            let folder = FolderPath::new(place(FOLDER).into()).ok();
            let sheet = CaptureSheet {
                keyboard: SnipKeyboard::Bubble,
                folder,
            };
            Some(SnipPage {
                panel: Some(SnipSheet::Capture(sheet)),
                ..none()
            })
        }
        _ => None,
    }
}

/// The keys `all` in order, none dimmed, `on` lit.
fn caps<K: Copy + PartialEq>(all: &[K], on: Option<K>) -> Vec<Keycap<K>> {
    let cap = |&key: &K| Keycap {
        key,
        on: on == Some(key),
        dim: None,
    };
    all.iter().map(cap).collect()
}

/// The bar right after Snip's key, with Region chosen and no corner yet.
fn pick(under: &Under) -> SnipStage {
    SnipStage::Pick(Picking {
        screen: under.screen,
        keys: caps(&BarKey::ALL, Some(BarKey::Region)),
        corner: None,
        within: None,
        windows: Vec::new(),
    })
}

/// The part with `keys` under it, and the frame of a region when it is `framed`.
fn taken(under: &Under, keys: &[StripKey], framed: bool) -> Option<Taken> {
    Some(Taken {
        part: Part::new(under.part)?,
        screen: under.screen,
        spot: SnipSpot::Under,
        keys: caps(keys, None),
        length_ms: None,
        speed: None,
        done: None,
        waits: None,
        frame: framed.then_some(Frame {
            within: under.screen,
            min: 1,
            grip: None,
        }),
    })
}

fn strip(under: &Under, keys: &[StripKey], framed: bool) -> Option<SnipStage> {
    taken(under, keys, framed).map(SnipStage::Strip)
}

/// The recorded video's keys, over the live ground as after every recording.
fn recorded(under: &Under) -> Option<SnipStage> {
    Some(SnipStage::Strip(Taken {
        length_ms: Some(LONG_MS),
        speed: Some(Speed::new(USUAL)?),
        ..taken(under, &VIDEO, false)?
    }))
}

/// The part while it is recorded; its clock stands still, as no frame ever comes.
fn recording(under: &Under) -> Option<SnipStage> {
    Some(SnipStage::Record(Recording {
        part: Part::new(under.part)?,
        screen: under.screen,
        spot: SnipSpot::Above,
        elapsed_ms: RUNS_MS,
        live: false,
        keys: caps(&RecKey::ALL, None),
    }))
}

/// The editor on the part's picture with `drawings`, `tool` chosen and nothing kept yet.
fn editor(under: &Under, tool: Tool, drawings: Vec<Drawing>) -> Option<SnipStage> {
    let picture = cut(under)?;
    let whole = Rect {
        x: 0,
        y: 0,
        ..under.part
    };
    let body = PictureEdit {
        crop: Crop::new(whole, picture.width(), picture.height())?,
        undo: !drawings.is_empty(),
        drawings,
        tool,
        ink: Ink::Red,
        size: THICK,
        pending: None,
        frame: None,
        typing: None,
        redo: false,
    };
    Some(SnipStage::Edit(Box::new(Editor {
        picture,
        body,
        save_dim: None,
        done: None,
        place: under.editor,
        full: None,
    })))
}

/// The part cut from the ground's picture.
fn cut(under: &Under) -> Option<Shot> {
    let (all, part) = (under.screen, under.part);
    let len = |v: i32| usize::try_from(v).ok();
    let (left, top) = (len(part.x - all.x)?, len(part.y - all.y)?);
    let (wide, high, row) = (len(part.w)?, len(part.h)?, len(all.w)? * BGRX_BYTES);
    let rows = under.shot.bgrx().expose().chunks_exact(row);
    let from = left * BGRX_BYTES;
    let rows = rows
        .skip(top)
        .take(high)
        .map(|r| r.get(from..from + wide * BGRX_BYTES));
    let bytes: Option<Vec<&[u8]>> = rows.collect();
    Shot::new(
        part.w.unsigned_abs(),
        part.h.unsigned_abs(),
        bytes?.concat(),
    )
}

/// An arrow and the numbers 1 and 2, all at places of their own.
fn drawn(under: &Under) -> Vec<Drawing> {
    let at = |[x, y]: [f64; 2]| Point {
        x: share(under.part.w, x),
        y: share(under.part.h, y),
    };
    let [from, to] = ARROW.map(at);
    let arrow = Mark::Shape {
        shape: Shape::Arrow,
        from,
        to,
    };
    let steps = (1..).zip(STEPS).map(|(n, p)| Mark::Step { at: at(p), n });
    [arrow].into_iter().chain(steps).map(inked).collect()
}

/// The part `share` of `len` pixels.
#[allow(
    clippy::cast_possible_truncation,
    reason = "A share of a side fits, and `as` stops at the ends of the range."
)]
fn share(len: i32, share: f64) -> i32 {
    (f64::from(len) * share).round() as i32
}

/// The cover over what it hides.
fn covered(under: &Under) -> Option<Drawing> {
    let (part, at) = (under.part, under.cover?);
    let from = Point {
        x: at.x - part.x,
        y: at.y - part.y,
    };
    let to = Point {
        x: from.x + at.w,
        y: from.y + at.h,
    };
    Some(inked(Mark::Shape {
        shape: Shape::Cover,
        from,
        to,
    }))
}

const fn inked(mark: Mark) -> Drawing {
    Drawing {
        mark,
        ink: Ink::Red,
        size: THICK,
    }
}
