//! The kernel's device calls the hook makes (`ioctl`), each built from the table's numbers at run time: a buffer the
//! kernel fills, a number or bytes handed to it, or a bare call. Every call holds its memory only while it runs.
#![allow(
    unsafe_code,
    reason = "The kernel's device calls have no safe form; each block says why it holds."
)]

use rustix::io;
use rustix::ioctl::{Direction, Ioctl, IoctlOutput, Opcode, ioctl, opcode};
use std::ffi::c_void;
use std::os::fd::AsFd;
use std::ptr;

/// A call the kernel answers by filling `buf`.
struct Fill<'a> {
    op: Opcode,
    buf: &'a mut [u8],
}

// SAFETY: `fill` builds the opcode with `buf`'s length, so the kernel writes within `buf`, and nothing outlives the call.
unsafe impl Ioctl for Fill<'_> {
    type Output = IoctlOutput;
    const IS_MUTATING: bool = true;

    fn opcode(&self) -> Opcode {
        self.op
    }

    fn as_ptr(&mut self) -> *mut c_void {
        self.buf.as_mut_ptr().cast()
    }

    unsafe fn output_from_ptr(out: IoctlOutput, _: *mut c_void) -> io::Result<IoctlOutput> {
        Ok(out)
    }
}

/// A call that hands the kernel `arg`: a number by value, bytes it only reads, or nothing.
struct Give {
    op: Opcode,
    arg: *mut c_void,
}

// SAFETY: the kernel reads `arg` as a number, or reads the bytes it points at within the opcode's size while the call
// runs; it never writes through it.
unsafe impl Ioctl for Give {
    type Output = IoctlOutput;
    const IS_MUTATING: bool = false;

    fn opcode(&self) -> Opcode {
        self.op
    }

    fn as_ptr(&mut self) -> *mut c_void {
        self.arg
    }

    unsafe fn output_from_ptr(out: IoctlOutput, _: *mut c_void) -> io::Result<IoctlOutput> {
        Ok(out)
    }
}

/// Fills `buf` through call `number` of `group`, sized to it; gives how many bytes the kernel wrote.
pub(super) fn fill(fd: impl AsFd, (group, number): (u8, u8), buf: &mut [u8]) -> io::Result<usize> {
    let op = opcode::from_components(Direction::Read, group, number, buf.len());
    // SAFETY: `Fill` lends `buf` for this call alone, and the opcode's size is its length.
    let n = unsafe { ioctl(fd, Fill { op, buf }) }?;
    Ok(usize::try_from(n).unwrap_or(0))
}

/// Hands the kernel `value` through call `number` of `group`, which takes a number.
pub(super) fn set(fd: impl AsFd, (group, number): (u8, u8), value: u16) -> io::Result<()> {
    let op = opcode::write::<i32>(group, number);
    let arg = ptr::without_provenance_mut(usize::from(value));
    // SAFETY: the kernel takes `arg` as the number itself and follows no pointer.
    unsafe { ioctl(fd, Give { op, arg }) }.map(drop)
}

/// Hands the kernel `bytes` through call `number` of `group`, which reads that many bytes.
pub(super) fn put(fd: impl AsFd, (group, number): (u8, u8), bytes: &[u8]) -> io::Result<()> {
    let op = opcode::from_components(Direction::Write, group, number, bytes.len());
    let arg = bytes.as_ptr().cast_mut().cast();
    // SAFETY: the kernel only reads the opcode's size, `bytes.len()`, while `bytes` lives for this call.
    unsafe { ioctl(fd, Give { op, arg }) }.map(drop)
}

/// Makes the bare call `number` of `group`.
pub(super) fn bare(fd: impl AsFd, (group, number): (u8, u8)) -> io::Result<()> {
    let op = opcode::none(group, number);
    // SAFETY: a call with no argument; the kernel reads nothing through the null pointer.
    unsafe {
        ioctl(
            fd,
            Give {
                op,
                arg: ptr::null_mut(),
            },
        )
    }
    .map(drop)
}
