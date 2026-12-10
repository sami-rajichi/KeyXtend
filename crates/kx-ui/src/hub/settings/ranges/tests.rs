use super::*;
use kx_module_api::page::Page;

/// A scroll-like pair (fast above slow, both 1 to 60), a size stepped by its step key, and a list of steps.
const PAGE: &str = r#"
[[rows]]
key = "slow"
kind = "number"
section = "scroll"
order = 10
unit = "count"
step = 1
tie = "fast"

[[rows]]
key = "fast"
kind = "number"
section = "scroll"
order = 20
unit = "count"
step = 1
tie = "slow"

[[rows]]
key = "size"
kind = "number"
section = "keyboard"
order = 30
unit = "factor_as_percent"
step_key = "size_step"

[[rows]]
key = "limit_s"
kind = "number"
section = "scroll"
order = 40
unit = "seconds_or_minutes"
steps = [0, 10, 30, 60]
never = true
"#;
const SPEED: std::ops::RangeInclusive<i64> = 1..=60;
const SIZE: std::ops::RangeInclusive<f64> = 0.8..=1.8;

fn page() -> Page {
    Page::parse(PAGE).unwrap()
}

fn row<'a>(page: &'a Page, key: &str) -> &'a Row {
    page.rows.iter().find(|r| r.key == key).unwrap()
}

fn values() -> Table {
    toml::from_str("slow = 3\nfast = 10\nsize = 1.0\nsize_step = 0.05\nlimit_s = 30").unwrap()
}

/// The owner's check over `values` with `changes` laid over: speeds in range with fast above slow, size in range.
fn check(changes: &Table) -> bool {
    let mut v = values();
    v.extend(changes.clone());
    let int = |k: &str| v.get(k).and_then(Value::as_integer).unwrap();
    let size = v.get("size").and_then(Value::as_float).unwrap();
    let (slow, fast) = (int("slow"), int("fast"));
    SPEED.contains(&slow) && SPEED.contains(&fast) && fast > slow && SIZE.contains(&size)
}

#[test]
fn a_tied_pair_reaches_past_the_other_rows_value() {
    let page = page();
    let (slow, fast) = (row(&page, "slow"), row(&page, "fast"));
    let got = reach(slow, Some(fast), &values(), &check);
    let want = Reach {
        low: Value::Integer(1),
        high: Value::Integer(59),
    };
    assert_eq!(got, Some(want), "slow rises to 59 once fast is at 60");
    let got = reach(fast, Some(slow), &values(), &check);
    let want = Reach {
        low: Value::Integer(2),
        high: Value::Integer(60),
    };
    assert_eq!(got, Some(want), "fast falls to 2 once slow is at 1");
}

#[test]
fn a_dimmed_end_inside_the_reach_is_the_ties_doing() {
    let page = page();
    let fast = row(&page, "fast");
    let mut at = values();
    at.insert("fast".into(), Value::Integer(4));
    let near = |changes: &Table| {
        let mut c = Table::from_iter([("fast".to_owned(), Value::Integer(4))]);
        c.extend(changes.clone());
        check(&c)
    };
    let ends = fast.ends(&at, |v| {
        near(&Table::from_iter([("fast".to_owned(), v.clone())]))
    });
    assert!(ends.low && !ends.high, "minus dims at slow + 1");
    let reach = reach(fast, Some(row(&page, "slow")), &at, &near).unwrap();
    assert_eq!(tied(ends, &Value::Integer(4), &reach), Some(false));
    let own = Ends {
        low: false,
        high: true,
    };
    let top = Value::Integer(60);
    assert_eq!(tied(own, &top, &reach), None, "60 is fast's own end");
}

#[test]
fn a_float_size_steps_by_its_step_key_within_its_check() {
    let page = page();
    let got = reach(row(&page, "size"), None, &values(), &check).unwrap();
    assert_eq!(got.low, Value::Float(0.8));
    assert_eq!(got.high, Value::Float(1.8));
}

#[test]
fn a_whole_number_where_the_default_is_a_float_reads_as_a_float() {
    let defaults = values();
    let written: Table = toml::from_str("size = 1\nslow = 3").unwrap();
    let read = typed(&written, &defaults);
    assert_eq!(read.get("size"), Some(&Value::Float(1.0)));
    assert_eq!(
        read.get("slow"),
        Some(&Value::Integer(3)),
        "an integer default stays whole"
    );
    let page = page();
    let size = row(&page, "size");
    let mut at = values();
    at.extend(read);
    let up = size.moved(&at, true, |_| true);
    assert_eq!(up, Some(Value::Float(1.05)));
}

#[test]
fn a_list_of_steps_reaches_its_first_and_last() {
    let page = page();
    let got = reach(row(&page, "limit_s"), None, &values(), &|_| true).unwrap();
    assert_eq!((got.low, got.high), (Value::Integer(0), Value::Integer(60)));
}

#[test]
fn a_walk_that_hits_its_cap_gives_no_reach() {
    let page = page();
    let got = reach(row(&page, "slow"), None, &values(), &|_| true);
    assert_eq!(got, None, "no check ends it, so its end is unknown");
}
