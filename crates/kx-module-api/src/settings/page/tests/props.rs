//! Properties: a row parses exactly when it holds what its kind needs and nothing else, and a step lands on the nearest
//! step beyond that the check takes.

use super::*;
use proptest::prelude::*;
use std::collections::BTreeSet;

/// The kinds, as the file names them.
const KINDS: [&str; 8] = [
    "switch", "number", "choice", "chips", "toggles", "list", "button", "page",
];

/// Each optional field with a value it may hold; the style is the one only a switch takes.
const FIELDS: [(&str, &str); 11] = [
    ("steps", "[1, 2]"),
    ("step", "1"),
    ("step_key", "\"k\""),
    ("unit", "\"count\""),
    ("never", "false"),
    ("choices", "[1, 2]"),
    ("choices_from", "\"themes\""),
    ("keys", "[\"a\"]"),
    ("style", "\"chord\""),
    ("action", "\"backup\""),
    ("opens", "\"apps\""),
];

/// True when `kind` with exactly the `given` fields is a sound row, as the page file's rules say.
fn sound(kind: &str, given: &BTreeSet<&str>) -> bool {
    let only = |names: &[&str]| given.iter().all(|g| names.contains(g));
    let one_of = |names: &[&str]| names.iter().filter(|n| given.contains(*n)).count() == 1;
    match kind {
        "number" => {
            only(&["steps", "step", "step_key", "unit", "never"])
                && given.contains("unit")
                && one_of(&["steps", "step", "step_key"])
        }
        "choice" => only(&["choices", "choices_from"]) && one_of(&["choices", "choices_from"]),
        "chips" => only(&["choices", "unit"]) && given.contains("choices"),
        "toggles" => only(&["keys"]) && given.contains("keys"),
        "list" | "page" => only(&["opens"]) && given.contains("opens"),
        "button" => only(&["action"]) && given.contains("action"),
        _ => only(&["style"]),
    }
}

proptest! {
    #[test]
    fn a_row_parses_exactly_when_its_kind_has_what_it_needs_and_no_more(
        kind in 0..KINDS.len(),
        mask in 0u16..(1 << FIELDS.len()),
    ) {
        let kind = KINDS[kind];
        let chosen: Vec<&(&str, &str)> =
            FIELDS.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).map(|(_, f)| f).collect();
        let mut fields = format!("key = \"k\"\nkind = \"{kind}\"\nsection = \"look\"\norder = 1\n");
        for (name, value) in &chosen {
            fields.push_str(name);
            fields.push_str(" = ");
            fields.push_str(value);
            fields.push('\n');
        }
        let given: BTreeSet<&str> = chosen.iter().map(|(name, _)| *name).collect();
        prop_assert_eq!(page_of(&fields).is_ok(), sound(kind, &given), "{}", fields);
    }

    #[test]
    fn a_step_lands_on_the_nearest_step_beyond_that_the_check_takes(
        steps in prop::collection::btree_set(0i64..50, 1..8),
        refused in prop::collection::btree_set(0i64..50, 0..8),
        now in 0i64..50,
        up: bool,
    ) {
        let list: Vec<String> = steps.iter().map(ToString::to_string).collect();
        let row = row(&format!(
            "key = \"k\"\nkind = \"number\"\nsection = \"look\"\norder = 1\nunit = \"count\"\nsteps = [{}]",
            list.join(", ")
        ));
        let takes = |v: &Value| v.as_integer().is_some_and(|n| !refused.contains(&n));
        let beyond = steps.iter().copied().filter(|&s| if up { s > now } else { s < now });
        let mut taken = beyond.filter(|s| !refused.contains(s));
        let want = if up { taken.next() } else { taken.next_back() };
        let got = row.moved(&table(&format!("k = {now}")), up, takes);
        prop_assert_eq!(got, want.map(Value::Integer));
    }
}
