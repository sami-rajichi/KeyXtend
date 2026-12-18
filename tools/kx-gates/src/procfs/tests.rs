//! The readings of /proc, over texts as Linux 6 writes them.

use super::*;

/// A `smaps_rollup` as Linux writes it, trimmed to the lines read and a few others.
const ROLLUP: &str = "\
55d7c4a00000-7ffd8a7f9000 ---p 00000000 00:00 0                          [rollup]
Rss:              120000 kB
Pss:               90000 kB
Private_Clean:     30000 kB
Private_Dirty:     70000 kB
Anonymous:         68000 kB
Swap:               5000 kB
SwapPss:            5000 kB
";

#[test]
fn private_memory_is_the_pages_made_in_memory_and_commit_adds_the_swapped_ones() {
    // Program code read from disk (`Private_Clean`) is left out, as Windows leaves out a DLL's pages.
    let got = private(ROLLUP).unwrap();
    assert!(
        (got.resident_mb - 69.632).abs() < 1e-9,
        "{}",
        got.resident_mb
    );
    assert!(
        (got.committed_mb - 74.752).abs() < 1e-9,
        "{}",
        got.committed_mb
    );
}

#[test]
fn a_rollup_without_its_made_pages_line_reads_as_nothing() {
    assert!(private("Rss: 10 kB\n").is_none());
    assert!(private("Anonymous: x kB\nSwap: 1 kB\n").is_none());
    assert!(
        private("Anonymous: 1024 kB\n").is_some(),
        "no swap line is no swap"
    );
}

#[test]
fn cpu_ticks_are_user_and_system_time_after_the_program_name() {
    let stat =
        "4242 (key xtend) S 1 4242 4242 0 -1 4194560 900 0 0 0 150 37 0 0 20 0 12 0 1000 0 0";
    assert_eq!(ticks(stat), Some(187));
    let odd = "7 (a) b) R 1 7 7 0 -1 0 0 0 0 0 5 6 0 0 20 0 1 0 1 0 0";
    assert_eq!(ticks(odd), Some(11), "a name holding a bracket");
    assert_eq!(ticks("7 (a) R 1"), None, "cut short");
}

#[test]
fn ticks_become_milliseconds_at_the_kernels_rate() {
    assert!((cpu_ms(150, 100).unwrap() - 1500.0).abs() < 1e-9);
    assert!(cpu_ms(150, 0).is_none(), "no rate");
}
