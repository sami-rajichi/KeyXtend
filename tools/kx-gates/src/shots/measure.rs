//! Compares a box as it was measured on the running keyboard with the one that the board and the theme give.

use kx_module_api::ports::Rect;
use serde_json::{Value, json};

use super::area;
use super::shelf::mark;

/// What was measured, `got`, beside its place by the numbers, `want`: true only when both are there and each side lies
/// within `off_by` pixels, so what was not measured is no pass.
pub fn told(got: Option<Rect>, want: Option<Rect>, off_by: i32) -> Value {
    let both = got.zip(want);
    json!({
        "got": got.map(mark), "want": want.map(mark),
        "true": both.is_some_and(|(got, want)| area::close(got, want, off_by)),
    })
}

/// `told` for the badge once it holds its word: the app sets that word, so it may be wider than `want`, its box without
/// one, and must be.
pub fn worded(got: Option<Rect>, want: Option<Rect>, off_by: i32) -> Value {
    let wide = |(got, want): (Rect, Rect)| Rect {
        w: got.w.max(want.w + want.h),
        ..want
    };
    told(got, got.zip(want).map(wide).or(want), off_by)
}

/// What was measured, `got`, beside the least it may be.
pub fn least(got: Option<f64>, want: f64) -> Value {
    json!({ "got": got, "want": want, "true": got.is_some_and(|got| got >= want) })
}

/// What was seen, `got`, beside what must be, both by name.
pub fn same<T: PartialEq + std::fmt::Debug>(got: Option<&T>, want: &T) -> Value {
    let named = |v: &T| format!("{v:?}");
    json!({ "got": got.map(named), "want": named(want), "true": got == Some(want) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_is_true_only_with_each_side_in_its_place() {
        let want = area::rect(40, 40, 76, 76);
        let is = |got| told(got, Some(want), 2)["true"] == json!(true);
        for by in [0, 2, -2] {
            assert!(is(Some(area::moved(want, by, by))), "{by}");
        }
        for by in [3, -3] {
            assert!(!is(Some(area::moved(want, by, 0))) && !is(Some(area::moved(want, 0, by))));
            assert!(!is(Some(area::grown(want, by))), "{by}: too large or small");
        }
        assert!(
            !is(Some(area::rect(60, 60, 38, 38))),
            "half as large, inside it"
        );
    }

    #[test]
    fn a_badge_with_its_word_may_be_wider_and_lies_in_its_place_all_the_same() {
        let icon = area::rect(40, 40, 54, 38);
        let is = |got: Rect| worded(Some(got), Some(icon), 2)["true"] == json!(true);
        assert!(is(area::rect(40, 40, 120, 38)));
        assert!(!is(icon), "its word is missing");
        assert!(!is(area::rect(44, 40, 120, 38)) && !is(area::rect(40, 40, 120, 30)));
        assert_eq!(worded(None, Some(icon), 2)["true"], json!(false));
    }

    #[test]
    fn a_number_must_reach_its_least_and_a_name_must_be_the_one_asked_for() {
        assert_eq!(least(Some(4.5), 4.5)["true"], json!(true));
        assert_eq!(least(Some(4.4), 4.5)["true"], json!(false));
        assert_eq!(least(None, 4.5)["true"], json!(false));
        assert_eq!(same(Some(&"a"), &"a")["true"], json!(true));
        assert_eq!(same(Some(&"b"), &"a")["true"], json!(false));
        assert_eq!(same(None, &"a")["true"], json!(false));
    }

    #[test]
    fn what_was_not_measured_is_not_true() {
        let want = Some(area::rect(1, 2, 3, 4));
        assert_eq!(told(None, want, 2)["true"], json!(false));
        assert_eq!(told(None, want, 2)["got"], Value::Null);
        assert_eq!(
            told(want, None, 2)["true"],
            json!(false),
            "nor without a number"
        );
    }
}
