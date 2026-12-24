//! The Windows resources beside the manifest: the program's icons and its version facts, written as the `.res` file the
//! linker takes. Each program's build script uses it, and `tests/build_res.rs` checks it.
//!
//! The first icon is the program's own, as Explorer and a shortcut take the lowest group's.

/// The resource types Windows gives numbers, and the one language used, US English in Unicode.
pub const ICON: u16 = 3;
pub const ICON_GROUP: u16 = 14;
pub const VERSION: u16 = 16;
pub const LANG: u16 = 0x0409;
const UNICODE: u16 = 1200;
/// The one version resource's id.
const VERSION_ID: u16 = 1;
/// An `.ico` file's head, its list entries, where an entry keeps its picture's length and place, and how much of one a
/// group's entry repeats before the picture's id.
const ICO_HEAD: usize = 6;
const ICO_ENTRY: usize = 16;
const ICO_LEN_AT: usize = 8;
const ICO_PLACE_AT: usize = 12;
const GROUP_KEEPS: usize = 12;
/// A resource's head without its own two lengths: both names, the data version, the flags, the language and two
/// unused numbers; and the flags Windows' own compiler writes (moveable, pure, discardable).
const FLAGS: u16 = 0x1030;
const BY_NUMBER: u16 = 0xffff;
const WORD: usize = 4;
/// A version block's fixed part: its magic, layout, file system and kind, a program for Windows NT.
const FIXED_MAGIC: u32 = 0xfeef_04bd;
const FIXED_LAYOUT: u32 = 0x0001_0000;
const FLAGS_MASK: u32 = 0x3f;
const FOR_NT: u32 = 0x0004_0004;
const A_PROGRAM: u32 = 1;
/// How a version block says its value is text or bytes.
const TEXT: u16 = 1;
const BYTES: u16 = 0;

/// One resource: its type, id and bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub kind: u16,
    pub id: u16,
    pub data: Vec<u8>,
}

/// What a program says of itself in Explorer's Details and in Task Manager.
pub struct Facts<'a> {
    pub product: &'a str,
    pub about: &'a str,
    pub maker: &'a str,
    pub copyright: &'a str,
    /// The version as Cargo writes it, `major.minor.patch`.
    pub version: &'a str,
    /// The program's name without its extension.
    pub program: &'a str,
}

/// Every resource of a program: icon group 1 from the first of `icos`, 2 from the next, and the version facts.
///
/// # Errors
/// When an `.ico` file or the version does not read.
pub fn entries(icos: &[Vec<u8>], facts: &Facts) -> Result<Vec<Entry>, String> {
    let mut out: Vec<Entry> = Vec::new();
    let mut next = 1;
    for (i, ico) in icos.iter().enumerate() {
        let group = small(i + 1)?;
        out.extend(icon(ico, group, &mut next)?);
    }
    out.push(Entry {
        kind: VERSION,
        id: VERSION_ID,
        data: version(facts)?,
    });
    Ok(out)
}

/// The pictures of the `.ico` file `ico` under ids from `next` on, then the group `id` that lists them.
fn icon(ico: &[u8], id: u16, next: &mut u16) -> Result<Vec<Entry>, String> {
    let cut = || format!("icon {id} is cut short");
    let head = ico.get(..ICO_HEAD).ok_or_else(cut)?;
    let count = usize::from(u16::from_le_bytes([head[4], head[5]]));
    let mut group = head.to_vec();
    let mut out = Vec::new();
    for i in 0..count {
        let at = ICO_HEAD + i * ICO_ENTRY;
        let entry = ico.get(at..at + ICO_ENTRY).ok_or_else(cut)?;
        let (len, from) = (number(entry, ICO_LEN_AT)?, number(entry, ICO_PLACE_AT)?);
        let data = ico.get(from..).and_then(|rest| rest.get(..len));
        out.push(Entry {
            kind: ICON,
            id: *next,
            data: data.ok_or_else(cut)?.to_vec(),
        });
        group.extend(&entry[..GROUP_KEEPS]);
        group.extend(next.to_le_bytes());
        *next += 1;
    }
    out.push(Entry {
        kind: ICON_GROUP,
        id,
        data: group,
    });
    Ok(out)
}

/// The version block of `facts`: the numbers, then the same facts as text.
fn version(facts: &Facts) -> Result<Vec<u8>, String> {
    let numbers = numbers(facts.version)?;
    let file = format!("{}.exe", facts.program);
    let texts = [
        ("CompanyName", facts.maker),
        ("FileDescription", facts.about),
        ("FileVersion", facts.version),
        ("InternalName", facts.program),
        ("LegalCopyright", facts.copyright),
        ("OriginalFilename", &file),
        ("ProductName", facts.product),
        ("ProductVersion", facts.version),
    ];
    let mut rows = Vec::new();
    for (key, value) in texts {
        let value: Vec<u16> = value.encode_utf16().chain([0]).collect();
        let len = small(value.len())?;
        let bytes: Vec<u8> = value.iter().flat_map(|c| c.to_le_bytes()).collect();
        join(&mut rows, &block(key, TEXT, len, &bytes, &[])?);
    }
    let table = block(&format!("{LANG:04X}{UNICODE:04X}"), TEXT, 0, &[], &rows)?;
    let mut kids = block("StringFileInfo", TEXT, 0, &[], &table)?;
    let tongue = [LANG.to_le_bytes(), UNICODE.to_le_bytes()].concat();
    let tongue = block("Translation", BYTES, small(tongue.len())?, &tongue, &[])?;
    join(&mut kids, &block("VarFileInfo", TEXT, 0, &[], &tongue)?);
    let fixed = fixed(numbers);
    block("VS_VERSION_INFO", BYTES, small(fixed.len())?, &fixed, &kids)
}

/// The block's fixed numbers for version `[major, minor, patch]`, the file's and the product's alike.
fn fixed([major, minor, patch]: [u16; 3]) -> Vec<u8> {
    let high = u32::from(major) << 16 | u32::from(minor);
    let low = u32::from(patch) << 16;
    let numbers = [
        [FIXED_MAGIC, FIXED_LAYOUT, high, low, high, low],
        [FLAGS_MASK, 0, FOR_NT, A_PROGRAM, 0, 0],
    ];
    let all = numbers.as_flattened().iter().chain([&0]);
    all.flat_map(|n| n.to_le_bytes()).collect()
}

/// The three numbers of `version`, without what follows a `-` or a `+`.
fn numbers(version: &str) -> Result<[u16; 3], String> {
    let plain = version.split(['-', '+']).next().unwrap_or_default();
    let parts: Result<Vec<u16>, _> = plain.split('.').map(str::parse).collect();
    let parts = parts.map_err(|e| format!("version {version}: {e}"))?;
    parts
        .try_into()
        .map_err(|_| format!("version {version} needs three numbers"))
}

/// One version block: its length, its value's, its kind, its key, the value and what it holds, each on a word.
fn block(key: &str, kind: u16, len: u16, value: &[u8], kids: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = [[0; 2], len.to_le_bytes(), kind.to_le_bytes()].concat();
    out.extend(key.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    for part in [value, kids] {
        if !part.is_empty() {
            join(&mut out, part);
        }
    }
    let whole = small(out.len())?;
    out[..2].copy_from_slice(&whole.to_le_bytes());
    Ok(out)
}

/// Adds `part` to `out` on the next word.
fn join(out: &mut Vec<u8>, part: &[u8]) {
    out.resize(out.len().next_multiple_of(WORD), 0);
    out.extend(part);
}

/// The `.res` file of `entries`: an empty resource first, which marks the 32-bit format, then each one on a word.
///
/// # Errors
/// When a resource is too long for the format.
pub fn file(entries: &[Entry]) -> Result<Vec<u8>, String> {
    let empty = Entry {
        kind: 0,
        id: 0,
        data: Vec::new(),
    };
    let mut out = Vec::new();
    for e in std::iter::once(&empty).chain(entries) {
        let (flags, lang) = if e.kind == 0 { (0, 0) } else { (FLAGS, LANG) };
        let names = [
            BY_NUMBER, e.kind, BY_NUMBER, e.id, 0, 0, flags, lang, 0, 0, 0, 0,
        ];
        let len = u32::try_from(e.data.len()).map_err(|e| e.to_string())?;
        let head = 2 * size_of::<u32>() + names.len() * size_of::<u16>();
        out.extend(len.to_le_bytes());
        out.extend(u32::from(small(head)?).to_le_bytes());
        out.extend(names.iter().flat_map(|n| n.to_le_bytes()));
        out.extend(&e.data);
        out.resize(out.len().next_multiple_of(WORD), 0);
    }
    Ok(out)
}

/// `n` as the format's 16-bit numbers.
fn small(n: usize) -> Result<u16, String> {
    u16::try_from(n).map_err(|e| format!("{n}: {e}"))
}

/// The 32-bit number at `at` of `bytes`.
fn number(bytes: &[u8], at: usize) -> Result<usize, String> {
    let four = bytes.get(at..at + size_of::<u32>());
    let four: [u8; 4] = four
        .and_then(|b| b.try_into().ok())
        .ok_or("a number is cut short")?;
    usize::try_from(u32::from_le_bytes(four)).map_err(|e| e.to_string())
}
