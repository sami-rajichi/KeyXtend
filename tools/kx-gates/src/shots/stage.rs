//! The real stage: the simulated hand over the ground and the test build. It acts only while the guard lets it, and only
//! where one of our own windows is on top.

use std::cell::RefCell;
use std::sync::Arc;

use kx_module_api::ports::{Point, Rect};
use spike_core::clock::now_us;

use super::area;
use super::desk::Desk;
use super::film::roll::Shared;
use super::ground::window::Ground;
use super::play::{Stage, target};
use super::pointer::{Shape, live};
use super::pose::Told;
use super::shown::{self, View};
use super::table::{Kind, Land, Say, Shots, Snap, Spot, Turn, Until};
use crate::apps::Ctx;
use crate::mouseguard;
use crate::out::say;
use crate::simin::{self, Act};
use crate::simuser;
use crate::win::{poll_until, sleep_ms};

pub mod app;
pub mod asked;
pub mod hand;
mod teller;

use app::App;
use asked::Asked;
use hand::Button;
pub use hand::go_to;
pub use teller::Hears;

/// The stage of one scene.
pub struct Live<'a> {
    /// The run.
    pub ctx: &'a Ctx<'a>,
    /// The table.
    pub table: &'a Shots,
    /// The ground with the scene's desk on it.
    pub ground: &'a Ground,
    /// The test build.
    pub app: &'a App,
    /// The room above the keyboard.
    pub room: Rect,
    /// The language and the look that show.
    pub worn: Worn<'a>,
    /// The scene's box and what Snip takes of it, in a scene that shows Snip's windows.
    pub snaps: Option<(Rect, Snap)>,
    /// The filming, once it runs.
    pub film: Option<Arc<Shared>>,
    /// The left button.
    button: Button,
    /// Whom the test build hears, and what it was told last.
    hears: Hears<'a>,
    told: Told,
}

/// What the test build speaks, and its look as a theme and its mode.
#[derive(Debug, Clone, Copy)]
pub struct Worn<'a> {
    /// The language.
    pub lang: &'a str,
    /// The look.
    pub dress: (&'a str, &'a str),
}

/// Where the pointer is, for the hand.
fn here() -> Result<Point, String> {
    let now = live::now().map(|(at, _)| at);
    now.ok_or_else(|| "the pointer is hidden".into())
}

impl<'a> Live<'a> {
    /// The stage over `ground` and `app`, which `hears` what it is told, with the filming not yet begun.
    pub fn new(
        (ctx, table): (&'a Ctx<'a>, &'a Shots),
        (ground, app): (&'a Ground, &'a App),
        (room, hears): (Rect, Hears<'a>),
        worn: Worn<'a>,
    ) -> Self {
        app.shows(None);
        Self {
            ctx,
            table,
            ground,
            app,
            room,
            worn,
            snaps: None,
            film: None,
            button: Button::default(),
            hears,
            told: Told::default(),
        }
    }

    /// Waits up to `max_ms` until `f` gives something, looking each time whether the run must end.
    pub fn wait<T>(&self, max_ms: u64, what: &str, f: impl Fn() -> Option<T>) -> Result<T, String> {
        let poll_ms = self.ctx.cfg.timing.poll_ms;
        let look = || self.check().map_or_else(|e| Some(Err(e)), |()| f().map(Ok));
        poll_until(max_ms, poll_ms, look)
            .unwrap_or_else(|| Err(format!("{what} within {max_ms} ms")))
    }

    /// Moves the pointer to where it waits.
    pub fn park(&mut self) -> Result<(), String> {
        let to = self.find(&Spot::Park)?.ok_or("no place to wait")?;
        self.go(area::point(to, [0.0; 2]))
    }

    /// Refuses to press where another program's window would take it, or a key of the keyboard while another program is in
    /// front, as that one would take what the key types.
    fn ours(&self, at: Point) -> Result<(), String> {
        let pids = [self.app.pid, std::process::id()];
        let keys = self.app.find(&Spot::Keyboard);
        if keys.is_some_and(|r| area::over(r, at)) {
            hand::front(&pids)?;
        }
        hand::ours(at, &pids)
    }

    /// Waits until the app shows the view `name` with exactly its words; else it says what differs.
    fn view(&self, name: &str) -> Result<(), String> {
        let view = shown::view(name, self.worn.dress, self.worn.lang)?;
        let last = RefCell::new(String::new());
        let there = || {
            let misses = view.misses(|spot| self.app.says(spot, view.on));
            misses.map_or(Some(()), |why| {
                last.replace(why);
                None
            })
        };
        let waited = self.wait(self.table.time.until_max_ms, "the view did not come", there);
        waited.map_err(|e| format!("{e}: {}", last.take()))?;
        self.app.shows(Some(view));
        Ok(())
    }

    /// The scroll pad's frame shows around the page on the desk.
    fn framed(&self) -> bool {
        let page = |d: &Desk| {
            d.things
                .iter()
                .find(|t| t.kind == Kind::Page)
                .map(|t| t.sheet)
        };
        let (page, off_by) = (self.ground.desk(page).flatten(), self.table.app.off_by);
        let shown = self.app.frame().zip(page);
        shown.is_some_and(|(frame, page)| area::close(frame, page, off_by))
    }
}

/// Fails once the run must end: the owner took the mouse, or pressed Esc on the `ground`.
pub fn goes_on(ground: &Ground) -> Result<(), String> {
    mouseguard::allowed()?;
    ground.check()
}

impl Stage for Live<'_> {
    fn now_us(&self) -> i64 {
        now_us()
    }

    fn check(&self) -> Result<(), String> {
        goes_on(self.ground)?;
        let film = self.film.as_ref();
        film.map_or(Ok(()), |f| f.check().map_err(|miss| miss.why))
    }

    fn find(&self, spot: &Spot) -> Result<Option<Rect>, String> {
        Ok(match spot {
            _ if spot.of_app() => self.app.find(spot),
            Spot::Pointer => live::now().map(|(at, _)| area::rect(at.x, at.y, 0, 0)),
            Spot::Park => {
                let at = area::point(self.room, self.table.desk.park);
                Some(area::rect(at.x, at.y, 0, 0))
            }
            _ => self.ground.desk(|d| d.sheet_of(spot)).flatten(),
        })
    }

    fn guess(&self, spot: &Spot) -> Option<Rect> {
        let held = self.ground.desk(Desk::holding) == Some(true);
        self.app.guess(spot, held)
    }

    fn turn(&mut self, turn: &Turn) -> Result<(), String> {
        let max_ms = self.table.time.until_max_ms;
        let read = || self.app.lit(&turn.id).ok();
        if self.wait(max_ms, "the key could not be read", read)? == turn.on {
            return Ok(());
        }
        let key = Spot::Id(turn.id.clone());
        let at = self.find(&key)?.ok_or("the key does not show")?;
        let land = Land {
            at: turn.at,
            by: [0.0; 2],
        };
        self.go(target(at, land, self.scale()))?;
        self.click()?;
        let asked = Asked::default();
        let lit = || asked.yes(self.app.lit(&turn.id).map(|lit| lit == turn.on));
        let waited = self.wait(
            self.ctx.cfg.gate_input.lit_ms,
            "the key did not change",
            lit,
        );
        waited.map_err(|e| asked.missed(&e))
    }

    fn go(&mut self, to: Point) -> Result<(), String> {
        go_to(&self.table.time, here()?, to)
    }

    fn again(&mut self) -> Result<(), String> {
        sleep_ms(self.table.time.again_ms);
        self.click()
    }

    fn click(&mut self) -> Result<(), String> {
        let at = here()?;
        self.ours(at)?;
        simin::as_user(&[Act::Down(hand::pt(at))])?;
        self.button.down(at);
        sleep_ms(self.ctx.cfg.sim.click_ms);
        self.release()
    }

    fn press(&mut self) -> Result<i64, String> {
        sleep_ms(self.table.time.lead_ms);
        let at = here()?;
        self.ours(at)?;
        let now = now_us();
        simin::as_user(&[Act::Down(hand::pt(at))])?;
        self.button.down(at);
        Ok(now)
    }

    fn release(&mut self) -> Result<(), String> {
        let (max_ms, poll_ms) = (self.table.time.let_go_max_ms, self.ctx.cfg.timing.poll_ms);
        self.button.up(here().ok(), |at| {
            let up = || simin::as_user(&[Act::Up(hand::pt(at))]).ok();
            let why = || format!("the left button did not come up within {max_ms} ms");
            poll_until(max_ms, poll_ms, up).ok_or_else(why)
        })
    }

    fn until(&mut self, what: &Until) -> Result<(), String> {
        if let Until::View(name) = what {
            return self.view(name);
        }
        let max_ms = self.table.time.until_max_ms;
        let came = || match what {
            Until::Menu => self.ground.opened_us().is_some(),
            Until::Held => self.ground.desk(Desk::holding) == Some(true),
            Until::Dropped => self.ground.desk(Desk::holding) == Some(false),
            Until::Shows(spot) => self.app.find(spot).is_some(),
            Until::Framed => self.framed(),
            Until::View(_) => false,
        };
        let why = format!("{what:?} did not come");
        self.wait(max_ms, &why, || came().then_some(()))
    }

    fn tell(&mut self, say: &Say) -> Result<(), String> {
        self.then(say)
    }

    fn still(&mut self) -> Result<(), String> {
        let (t, Some(film)) = (&self.table.time, self.film.as_ref()) else {
            return Err("nothing is filmed yet".into());
        };
        let quiet = || film.quiet(now_us(), t.settle_ms).then_some(());
        self.wait(
            t.settle_max_ms,
            "something in the box went on moving, so it did not rest",
            quiet,
        )
    }

    fn opened_us(&self) -> Option<i64> {
        self.ground.opened_us()
    }

    fn windows(&self) -> Vec<Rect> {
        self.app.windows()
    }

    fn view(&self) -> Option<&'static View> {
        self.app.view()
    }

    fn shape(&self) -> Option<Shape> {
        live::shape()
    }

    fn scale(&self) -> f64 {
        self.app.scale
    }
}

impl Drop for Live<'_> {
    /// Lets the button go when a step broke off with it down.
    fn drop(&mut self) {
        if !self.button.held() {
            return;
        }
        let let_go = self.release();
        if let Err(why) = simuser::release_all().and(let_go) {
            say!("{why}: click once yourself");
        }
    }
}
