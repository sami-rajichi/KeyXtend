use proptest::prelude::*;

use super::*;

mod versions;

/// Where the test file puts its parts: the program headers, the dynamic section, the string table and the version table.
const HEADERS: usize = 0x40;
const PH_LEN: usize = 56;
const DYNAMIC: usize = 0x100;
const STRINGS: usize = 0x200;
const VERSIONS: usize = 0x300;
const FILE_LEN: usize = 0x400;
/// Where the one loaded segment maps the file in memory.
const BASE: usize = 0x40_0000;

fn put16(b: &mut [u8], at: usize, v: usize) {
    b[at..at + 2].copy_from_slice(&u16::try_from(v).unwrap().to_le_bytes());
}

fn put32(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

fn put64(b: &mut [u8], at: usize, v: usize) {
    b[at..at + 8].copy_from_slice(&u64::try_from(v).unwrap().to_le_bytes());
}

/// Writes program header `index`: its type, and where it sits in the file and in memory.
fn segment(b: &mut [u8], index: usize, kind: u32, offset: usize, len: usize) {
    let at = HEADERS + index * PH_LEN;
    put32(b, at + P_TYPE_AT, kind);
    put64(b, at + P_OFFSET_AT, offset);
    put64(b, at + P_VADDR_AT, BASE + offset);
    put64(b, at + P_FILESZ_AT, len);
}

/// The versions a test file asks of each library: the library, then each version's name and flags.
type Asked<'a> = &'a [(&'a str, &'a [(&'a str, usize)])];

/// A small 64-bit ELF file needing `needed`, with `runpath` and `rpath` lists when given.
fn elf(needed: &[&str], runpath: Option<&str>, rpath: Option<&str>) -> Vec<u8> {
    elf_asking(needed, runpath, rpath, &[])
}

/// The file `elf` makes, with a version table asking `asked`; no table when it asks none.
fn elf_asking(
    needed: &[&str],
    runpath: Option<&str>,
    rpath: Option<&str>,
    asked: Asked<'_>,
) -> Vec<u8> {
    let mut b = vec![0u8; FILE_LEN];
    b[..MAGIC.len()].copy_from_slice(MAGIC);
    b[CLASS_AT] = CLASS_64;
    b[DATA_AT] = DATA_LE;
    put64(&mut b, PH_OFF_AT, HEADERS);
    put16(&mut b, PH_LEN_AT, PH_LEN);
    put16(&mut b, PH_COUNT_AT, 2);
    let mut strings = vec![0u8];
    let mut tags = Vec::new();
    let named = needed.iter().map(|n| (DT_NEEDED, *n));
    let lists = [(DT_RUNPATH, runpath), (DT_RPATH, rpath)];
    for (tag, text) in named.chain(lists.into_iter().filter_map(|(t, l)| Some((t, l?)))) {
        tags.push((tag, strings.len()));
        strings.extend(text.bytes().chain([0]));
    }
    if !asked.is_empty() {
        tags.push((DT_VERNEED, BASE + VERSIONS));
        versions::table(&mut b, &mut strings, asked);
    }
    tags.extend([
        (DT_STRTAB, BASE + STRINGS),
        (DT_STRSZ, strings.len()),
        (DT_NULL, 0),
    ]);
    for (i, (tag, value)) in tags.iter().enumerate() {
        put64(
            &mut b,
            DYNAMIC + i * DYN_LEN,
            usize::try_from(*tag).unwrap(),
        );
        put64(&mut b, DYNAMIC + i * DYN_LEN + DYN_VAL_AT, *value);
    }
    b[STRINGS..STRINGS + strings.len()].copy_from_slice(&strings);
    segment(&mut b, 0, PT_LOAD, 0, FILE_LEN);
    segment(&mut b, 1, PT_DYNAMIC, DYNAMIC, tags.len() * DYN_LEN);
    b
}

/// The text list `names`, owned.
fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(ToString::to_string).collect()
}

#[test]
fn needed_libraries_and_both_search_lists_are_read() {
    let b = elf(
        &["libQt6Core.so.6", "libc.so.6"],
        Some("$ORIGIN/../lib:$ORIGIN"),
        Some("$ORIGIN/x"),
    );
    let want = Links {
        needed: owned(&["libQt6Core.so.6", "libc.so.6"]),
        runpath: owned(&["$ORIGIN/../lib", "$ORIGIN"]),
        rpath: owned(&["$ORIGIN/x"]),
        ..Links::default()
    };
    assert_eq!(links(&b), Some(want));
}

#[test]
fn an_empty_search_entry_is_kept_as_the_loader_reads_it() {
    let b = elf(&[], Some("$ORIGIN::/opt/qt/lib"), None);
    let runpath = owned(&["$ORIGIN", "", "/opt/qt/lib"]);
    assert_eq!(links(&b).map(|l| l.runpath), Some(runpath));
}

#[test]
fn a_file_without_a_dynamic_section_needs_nothing() {
    let mut b = elf(&["libc.so.6"], None, None);
    put32(&mut b, HEADERS + PH_LEN + P_TYPE_AT, 0);
    assert_eq!(links(&b), Some(Links::default()));
}

#[test]
fn other_classes_byte_orders_and_text_are_not_read() {
    let mut b = elf(&["libc.so.6"], None, None);
    b[CLASS_AT] = 1;
    assert_eq!(links(&b), None);
    let mut b = elf(&["libc.so.6"], None, None);
    b[DATA_AT] = 2;
    assert_eq!(links(&b), None);
    assert_eq!(links(b"\x7fELF is not enough"), None);
    assert_eq!(links(b""), None);
}

#[test]
fn a_name_outside_the_string_table_is_refused() {
    let mut b = elf(&["libc.so.6"], None, None);
    put64(&mut b, DYNAMIC + DYN_VAL_AT, FILE_LEN);
    assert_eq!(links(&b), None);
}

#[test]
fn every_cut_of_a_file_reads_without_panicking() {
    let b = elf(&["libc.so.6"], Some("$ORIGIN"), None);
    for len in 0..b.len() {
        let _ = links(&b[..len]);
    }
    assert_eq!(links(&b[..STRINGS]), None);
}

#[test]
fn linux_libraries_are_so_files_with_or_without_a_version() {
    for name in ["libqxcb.so", "libQt6Core.so.6", "lib/libicudata.so.73.2"] {
        assert!(is_lib(Path::new(name)), "{name}");
    }
    for name in [
        ".so",
        "qmldir",
        "libx.so.",
        "libx.so.6a",
        "libx.SO",
        "x.dll",
        "libx.so.6..",
    ] {
        assert!(!is_lib(Path::new(name)), "{name}");
    }
}

#[test]
fn read_names_a_file_that_is_not_an_elf_file() {
    let dir = crate::test_support::TempDir::new("elf");
    let path = dir.path().join("libx.so");
    std::fs::write(&path, b"not a library").unwrap();
    let err = StageError::BadElf(paths::text(&path));
    assert_eq!(read(&path), Err(DevError::Stage(err)));
}

#[cfg(target_os = "linux")]
#[test]
fn the_running_test_needs_the_c_library() {
    let links = read(&std::env::current_exe().unwrap()).unwrap();
    assert!(
        links.needed.iter().any(|n| n.starts_with("libc.so")),
        "{links:?}"
    );
}

proptest! {
    #[test]
    fn any_bytes_read_without_panicking(bytes in proptest::collection::vec(any::<u8>(), 0..2048)) {
        let _ = links(&bytes);
    }

    #[test]
    fn any_changed_byte_reads_without_panicking(at in 0..FILE_LEN, value in any::<u8>()) {
        let asked: Asked = &[("libc.so.6", &[("GLIBC_2.35", 0), ("GLIBC_2.4", 0)])];
        let mut b = elf_asking(&["libc.so.6"], Some("$ORIGIN"), Some("$ORIGIN"), asked);
        b[at] = value;
        let _ = links(&b);
    }
}
