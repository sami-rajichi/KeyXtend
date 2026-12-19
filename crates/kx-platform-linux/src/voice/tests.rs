//! The voice table reads; the real cores count each core once from the kernel's topology; the memory reads from
//! `meminfo` in MB, and none without both values in its unit.

use super::*;
use kx_test_support::tempdir::TempDir;

#[cfg(target_os = "linux")]
mod disk;

/// A `meminfo` with all of 8 GB, 5 GB of it free.
const MEMINFO: &str =
    "MemTotal:        8388608 kB\nMemFree:          524288 kB\nMemAvailable:    5242880 kB\n";

fn table() -> &'static Table {
    TABLE.as_ref().expect("voice.toml reads")
}

#[test]
fn the_shipped_table_reads_and_guards_a_models_folder_for_its_owner_alone() {
    assert_eq!(table().models.mode & 0o077, 0, "no one else's rights");
    assert!(!table().models.hidden.is_empty());
}

#[test]
fn two_threads_of_one_core_count_once_and_an_untold_processor_is_left_out() {
    let dir = TempDir::new("kx-cores").unwrap();
    let c = &table().cores;
    let cpu = |name: &str, place: Option<(&str, &str)>| {
        let at = dir.path().join(name);
        std::fs::create_dir_all(at.join(&c.package).parent().unwrap()).unwrap();
        if let Some((package, core)) = place {
            std::fs::write(at.join(&c.package), format!("{package}\n")).unwrap();
            std::fs::write(at.join(&c.core), format!("{core}\n")).unwrap();
        }
    };
    cpu("cpu0", Some(("0", "0")));
    cpu("cpu1", Some(("0", "1")));
    cpu("cpu2", Some(("0", "0")));
    cpu("cpu3", None);
    cpu("cpufreq", Some(("9", "9")));
    let found = pairs(dir.path(), c);
    assert_eq!(found.len(), 3, "{found:?}");
    assert_eq!(real_cores(&found), 2);
    assert!(pairs(&dir.path().join("gone"), c).is_empty());
}

#[test]
fn the_memory_reads_in_mb_and_none_without_both_values_in_its_unit() {
    let m = &table().memory;
    let want = Memory {
        total_mb: 8192,
        free_mb: 5120,
    };
    assert_eq!(memory(m, MEMINFO), Some(want));
    assert_eq!(memory(m, "MemTotal: 8388608 kB\n"), None);
    assert_eq!(memory(m, &MEMINFO.replace(" kB", " MB")), None);
    assert_eq!(memory(m, ""), None);
}

#[test]
fn the_hardware_tells_a_core_or_more_and_no_card() {
    let hw = LinuxHardware::new();
    assert!(hw.cores() >= 1);
    assert_eq!(hw.driver("any card"), None);
}
