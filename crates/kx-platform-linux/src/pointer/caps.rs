//! What a device can do, from the kernel's bit sets: the codes of each event type, whether it points as a mouse or a
//! tablet does, and what our copy of it offers and is named. Pure, so every system tests it.

use super::Table;
use std::mem::size_of;

/// One axis's range and settings, as `struct input_absinfo` holds them.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Axis {
    pub value: i32,
    pub min: i32,
    pub max: i32,
    pub fuzz: i32,
    pub flat: i32,
    pub res: i32,
}

/// How many bytes an axis takes: six 32-bit numbers.
pub(super) const AXIS: usize = size_of::<[i32; 6]>();

impl Axis {
    /// The axis in `b`.
    pub(super) fn read(b: &[u8; AXIS]) -> Self {
        let n = |i: usize| {
            let at = i * size_of::<i32>();
            i32::from_ne_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
        };
        Self {
            value: n(0),
            min: n(1),
            max: n(2),
            fuzz: n(3),
            flat: n(4),
            res: n(5),
        }
    }

    /// The axis's bytes.
    pub(super) fn bytes(self) -> [u8; AXIS] {
        let all = [
            self.value, self.min, self.max, self.fuzz, self.flat, self.res,
        ];
        let mut b = [0; AXIS];
        let (chunks, _) = b.as_chunks_mut::<{ size_of::<i32>() }>();
        for (chunk, n) in chunks.iter_mut().zip(all) {
            *chunk = n.to_ne_bytes();
        }
        b
    }
}

/// A device's abilities: each type's codes, its axes and its properties.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Caps {
    pub keys: Vec<u16>,
    pub rels: Vec<u16>,
    pub abs: Vec<(u16, Axis)>,
    pub mscs: Vec<u16>,
    pub props: Vec<u16>,
}

/// The codes whose bits `set` holds, lowest first.
pub(super) fn codes(set: &[u8]) -> Vec<u16> {
    let bits = set.iter().enumerate().flat_map(|(i, byte)| {
        (0..u8::BITS)
            .filter(move |b| byte >> b & 1 == 1)
            .map(move |b| (i, b))
    });
    let width = u8::BITS as usize;
    bits.filter_map(|(i, b)| u16::try_from(i * width + b as usize).ok())
        .collect()
}

/// The codes the system lists for one event type, as hex words of `width` bits with the highest first; `None` when a
/// word is not hex.
pub(super) fn sys_codes(text: &str, width: u32) -> Option<Vec<u16>> {
    let mut out = Vec::new();
    for (i, word) in text.split_whitespace().rev().enumerate() {
        let bits = u64::from_str_radix(word, 16).ok()?;
        for b in (0..width.min(u64::BITS)).filter(|b| bits >> b & 1 == 1) {
            out.push(u16::try_from(i * width as usize + b as usize).ok()?);
        }
    }
    out.sort_unstable();
    Some(out)
}

impl Caps {
    /// The keys, moves and places the system lists for a device, its words `width` bits each; the axes' ranges stay
    /// unknown.
    pub(super) fn sys(key: &str, rel: &str, abs: &str, width: u32) -> Option<Self> {
        let places = sys_codes(abs, width)?;
        Some(Self {
            keys: sys_codes(key, width)?,
            rels: sys_codes(rel, width)?,
            abs: places.into_iter().map(|c| (c, Axis::default())).collect(),
            ..Self::default()
        })
    }

    /// True for a device that points: the left button and both moves or both places, and no finger tool.
    pub(super) fn points(&self, t: &Table) -> bool {
        let both = |list: &[u16]| [t.axes.x, t.axes.y].iter().all(|a| list.contains(a));
        let places: Vec<u16> = self.abs.iter().map(|(code, _)| *code).collect();
        let pad = self.keys.contains(&t.touchpad);
        self.keys.contains(&t.buttons.left) && (both(&self.rels) || both(&places)) && !pad
    }

    /// The two axes' ranges of a device that places, as a tablet; `None` for one that moves.
    pub(super) fn ranges(&self, t: &Table) -> Option<((i32, i32), (i32, i32))> {
        if !self.rels.is_empty() && [t.axes.x, t.axes.y].iter().all(|a| self.rels.contains(a)) {
            return None;
        }
        let range = |want: u16| {
            let (_, a) = self.abs.iter().find(|(code, _)| *code == want)?;
            Some((a.min, a.max))
        };
        Some((range(t.axes.x)?, range(t.axes.y)?))
    }

    /// The keys our copy offers: the device's own, the engine's and its three buttons, each once.
    pub(super) fn copy_keys(&self, t: &Table) -> Vec<u16> {
        let b = &t.buttons;
        let buttons = [b.left, b.right, b.middle];
        let mut all: Vec<u16> = [&self.keys, &t.keys, &buttons[..]].concat();
        all.sort_unstable();
        all.dedup();
        all
    }
}

/// True when a device named `name` is one of our copies.
pub(super) fn ours(name: &str, mark: &str) -> bool {
    name.ends_with(mark)
}

/// The copy's name: `name` then `mark`, `name` cut at a whole character so both fit `room` bytes with the end.
pub(super) fn copy_name(name: &str, mark: &str, room: usize) -> Vec<u8> {
    let fits = room.saturating_sub(mark.len()).saturating_sub(1);
    let mut cut = name.len().min(fits);
    while !name.is_char_boundary(cut) {
        cut -= 1;
    }
    let mut out = Vec::with_capacity(room);
    out.extend_from_slice(&name.as_bytes()[..cut]);
    out.extend_from_slice(mark.as_bytes());
    out.truncate(room.saturating_sub(1));
    out
}

/// The bytes of `struct uinput_setup`: the device's `id`, the copy's `name` in `room` bytes, and no force feedback.
pub(super) fn setup_bytes(id: [u16; 4], name: &[u8], room: usize) -> Vec<u8> {
    let mut b: Vec<u8> = id.iter().flat_map(|n| n.to_ne_bytes()).collect();
    let mut field = vec![0; room];
    let len = name.len().min(room.saturating_sub(1));
    field[..len].copy_from_slice(&name[..len]);
    b.extend(field);
    b.extend(0u32.to_ne_bytes());
    b
}

/// The bytes of `struct uinput_abs_setup`: the axis's code, two bytes the layout leaves, then the axis.
pub(super) fn abs_setup(code: u16, axis: Axis) -> Vec<u8> {
    let mut b = code.to_ne_bytes().to_vec();
    b.extend([0; size_of::<u16>()]);
    b.extend(axis.bytes());
    b
}
