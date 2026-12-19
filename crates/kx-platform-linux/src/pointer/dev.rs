//! The devices the hook grabs and the copies it speaks through, over the kernel's calls. A device is read only while it
//! points and is not one of our copies; nothing here logs its events.

use super::Table;
use super::caps::{AXIS, Axis, Caps, abs_setup, codes, copy_name, ours, setup_bytes};
use super::edges::{Mouse, take};
use super::frame::{Framer, Raw, WIRE};
use super::ioctl::{bare, fill, put, set};
use rustix::fs::{Mode, OFlags, open};
use rustix::io::{self, Errno, read, write};
use std::mem::size_of;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

/// A device that points, opened to be grabbed and read.
pub(super) struct Device {
    fd: OwnedFd,
    pub path: PathBuf,
    pub name: String,
    pub caps: Caps,
    id: [u16; 4],
    framer: Framer,
}

impl Device {
    /// The device at `path`, when it points and is not one of our copies.
    ///
    /// # Errors
    /// The kernel's error when it may not be opened or asked, as without the system rule.
    pub(super) fn open(t: &Table, path: &Path) -> io::Result<Option<Self>> {
        let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let fd = open(path, flags, Mode::empty())?;
        let name = name(t, &fd)?;
        if ours(&name, &t.devices.mark) {
            return Ok(None);
        }
        let caps = abilities(t, &fd)?;
        if !caps.points(t) {
            return Ok(None);
        }
        let id = id(t, &fd)?;
        let framer = Framer::default();
        let path = path.to_path_buf();
        Ok(Some(Self {
            fd,
            path,
            name,
            caps,
            id,
            framer,
        }))
    }

    /// Takes the device for us alone, so only our copy speaks for it; false while something on it is down. What came
    /// before is dropped, as the desktop heard it.
    ///
    /// # Errors
    /// The kernel's error, as when another program holds it or it was pulled out.
    pub(super) fn take(&self, t: &Table) -> io::Result<bool> {
        let mut buf = vec![0u8; WIRE * t.devices.batch];
        loop {
            match read(&self.fd, &mut buf) {
                Ok(n) if n == buf.len() => {}
                Ok(_) | Err(Errno::AGAIN) => break,
                Err(e) => return Err(e),
            }
        }
        take(&Open { t, fd: &self.fd })
    }

    /// Gives the device back to the system.
    pub(super) fn free(&self, t: &Table) {
        let _ = Open { t, fd: &self.fd }.grab(false);
    }

    /// The frames that wait, at most the table's batch of events at a time.
    ///
    /// # Errors
    /// `NODEV` once the device was pulled out; any other read error.
    pub(super) fn frames(&mut self, t: &Table) -> io::Result<Vec<Vec<Raw>>> {
        let mut buf = vec![0u8; WIRE * t.devices.batch];
        let mut out = Vec::new();
        loop {
            let n = match read(&self.fd, &mut buf) {
                Ok(n) => n,
                Err(Errno::AGAIN) => return Ok(out),
                Err(e) => return Err(e),
            };
            let (chunks, _) = buf[..n].as_chunks::<WIRE>();
            for chunk in chunks {
                let raw = Raw::read(chunk);
                out.extend(self.framer.push(t, raw));
            }
            if self.framer.owed() {
                let now = held(t, &self.fd).unwrap_or_default();
                out.extend(self.framer.resync(t, &now));
            }
            if n < buf.len() {
                return Ok(out);
            }
        }
    }

    /// Lets go, as one frame, of all it held when it was pulled out, which the kernel no longer tells; none when nothing.
    pub(super) fn lift(&mut self, t: &Table) -> Option<Vec<Raw>> {
        self.framer.resync(t, &[])
    }

    /// The device's file, for the hook's wait.
    pub(super) const fn fd(&self) -> &OwnedFd {
        &self.fd
    }
}

/// An opened device, as the rule of taking one asks it.
struct Open<'a> {
    t: &'a Table,
    fd: &'a OwnedFd,
}

impl Mouse for Open<'_> {
    type Err = Errno;

    fn down(&self) -> io::Result<bool> {
        // The kernel also drops the key events this handle had queued, as its answer holds them.
        held(self.t, self.fd).map(|keys| !keys.is_empty())
    }

    fn grab(&self, on: bool) -> io::Result<()> {
        set(
            self.fd,
            (self.t.evioc.group, self.t.evioc.grab),
            u16::from(on),
        )
    }
}

/// The device's name, from its bytes up to the first end.
fn name(t: &Table, fd: &OwnedFd) -> io::Result<String> {
    let mut buf = vec![0u8; t.evioc.room];
    let n = fill(fd, (t.evioc.group, t.evioc.name), &mut buf)?;
    let text = &buf[..n.min(buf.len())];
    let end = text.iter().position(|&b| b == 0).unwrap_or(text.len());
    Ok(String::from_utf8_lossy(&text[..end]).into_owned())
}

/// The device's bus, vendor, product and version.
fn id(t: &Table, fd: &OwnedFd) -> io::Result<[u16; 4]> {
    let mut buf = [0u8; size_of::<[u16; 4]>()];
    fill(fd, (t.evioc.group, t.evioc.id), &mut buf)?;
    let at = |i: usize| i * size_of::<u16>();
    let n = |i: usize| u16::from_ne_bytes([buf[at(i)], buf[at(i) + 1]]);
    Ok([n(0), n(1), n(2), n(3)])
}

/// The codes the device has for event type `kind`.
fn bits(t: &Table, fd: &OwnedFd, kind: u16) -> io::Result<Vec<u16>> {
    let mut buf = vec![0u8; t.evioc.room];
    let number = u8::try_from(u16::from(t.evioc.bits) + kind).map_err(|_| Errno::INVAL)?;
    let n = fill(fd, (t.evioc.group, number), &mut buf)?;
    Ok(codes(&buf[..n.min(buf.len())]))
}

/// The keys and buttons the kernel shows down now.
fn held(t: &Table, fd: &OwnedFd) -> io::Result<Vec<u16>> {
    let mut buf = vec![0u8; t.evioc.room];
    let n = fill(fd, (t.evioc.group, t.evioc.key), &mut buf)?;
    Ok(codes(&buf[..n.min(buf.len())]))
}

/// Everything the device can do, its axes read whole.
fn abilities(t: &Table, fd: &OwnedFd) -> io::Result<Caps> {
    let ty = &t.types;
    let mut abs = Vec::new();
    for code in bits(t, fd, ty.abs)? {
        let mut buf = [0u8; AXIS];
        let number = u8::try_from(u16::from(t.evioc.abs) + code).map_err(|_| Errno::INVAL)?;
        fill(fd, (t.evioc.group, number), &mut buf)?;
        abs.push((code, Axis::read(&buf)));
    }
    let mut props = vec![0u8; t.evioc.room];
    let n = fill(fd, (t.evioc.group, t.evioc.props), &mut props)?;
    Ok(Caps {
        keys: bits(t, fd, ty.key)?,
        rels: bits(t, fd, ty.rel)?,
        abs,
        mscs: bits(t, fd, ty.msc)?,
        props: codes(&props[..n.min(props.len())]),
    })
}

/// Our copy of a device, through which the hook speaks; dropping it takes it away.
pub(super) struct Copy {
    fd: OwnedFd,
    destroy: (u8, u8),
}

impl Copy {
    /// A copy of `dev` with its name, ids and abilities, and the engine's keys.
    ///
    /// # Errors
    /// The kernel's error, as without the system rule for `uinput`.
    pub(super) fn make(t: &Table, dev: &Device) -> io::Result<Self> {
        let flags = OFlags::WRONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let fd = open(t.devices.uinput.as_str(), flags, Mode::empty())?;
        let u = &t.uinput;
        let call = |number: u8| (u.group, number);
        let caps = &dev.caps;
        let types = [
            (t.types.key, caps.copy_keys(t), u.keybit),
            (t.types.rel, caps.rels.clone(), u.relbit),
            (t.types.msc, caps.mscs.clone(), u.mscbit),
        ];
        for (kind, list, bit) in types.iter().filter(|(_, list, _)| !list.is_empty()) {
            set(&fd, call(u.evbit), *kind)?;
            list.iter().try_for_each(|&c| set(&fd, call(*bit), c))?;
        }
        if !caps.abs.is_empty() {
            set(&fd, call(u.evbit), t.types.abs)?;
        }
        for &(code, axis) in &caps.abs {
            set(&fd, call(u.absbit), code)?;
            put(&fd, call(u.abs), &abs_setup(code, axis))?;
        }
        caps.props
            .iter()
            .try_for_each(|&p| set(&fd, call(u.propbit), p))?;
        let name = copy_name(&dev.name, &t.devices.mark, u.name);
        put(&fd, call(u.setup), &setup_bytes(dev.id, &name, u.name))?;
        bare(&fd, call(u.create))?;
        Ok(Self {
            fd,
            destroy: call(u.destroy),
        })
    }

    /// The copy's file, for the guard.
    pub(super) const fn fd(&self) -> &OwnedFd {
        &self.fd
    }

    /// Sends `raws`, which end with a report.
    ///
    /// # Errors
    /// The kernel's error, as a full queue.
    pub(super) fn send(&self, raws: &[Raw]) -> io::Result<()> {
        let bytes: Vec<u8> = raws.iter().flat_map(|r| r.bytes()).collect();
        let n = write(&self.fd, &bytes)?;
        if n == bytes.len() {
            Ok(())
        } else {
            Err(Errno::AGAIN)
        }
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = bare(&self.fd, self.destroy);
    }
}
