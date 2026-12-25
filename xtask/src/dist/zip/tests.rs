//! Tests of the zip writer, read back by a reader that walks the directory as Explorer does.

use std::io::Read as _;

use flate2::read::DeflateDecoder;

use super::*;

/// Reads 2 or 4 little-endian bytes at `at`.
fn u16_at(z: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([z[at], z[at + 1]])
}

fn u32_at(z: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([z[at], z[at + 1], z[at + 2], z[at + 3]])
}

fn usize_at(z: &[u8], at: usize) -> usize {
    usize::try_from(u32_at(z, at)).unwrap()
}

/// Each entry of zip `z` from its directory: its name, attributes and bytes, checked against its checksum.
pub(crate) fn read(z: &[u8]) -> Vec<(String, u32, Vec<u8>)> {
    let end = z.len() - 22;
    assert_eq!(u32_at(z, end), END);
    let (count, mut at) = (u16_at(z, end + 10), usize_at(z, end + 16));
    let mut entries = Vec::new();
    for _ in 0..count {
        assert_eq!(u32_at(z, at), CENTRAL);
        assert_eq!(u16_at(z, at + 8), UTF8);
        let (method, crc, size) = (u16_at(z, at + 10), u32_at(z, at + 16), usize_at(z, at + 24));
        let len = usize::from(u16_at(z, at + 28));
        let (attr, local) = (u32_at(z, at + 38), usize_at(z, at + 42));
        let name = String::from_utf8(z[at + 46..at + 46 + len].to_vec()).unwrap();
        assert_eq!(u32_at(z, local), LOCAL);
        let data = &z[local + 30 + len..][..usize_at(z, local + 18)];
        let mut bytes = Vec::new();
        match method {
            DEFLATE => drop(DeflateDecoder::new(data).read_to_end(&mut bytes).unwrap()),
            _ => bytes.extend(data),
        }
        let mut sum = Crc::new();
        sum.update(&bytes);
        assert_eq!((sum.sum(), bytes.len()), (crc, size), "{name}");
        entries.push((name, attr, bytes));
        at += 46 + len;
    }
    entries
}

/// A zip of two files and an empty folder.
fn sample() -> Vec<u8> {
    let mut zip = Zip::new(6);
    zip.file("KeyXtend/keyxtend.exe", &b"MZ".repeat(500))
        .unwrap();
    zip.file("KeyXtend/agreement/ar.txt", "اتفاقية".as_bytes())
        .unwrap();
    zip.folder("KeyXtend/data").unwrap();
    zip.finish().unwrap()
}

#[test]
fn every_entry_reads_back_as_written() {
    let got = read(&sample());
    let names: Vec<&str> = got.iter().map(|(n, ..)| n.as_str()).collect();
    assert_eq!(
        names,
        [
            "KeyXtend/keyxtend.exe",
            "KeyXtend/agreement/ar.txt",
            "KeyXtend/data/"
        ]
    );
    assert_eq!(got[0].2, b"MZ".repeat(500));
    assert_eq!(got[1].2, "اتفاقية".as_bytes());
    assert_eq!((got[2].1, got[2].2.len()), (FOLDER_ATTR, 0));
}

#[test]
fn the_same_files_make_the_same_zip() {
    assert_eq!(sample(), sample());
}

#[test]
fn a_name_that_is_not_relative_is_refused() {
    let mut zip = Zip::new(6);
    for bad in ["", "/KeyXtend/a", r"KeyXtend\a"] {
        assert!(zip.file(bad, b"x").is_err(), "{bad:?}");
    }
}
