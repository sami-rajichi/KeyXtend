//! The whole desktop's picture from the Screenshot portal, the only way Wayland gives one: the first asks the user once.
//! The portal leaves a PNG file, which is read, deleted, and turned into pixels by the media worker, never here.

use super::sheet::Sheet;
use super::{Codes, Table};
use crate::bus::Bus;
use crate::uri::to_path;
use crate::wayland::within;
use ashpd::Error;
use ashpd::desktop::screenshot::{Screenshot, ScreenshotOptions, ScreenshotProxy};
use kx_module_api::Redacted;
use kx_module_api::ports::{
    DibAsk, FreezeError, FrozenScreen, MB, PictureError, Pictures, RGBA_BYTES, Rect,
};
use rustix::fs::{Mode, OFlags, open};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Screenshots through the portal, their files read by `pictures`' worker.
pub(super) struct Shots {
    bus: Bus,
    pictures: Arc<dyn Pictures>,
}

impl Shots {
    /// Screenshots whose files `pictures` reads; the portal is asked at the first.
    pub(super) fn new(pictures: Arc<dyn Pictures>) -> Self {
        Self {
            bus: Bus::default(),
            pictures,
        }
    }

    /// Each of `screens` cut from one picture of the whole desktop.
    ///
    /// # Errors
    /// `TooBig` for a picture past the table's size, else `Refused` with the table's code.
    pub(super) fn grab(
        &self,
        t: &Table,
        screens: &[(Rect, u32)],
    ) -> Result<Vec<FrozenScreen>, FreezeError> {
        let png = self.png(t)?;
        let most = t.picture.most_mb.saturating_mul(MB);
        let pixels = most / u64::try_from(RGBA_BYTES).unwrap_or(1);
        let mut worker = self.pictures.open(t.picture.session(pixels));
        let dib = worker.dib(DibAsk {
            png,
            max_bytes: most,
        });
        let dib = dib.map_err(|e| unread(&t.codes, e))?;
        cut(dib.expose(), screens).ok_or(FreezeError::Refused(t.codes.unread))
    }

    /// The portal's PNG of the desktop, its file deleted.
    fn png(&self, t: &Table) -> Result<Redacted<Vec<u8>>, FreezeError> {
        let lost = FreezeError::Refused(t.codes.lost);
        let bus = self.bus.get(t.portal.wait()).ok_or(lost)?;
        let asked = zbus::block_on(within(t.portal.shot(), ask(bus)));
        let shot = asked.ok_or(lost)?.map_err(|e| refusal(&t.codes, &e))?;
        let unread = FreezeError::Refused(t.codes.unread);
        let file = to_path(shot.uri().as_str()).ok_or(unread)?;
        let most = t.picture.most_mb.saturating_mul(MB);
        let png = taken(&file, most).map_err(|e| match e.kind() {
            ErrorKind::FileTooLarge => FreezeError::TooBig,
            _ => unread,
        });
        png.map(Redacted::new)
    }
}

/// Asks the portal on `bus` for the desktop, with no dialog of its own to pick a part. Our name stays untold, as GNOME
/// asks for a named program only while its own window is in front, which ours never is.
async fn ask(bus: zbus::Connection) -> Result<Screenshot, Error> {
    let options = ScreenshotOptions::default()
        .set_interactive(false)
        .set_modal(false);
    let portal = ScreenshotProxy::with_connection(bus).await?;
    portal.screenshot(None, options).await?.response()
}

/// The refusal `e` reads as: the user's or the system's no, or no portal.
fn refusal(codes: &Codes, e: &Error) -> FreezeError {
    FreezeError::Refused(match e {
        Error::Response(_) | Error::Portal(_) => codes.refused,
        _ => codes.lost,
    })
}

/// The refusal a picture the worker did not read gets.
fn unread(codes: &Codes, e: PictureError) -> FreezeError {
    tracing::warn!(error = %e, "the portal's screenshot was not read");
    match e {
        PictureError::TooBig => FreezeError::TooBig,
        _ => FreezeError::Refused(codes.unread),
    }
}

/// The bytes of the portal's `file`, `most` at most, which goes whatever they are, as it was made for us alone.
fn taken(file: &PathBuf, most: u64) -> io::Result<Vec<u8>> {
    let read = plain(file).and_then(|held| within_size(held, most));
    if fs::remove_file(file).is_err() {
        tracing::warn!("the portal's screenshot file could not be deleted");
    }
    read
}

/// `file` opened to read, only when it is a plain file and no link.
fn plain(file: &Path) -> io::Result<File> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let held = File::from(open(file, flags, Mode::empty())?);
    if held.metadata()?.is_file() {
        Ok(held)
    } else {
        Err(ErrorKind::InvalidInput.into())
    }
}

/// The bytes of `held`; `FileTooLarge` past `most`.
fn within_size(held: File, most: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let read = held.take(most.saturating_add(1)).read_to_end(&mut bytes)?;
    if u64::try_from(read).is_ok_and(|n| n <= most) {
        Ok(bytes)
    } else {
        Err(ErrorKind::FileTooLarge.into())
    }
}

/// `screens` cut from bitmap `dib`, which shows the whole desktop: the box from its corner around every screen.
fn cut(dib: &[u8], screens: &[(Rect, u32)]) -> Option<Vec<FrozenScreen>> {
    let sheet = Sheet::read(dib)?;
    let far = |end: fn(&Rect) -> i32| screens.iter().map(|(r, _)| end(r)).max();
    let whole = (far(|r| r.x + r.w)?, far(|r| r.y + r.h)?);
    let one = |&(rect, dpi): &(Rect, u32)| FrozenScreen::new(rect, dpi, sheet.cut(whole, rect)?);
    screens.iter().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::super::TABLE;
    use super::*;
    use crate::testbus::{member, serve};
    use kx_test_support::tempdir::TempDir;
    use std::os::unix::fs::symlink;
    use std::sync::Mutex;

    #[test]
    #[ignore = "needs its own session bus; run as testbus says"]
    fn the_question_goes_without_our_name() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let calls = seen.clone();
        let _portal = serve("org.freedesktop.portal.Desktop", move |conn, call| {
            calls.lock().unwrap().push(member(call));
            let no = "org.freedesktop.portal.Error.Failed";
            zbus::block_on(conn.reply_error(&call.header(), no, &"no")).unwrap();
        });
        let bus = Bus::default().get(TABLE.as_ref().unwrap().portal.wait());
        assert!(zbus::block_on(ask(bus.unwrap())).is_err());
        let seen = seen.lock().unwrap();
        assert!(!seen.is_empty(), "nothing was asked");
        assert!(!seen.contains(&"Register".to_owned()), "{seen:?}");
    }

    #[test]
    fn the_portals_file_is_read_once_and_gone() {
        let dir = TempDir::new("shot").unwrap();
        let file = dir.path().join("a.png");
        fs::write(&file, b"abc").unwrap();
        assert_eq!(taken(&file, 3).unwrap(), b"abc");
        assert!(!file.exists());
    }

    #[test]
    fn a_file_past_the_size_and_a_link_are_refused_and_gone_but_never_what_the_link_names() {
        let dir = TempDir::new("shot-odd").unwrap();
        let (file, link) = (dir.path().join("a.png"), dir.path().join("b.png"));
        fs::write(&file, b"abcd").unwrap();
        symlink(&file, &link).unwrap();
        assert!(taken(&link, 9).is_err());
        assert!(!link.exists() && file.exists(), "only the link went");
        let big = taken(&file, 3).unwrap_err();
        assert_eq!(big.kind(), ErrorKind::FileTooLarge);
        assert!(!file.exists());
    }
}
