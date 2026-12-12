//! Tests of the worker's dedicated card memory from Windows' `GPU Process Memory` counters: which instances are the
//! worker's, their sum, and real reads that never fail without saying why.

use super::super::vram::{Instance, dedicated_mb, instances, of_pid};

/// A counter instance as Windows names it: the pid, then the adapter and its part.
fn instance(pid: u32, phys: u8, bytes: i64) -> Instance {
    let name = format!("pid_{pid}_luid_0x00000000_0x0000C9F2_phys_{phys}");
    (name, bytes)
}

#[test]
fn every_instance_that_names_the_pid_is_summed_and_other_pids_are_left_out() {
    let list = [
        instance(4_120, 0, 700),
        instance(9_000, 0, 5_000),
        instance(4_120, 1, 300),
    ];
    assert_eq!(of_pid(&list, 4_120), Some(1_000));
    assert_eq!(of_pid(&list, 9_000), Some(5_000));
}

#[test]
fn a_pid_that_starts_another_ones_digits_is_not_matched() {
    let list = [instance(41_200, 0, 700), instance(412, 0, 64)];
    assert_eq!(of_pid(&list, 4_120), None, "4120 is neither 41200 nor 412");
    assert_eq!(of_pid(&list, 41), None);
    assert_eq!(of_pid(&list, 412), Some(64));
}

#[test]
fn no_instance_of_the_pid_is_none_and_a_name_of_another_shape_never_matches() {
    let list = [
        ("_Total".to_owned(), 9_999),
        ("pid_x_luid".to_owned(), 1),
        ("luid_4120".to_owned(), 2),
    ];
    assert_eq!(of_pid(&list, 4_120), None);
    assert_eq!(of_pid(&[], 4_120), None);
}

#[test]
fn a_used_instance_counts_its_bytes_and_a_negative_one_counts_none() {
    assert_eq!(of_pid(&[instance(7, 0, 0)], 7), Some(0), "used, but empty");
    assert_eq!(of_pid(&[instance(7, 0, -5), instance(7, 1, 3)], 7), Some(3));
}

#[test]
fn a_real_read_gives_a_figure_or_names_the_counters() {
    // A PC without card counters, as a build machine may be, or a process with no instance, gets a named error.
    if let Err(e) = dedicated_mb(std::process::id()) {
        assert!(e.contains("GPU Process Memory"), "{e}");
    }
}

#[test]
fn a_real_list_names_each_instance_by_its_pid_with_its_bytes_or_names_the_counters() {
    // A PC with card counters lists every process that holds card memory; a build machine may have none.
    match instances() {
        Ok(list) => {
            for (name, bytes) in &list {
                let pid = name.split('_').nth(1).and_then(|p| p.parse::<u32>().ok());
                assert!(pid.is_some_and(|p| of_pid(&list, p).is_some()), "{name}");
                assert!(*bytes >= 0, "{name}: {bytes}");
            }
        }
        Err(e) => assert!(e.contains("GPU Process Memory"), "{e}"),
    }
}
