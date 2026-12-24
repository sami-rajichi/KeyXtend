//! The parts a PNG is made of, and what stands beside its picture: one no one sees, such as a camera's notes, or bytes
//! after its end.

/// The bytes a PNG starts with.
pub(super) const START: &[u8] = b"\x89PNG\r\n\x1a\n";
/// The parts a picture may have: its size, colours and pixels, and its end.
const KNOWN: [&[u8; FIELD]; 11] = [
    HEAD, COLOURS, b"IDAT", CLEAR, b"gAMA", b"cHRM", b"sRGB", b"sBIT", b"bKGD", b"pHYs", END,
];
pub(super) const HEAD: &[u8; FIELD] = b"IHDR";
/// The list of the colours that an indexed picture's points name, and how solid each of them is.
pub(super) const COLOURS: &[u8; FIELD] = b"PLTE";
pub(super) const CLEAR: &[u8; FIELD] = b"tRNS";
const END: &[u8; FIELD] = b"IEND";
/// The bytes of a part's length, its name and its checksum.
const FIELD: usize = 4;

/// The width and height that the PNG `bytes` say they have.
pub(super) fn size(bytes: &[u8]) -> Option<[u32; 2]> {
    let first = bytes.strip_prefix(START)?.get(FIELD..)?;
    let head = first.strip_prefix(HEAD)?;
    let (wide, rest) = head.split_first_chunk::<FIELD>()?;
    let (high, _) = rest.split_first_chunk::<FIELD>()?;
    Some([wide, high].map(|part| u32::from_be_bytes(*part)))
}

/// One part of a picture: its name, what it holds, and all its bytes with its length and its checksum.
#[derive(Debug, Clone, Copy)]
pub(super) struct Part<'a> {
    pub name: &'a [u8; FIELD],
    pub body: &'a [u8],
    pub all: &'a [u8],
}

/// The parts of the PNG `bytes` up to its end, and what goes on after that.
pub(super) fn parts(bytes: &[u8]) -> Result<(Vec<Part<'_>>, &[u8]), String> {
    let never = || "never ends, so it is no whole picture".to_owned();
    let mut rest = bytes.strip_prefix(START).unwrap_or_default();
    let mut found = Vec::new();
    loop {
        let (length, after) = rest.split_first_chunk::<FIELD>().ok_or_else(never)?;
        let (name, held) = after.split_first_chunk::<FIELD>().ok_or_else(never)?;
        let length = usize::try_from(u32::from_be_bytes(*length)).unwrap_or(usize::MAX);
        let body = held.get(..length).ok_or_else(never)?;
        let (all, next) = rest
            .split_at_checked(length.saturating_add(3 * FIELD))
            .ok_or_else(never)?;
        found.push(Part { name, body, all });
        rest = next;
        if name == END {
            return Ok((found, rest));
        }
    }
}

/// The bytes of a part called `name` that holds `body`.
pub(super) fn part(name: [u8; FIELD], body: &[u8]) -> Vec<u8> {
    let length = u32::try_from(body.len()).unwrap_or(u32::MAX);
    let mut sum = flate2::Crc::new();
    sum.update(&name);
    sum.update(body);
    [
        &length.to_be_bytes(),
        &name[..],
        body,
        &sum.sum().to_be_bytes(),
    ]
    .concat()
}

/// Refuses the PNG `bytes` with a part that is not known, or with more than its picture.
pub(super) fn check(bytes: &[u8]) -> Result<(), String> {
    let (parts, rest) = parts(bytes)?;
    if let Some(part) = parts.iter().find(|part| !KNOWN.contains(&part.name)) {
        let name = part.name.escape_ascii();
        return Err(format!(
            "holds {name}, which no one sees; save it without it"
        ));
    }
    if rest.is_empty() {
        return Ok(());
    }
    Err("goes on after its end; save it again".to_owned())
}
