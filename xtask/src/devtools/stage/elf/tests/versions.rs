//! The versions a file asks its libraries for: each that must be there is read once, a weak one is left out, and a table
//! that leaves the file, steps short, goes over its records again or names no text is refused.

use super::*;

/// Writes the version table that asks `asked` into `b`, its names into `strings`.
pub(super) fn table(b: &mut [u8], strings: &mut Vec<u8>, asked: Asked<'_>) {
    let mut add = |text: &str| {
        let at = u32::try_from(strings.len()).unwrap();
        strings.extend(text.bytes().chain([0]));
        at
    };
    let len = |n: usize| u32::try_from(n * VER_LEN).unwrap();
    let mut at = VERSIONS;
    for (i, (lib, names)) in asked.iter().enumerate() {
        put32(b, at + VN_FILE_AT, add(lib));
        put32(b, at + VN_AUX_AT, len(1));
        let last = i + 1 == asked.len();
        let next = if last { 0 } else { len(1 + names.len()) };
        put32(b, at + VN_NEXT_AT, next);
        for (j, (name, flags)) in names.iter().enumerate() {
            at += VER_LEN;
            put16(b, at + VNA_FLAGS_AT, *flags);
            put32(b, at + VNA_NAME_AT, add(name));
            let last = j + 1 == names.len();
            put32(b, at + VNA_NEXT_AT, if last { 0 } else { len(1) });
        }
        at += VER_LEN;
    }
}

/// Where a version table keeps the library's name, which the reader does not need.
const VN_FILE_AT: usize = 4;

/// The versions a file with a table of `asked` asks for.
fn asks(asked: Asked<'_>) -> Option<Vec<String>> {
    links(&elf_asking(&["libc.so.6"], None, None, asked)).map(|l| l.versions)
}

#[test]
fn every_version_asked_of_every_library_is_read_once() {
    let asked: Asked = &[
        ("libc.so.6", &[("GLIBC_2.39", 0), ("GLIBC_2.4", 0)]),
        (
            "libm.so.6",
            &[("GLIBC_2.4", 0), ("GLIBC_2.35", 0), ("GLIBC_2.27", 0)],
        ),
    ];
    let want = ["GLIBC_2.27", "GLIBC_2.35", "GLIBC_2.39", "GLIBC_2.4"];
    assert_eq!(asks(asked), Some(owned(&want)));
    assert_eq!(asks(&[]), Some(Vec::new()), "no table asks nothing");
}

#[test]
fn a_weak_version_is_left_out_as_the_loader_goes_on_without_it() {
    let weak = usize::from(VER_FLG_WEAK);
    let asked: Asked = &[("libc.so.6", &[("GLIBC_2.39", weak), ("GLIBC_2.4", 0)])];
    assert_eq!(asks(asked), Some(owned(&["GLIBC_2.4"])));
}

#[test]
fn a_version_table_that_is_not_whole_is_refused() {
    let asked: Asked = &[
        ("libc.so.6", &[("GLIBC_2.35", 0), ("GLIBC_2.4", 0)]),
        ("libm.so.6", &[("GLIBC_2.35", 0)]),
    ];
    let whole = elf_asking(&["libc.so.6"], None, None, asked);
    assert!(links(&whole).is_some());
    let name = VERSIONS + VER_LEN;
    let far = u32::try_from(FILE_LEN).unwrap();
    for (at, value, what) in [
        (VERSIONS + VN_AUX_AT, far, "names after the file"),
        (VERSIONS + VN_AUX_AT, u32::MAX, "names far away"),
        (VERSIONS + VN_NEXT_AT, far, "a library after the file"),
        (VERSIONS + VN_NEXT_AT, 1, "a library inside the last one"),
        (name + VNA_NAME_AT, far, "a name outside the string table"),
        (name + VNA_NEXT_AT, u32::MAX, "a next name far away"),
        (name + VNA_NEXT_AT, 1, "a next name inside the last one"),
    ] {
        let mut b = whole.clone();
        put32(&mut b, at, value);
        assert_eq!(links(&b), None, "{what}");
    }
}

#[test]
fn a_version_table_outside_the_loaded_file_is_refused() {
    let asked: Asked = &[("libc.so.6", &[("GLIBC_2.35", 0)])];
    let mut b = elf_asking(&[], None, None, asked);
    put64(&mut b, DYNAMIC + DYN_VAL_AT, BASE + FILE_LEN);
    assert_eq!(links(&b), None);
}

#[test]
fn a_table_that_goes_over_its_records_again_is_refused() {
    let many = (FILE_LEN - VERSIONS) / VER_LEN / 2;
    let mut b = elf_asking(&[], None, None, &[("libc.so.6", &[("GLIBC_2.35", 0)])]);
    let len = |n: usize| u32::try_from(n * VER_LEN).unwrap();
    // `many` libraries, each asking for the one long chain of names that follows them.
    for i in 0..many {
        let (lib, name) = (VERSIONS + i * VER_LEN, VERSIONS + (many + i) * VER_LEN);
        let more = if i + 1 == many { 0 } else { len(1) };
        put32(&mut b, lib + VN_AUX_AT, len(many - i));
        put32(&mut b, lib + VN_NEXT_AT, more);
        put16(&mut b, name + VNA_FLAGS_AT, 0);
        put32(&mut b, name + VNA_NAME_AT, 0);
        put32(&mut b, name + VNA_NEXT_AT, more);
    }
    assert_eq!(links(&b), None);
}

#[test]
fn a_repeated_tag_of_a_table_is_refused_as_it_could_hide_one() {
    let asked: Asked = &[("libc.so.6", &[("GLIBC_2.35", 0)])];
    let whole = elf_asking(&["libc.so.6", "libm.so.6"], None, None, asked);
    assert!(links(&whole).is_some());
    for tag in [DT_VERNEED, DT_STRTAB, DT_STRSZ] {
        let mut b = whole.clone();
        // The first entry, a needed library, becomes the tag's second one, with the value the other has.
        let mut entries = (DYNAMIC..STRINGS).step_by(DYN_LEN);
        let same = entries.find(|at| u64_at(&whole, *at) == Some(tag)).unwrap();
        b.copy_within(same..same + DYN_LEN, DYNAMIC);
        assert_eq!(links(&b), None, "{tag:#x}");
    }
}

#[test]
fn every_cut_of_a_file_with_versions_reads_without_panicking() {
    let asked: Asked = &[("libc.so.6", &[("GLIBC_2.35", 0), ("GLIBC_2.4", 0)])];
    let b = elf_asking(&["libc.so.6"], None, None, asked);
    for len in 0..b.len() {
        let _ = links(&b[..len]);
    }
    assert_eq!(links(&b[..VERSIONS]), None);
}

#[cfg(target_os = "linux")]
#[test]
fn the_running_test_asks_the_c_library_for_versions() {
    let links = read(&std::env::current_exe().unwrap()).unwrap();
    let c_library = |v: &String| v.starts_with("GLIBC_2.");
    assert!(links.versions.iter().any(c_library), "{links:?}");
}
