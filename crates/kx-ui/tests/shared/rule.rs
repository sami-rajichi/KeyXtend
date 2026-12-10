//! The checks the test desks lay over a change, shared by the hub's tests and the Settings fixtures: every number kept
//! near its default, so a walk ends soon, and the scroll module's tie of its two speeds.

use kx_module_api::ModuleId;
use kx_module_api::ports::OwnerSection;
use toml::{Table, Value};

/// Checks an owner's values with a change laid over them, as its validator would.
pub type Rule = Box<dyn Fn(ModuleId, &Table) -> bool + Send + Sync>;

/// The tests' own limits for the scroll speeds, narrower than the module's so a walk ends soon.
const SLOW: std::ops::RangeInclusive<i64> = 1..=20;
const FAST: std::ops::RangeInclusive<i64> = 2..=40;

/// A rule that keeps each number between 0 and four times its default, at least 10, so a walk ends soon; `[ui]` is
/// checked by its own validator too.
pub fn sane(owners: &[OwnerSection]) -> Rule {
    let defaults: Vec<(ModuleId, Table)> = owners
        .iter()
        .map(|o| (o.owner, o.defaults.clone()))
        .collect();
    Box::new(move |owner, values| {
        let Some((_, d)) = defaults.iter().find(|(o, _)| *o == owner) else {
            return false;
        };
        let ui = owner != kx_ui::ID || (kx_ui::SPEC.validate)(values).is_ok();
        ui && values.iter().all(|(k, v)| within(v, d.get(k)))
    })
}

/// A rule like the scroll module's: slow 1 to 20, fast 2 to 40, slow below fast; other owners as `others`.
pub fn scroll(others: Rule) -> Rule {
    Box::new(move |owner: ModuleId, values: &Table| {
        if owner.as_str() != "scroll" {
            return others(owner, values);
        }
        let n = |k: &str| {
            values
                .get(k)
                .and_then(Value::as_integer)
                .unwrap_or_default()
        };
        SLOW.contains(&n("slow")) && FAST.contains(&n("fast")) && n("slow") < n("fast")
    })
}

/// True when `value` is no number, or one between 0 and four times `default`, at least 10.
fn within(value: &Value, default: Option<&Value>) -> bool {
    let num = |v: &Value| {
        v.as_float().or_else(|| {
            v.as_integer()
                .and_then(|i| i32::try_from(i).ok())
                .map(f64::from)
        })
    };
    let (Some(x), Some(d)) = (num(value), default.and_then(num)) else {
        return true;
    };
    (0.0..=(d * 4.0).max(10.0)).contains(&x)
}

/// A rule like the predict module's endings: at most `most`, each like name.com; other owners as `others`.
pub fn endings(others: Rule, most: usize) -> Rule {
    Box::new(move |owner: ModuleId, values: &Table| {
        if owner.as_str() != ENDINGS.0 {
            return others(owner, values);
        }
        let list = values.get(ENDINGS.1).and_then(Value::as_array);
        let named = |v: &Value| {
            v.as_str()
                .and_then(|t| t.split_once('.'))
                .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty())
        };
        list.is_none_or(|l| l.len() <= most && l.iter().all(named)) && others(owner, values)
    })
}

/// The owner and key of the email endings.
pub const ENDINGS: (&str, &str) = ("predict", "domains");
