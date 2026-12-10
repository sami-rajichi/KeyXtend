use super::*;

/// An owner other than the ui; the debounce treats every owner alike.
const OTHER: ModuleId = ModuleId::new("other");
/// The ui, which owns `[ui]`.
const UI: ModuleId = crate::ID;
const QUIET: Duration = Duration::from_millis(400);

/// `ms` milliseconds after the start.
fn at(ms: u64) -> Mono {
    Mono::from_us(ms * 1000)
}

fn int(n: i64) -> Value {
    Value::Integer(n)
}

#[test]
fn a_burst_on_one_owner_is_one_write_after_its_quiet() {
    let mut p = Pending::default();
    for (ms, n) in [(0, 4), (100, 5), (200, 6)] {
        p.put(OTHER, "slow".into(), int(n), at(ms));
    }
    assert!(p.take(at(500), QUIET, false).is_empty(), "300 ms of quiet");
    assert_eq!(p.wait(at(500), QUIET), Some(Duration::from_millis(100)));
    let due = p.take(at(600), QUIET, false);
    assert_eq!(due, [(OTHER, Table::from_iter([("slow".into(), int(6))]))]);
    assert_eq!(p.wait(at(600), QUIET), None, "nothing waits after it");
}

#[test]
fn each_owner_keeps_its_own_quiet_and_close_takes_them_all() {
    let mut p = Pending::default();
    p.put(OTHER, "slow".into(), int(4), at(0));
    p.put(UI, "tips".into(), Value::Boolean(false), at(300));
    let due = p.take(at(450), QUIET, false);
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].0, OTHER);
    p.put(OTHER, "fast".into(), int(9), at(460));
    let all = p.take(at(470), QUIET, true);
    let owners: Vec<ModuleId> = all.iter().map(|(o, _)| *o).collect();
    assert_eq!(owners, [UI, OTHER], "every owner, oldest first");
}

#[test]
fn a_sent_write_shows_until_the_app_drains_it_and_waiting_changes_show_over_it() {
    let mut p = Pending::default();
    p.sent(OTHER, Table::from_iter([("slow".into(), int(4))]));
    p.put(OTHER, "fast".into(), int(9), at(0));
    let over = p.over(OTHER);
    assert_eq!(over.get("slow"), Some(&int(4)));
    assert_eq!(over.get("fast"), Some(&int(9)));
    assert!(p.over(UI).is_empty());
    let back = p.drained(OTHER);
    assert_eq!(
        back.and_then(|v| v.get("slow").cloned()),
        Some(int(4)),
        "it gives the write back"
    );
    assert_eq!(p.drained(OTHER), None, "each write drains once");
    assert_eq!(
        p.over(OTHER).get("slow"),
        None,
        "the saved value shows again"
    );
}

#[test]
fn a_later_change_of_the_same_key_wins() {
    let mut p = Pending::default();
    p.sent(OTHER, Table::from_iter([("slow".into(), int(4))]));
    p.put(OTHER, "slow".into(), int(7), at(0));
    assert_eq!(p.over(OTHER).get("slow"), Some(&int(7)));
}
