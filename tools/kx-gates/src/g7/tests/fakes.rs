//! The fakes G7's tests run over: a session whose layout switches through numbered target-windows, and a Settings
//! window that logs each step and can fail or panic at one.

use std::cell::{Cell, RefCell};

use kx_module_api::ports::{BASE_DPI, LayoutId};
use windows::Win32::Foundation::RECT;

use crate::g7::{Grid, Settings, caret};
use crate::g8lang::{Own, Tap};
use crate::p13cfg::{G7, Move, Side};

/// The owner's layout, and the two the run switches to.
pub(super) const OWNER: LayoutId = LayoutId::new(0x0409_0409);
pub(super) const EN: LayoutId = LayoutId::new(0x0809_0809);
pub(super) const AR: LayoutId = LayoutId::new(0x0401_0401);

/// Every step both fakes took, in order.
pub(super) type Log = RefCell<Vec<String>>;

/// What the saved settings read gives.
type Saved = Result<Option<toml::Table>, String>;

/// The session's layout, switched through numbered target-windows; it refuses the layouts in `refuses`, and a
/// target-window that will not start or come to the front when told.
pub(super) struct Session<'a> {
    log: &'a Log,
    pub(super) now: Cell<Option<LayoutId>>,
    refuses: Vec<LayoutId>,
    pub(super) no_start: bool,
    pub(super) no_front: bool,
}

impl Own for Session<'_> {
    type Window = ();

    fn open(&self, _: Tap) -> Result<(), String> {
        if self.no_start {
            return Err("target-window did not start".into());
        }
        self.log.borrow_mut().push("target".into());
        Ok(())
    }

    fn front(&self, (): &()) -> Result<(), String> {
        self.log.borrow_mut().push("front".into());
        if self.no_front {
            return Err("front failed".into());
        }
        Ok(())
    }

    fn layout(&self, (): &()) -> Option<LayoutId> {
        self.now.get()
    }

    fn ask(&self, (): &(), id: LayoutId) -> Result<(), String> {
        self.log.borrow_mut().push(format!("ask {id}"));
        if self.refuses.contains(&id) {
            return Err("refused".into());
        }
        self.now.set(Some(id));
        Ok(())
    }

    fn close(&self, (): ()) {
        self.log.borrow_mut().push("untarget".into());
    }

    fn in_front(&self) -> Option<LayoutId> {
        self.now.get()
    }
}

/// Settings as the fake draws it: a step that fails or panics, each visit's boxes and DPI, the caret's readings,
/// whether the field held the word, the layout it types in, the saved settings before and after, and the parts that
/// sit on one page only. The field shows once the path's last part is pressed.
pub(super) struct Fake<'a> {
    log: &'a Log,
    last: String,
    field_id: String,
    next: String,
    pub(super) fail: Option<&'static str>,
    pub(super) panic: Option<&'static str>,
    pub(super) boxes: [Vec<Option<RECT>>; 2],
    pub(super) dpi: u32,
    pub(super) caret: Vec<usize>,
    pub(super) held: bool,
    pub(super) layout: Option<LayoutId>,
    pub(super) grid: Grid,
    pub(super) saved: [Saved; 2],
    pub(super) paged: Vec<(String, usize)>,
    page: Cell<usize>,
    pub(super) field: Cell<bool>,
    pub(super) visits: Cell<usize>,
    reads: Cell<usize>,
}

impl Fake<'_> {
    /// Notes step `name`; it panics or fails when the fake says so.
    fn step(&self, name: String) -> Result<(), String> {
        let kind = name.split(' ').next().unwrap_or_default().to_owned();
        self.log.borrow_mut().push(name);
        assert!(self.panic != Some(kind.as_str()), "a gate bug at {kind}");
        match self.fail {
            Some(f) if f == kind => Err(format!("{kind} failed")),
            _ => Ok(()),
        }
    }

    /// Whether part `id` shows on the page drawn now.
    fn showing(&self, id: &str) -> bool {
        let paged = self.paged.iter().find(|(part, _)| part == id);
        match paged {
            _ if id == self.field_id => self.field.get(),
            Some((_, on)) => self.page.get() == *on,
            None => true,
        }
    }
}

impl Settings for Fake<'_> {
    type Win = usize;

    fn open(&self) -> Result<usize, String> {
        self.step("open".into())?;
        self.page.set(0);
        self.visits.set(self.visits.get() + 1);
        Ok(self.visits.get())
    }

    fn close_late(&self) {
        self.log.borrow_mut().push("late".into());
    }

    fn reads(&self, _: usize, rtl: bool) -> Result<(), String> {
        self.step(format!("reads {rtl}"))
    }

    fn found(&self, _: usize, id: &str) -> bool {
        self.log.borrow_mut().push(format!("found {id}"));
        self.showing(id)
    }

    fn press(&self, _: usize, id: &str) -> Result<(), String> {
        self.step(format!("press {id}"))?;
        if !self.showing(id) {
            return Err(format!("{id} did not show"));
        }
        if *id == self.next {
            self.page.set(self.page.get() + 1);
        }
        self.field.set(self.field.get() || *id == self.last);
        Ok(())
    }

    fn shows(&self, _: usize, id: &str) -> bool {
        self.showing(id)
    }

    fn wait(&self, _: usize, id: &str, shown: bool) -> Result<(), String> {
        self.step(format!("wait {id} {shown}"))?;
        let ok = self.showing(id) == shown;
        ok.then_some(()).ok_or_else(|| "it did not change".into())
    }

    fn boxes(&self, w: usize, _: &[String]) -> Result<Vec<Option<RECT>>, String> {
        self.step("boxes".into())?;
        Ok(self.boxes[w - 1].clone())
    }

    fn dpi(&self, _: usize) -> u32 {
        self.dpi
    }

    fn layout(&self, _: usize) -> Option<LayoutId> {
        self.log.borrow_mut().push("layout".into());
        self.layout
    }

    fn type_word(&self, _: usize, _: &str, _: &str, _: LayoutId) -> Result<bool, String> {
        self.step("type".into()).map(|()| self.held)
    }

    fn caret(&self, _: usize, _: &str, key: Move) -> Result<usize, String> {
        let log = self.log.borrow();
        let at = log.iter().filter(|s| s.starts_with("caret")).count();
        drop(log);
        self.step(format!("caret {key:?}"))?;
        Ok(self.caret[at])
    }

    fn grab(&self, _: usize, _: &str) -> Result<Grid, String> {
        self.step("grab".into()).map(|()| self.grid.clone())
    }

    fn restore(&self, _: usize, id: &str) -> Result<(), String> {
        self.step(format!("restore {id}"))?;
        self.field.set(false);
        Ok(())
    }

    fn close(&self, _: usize) -> Result<(), String> {
        self.step("close".into())
    }

    fn saved(&self) -> Saved {
        let at = self.reads.replace(self.reads.get() + 1);
        self.log.borrow_mut().push("saved".into());
        self.saved[at].clone()
    }
}

/// The shipped `[g7]` settings.
pub(super) fn shipped() -> G7 {
    crate::config::load().expect("kx-gates.toml loads").g7
}

/// The box of place `i`, apart from every other.
pub(super) fn place(i: i32) -> RECT {
    RECT {
        left: 10 + 100 * i,
        top: 20,
        right: 60 + 100 * i,
        bottom: 40,
    }
}

/// A white field picture with black text near side `ink`, or none.
pub(super) fn field(ink: Option<Side>) -> Grid {
    const W: usize = 120;
    const H: usize = 24;
    let text = |x: usize| match ink {
        Some(Side::Left) => (8..40).contains(&x),
        Some(Side::Right) => (W - 40..W - 8).contains(&x),
        None => false,
    };
    let px = (0..W * H).flat_map(|i| if text(i % W) { [0, 0, 0, 0] } else { [255; 4] });
    Grid::new(W, H, px.collect()).expect("fills")
}

/// A session in the owner's layout, refusing `refuses`.
pub(super) fn session<'a>(log: &'a Log, refuses: &[LayoutId]) -> Session<'a> {
    Session {
        log,
        now: Cell::new(Some(OWNER)),
        refuses: refuses.to_vec(),
        no_start: false,
        no_front: false,
    }
}

/// Settings that pass for `g`: places that stay at 100 %, the wanted caret, the word held in Arabic and nothing saved.
pub(super) fn passing<'a>(log: &'a Log, g: &G7) -> Fake<'a> {
    let at = |i: usize| Some(place(i32::try_from(i).expect("few")));
    let boxes: Vec<_> = (0..g.places.len()).map(at).collect();
    Fake {
        log,
        last: g.path.last().expect("a path").clone(),
        field_id: g.field.clone(),
        next: g.next.clone(),
        fail: None,
        panic: None,
        boxes: [boxes.clone(), boxes],
        dpi: BASE_DPI,
        caret: caret::expected(&g.word, &g.keys),
        held: true,
        layout: Some(AR),
        grid: field(Some(g.field_start)),
        saved: [Ok(None), Ok(None)],
        paged: Vec::new(),
        page: Cell::new(0),
        field: Cell::new(false),
        visits: Cell::new(0),
        reads: Cell::new(0),
    }
}

/// The steps one visit to the field takes in `g` with every part on the first page, typing when `rtl`.
pub(super) fn visit_steps(g: &G7, rtl: bool) -> Vec<String> {
    let mut steps = vec!["open".to_string(), format!("reads {rtl}")];
    for id in &g.path {
        steps.extend([format!("found {id}"), format!("press {id}")]);
    }
    steps.extend([format!("wait {} true", g.field), "boxes".into()]);
    if rtl {
        steps.extend(["layout".to_string(), "type".into()]);
        steps.extend(g.keys.iter().map(|k| format!("caret {k:?}")));
        steps.push("grab".into());
    }
    steps.extend(g.cancel.iter().map(|id| format!("restore {id}")));
    steps.extend([format!("wait {} false", g.field), "close".into()]);
    steps
}
