//! What the screen shows of the parts that have no ids: each is picked by its kind and its place among all of that kind in a
//! window. A run picks from what UI Automation reads there, the rehearsal from what the measured view holds, both by this.

use kx_module_api::ports::{Point, Rect};

use crate::ftl;
use crate::shots::area;
use crate::shots::table::{Side, Spot};

/// Where a part is and what it is called.
pub type Read = (Rect, String);

/// What the answer is called that turns a question down or closes a notice, by its text's key.
const LATER: [&str; 4] = ["button.later", "button.no", "button.no-more", "button.ok"];

/// Sorts `all` line by line, each from the left.
pub fn sorted(mut all: Vec<Read>) -> Vec<Read> {
    all.sort_by_key(|(r, _)| (r.y, r.x));
    all
}

/// The names of `LATER` in every language.
fn laters() -> Option<Vec<String>> {
    let each = LATER.iter().map(|key| ftl::every(key).ok());
    Some(each.collect::<Option<Vec<_>>>()?.concat())
}

/// The answers of the banner among `all` its buttons as one, or the one that turns it down, as `spot` asks; its name when it
/// is a single one. None while no button turns it down.
pub fn answer(all: Vec<Read>, spot: &Spot) -> Option<Read> {
    let later = laters()?;
    let named = all.into_iter();
    let (down, others): (Vec<_>, Vec<_>) = named.partition(|(_, name)| later.contains(name));
    if *spot == Spot::Later {
        return down.into_iter().next();
    }
    let name = match &others[..] {
        [(_, name)] => name.clone(),
        _ => String::new(),
    };
    let around = others.into_iter().map(|(at, _)| at).reduce(area::union)?;
    (!down.is_empty()).then_some((around, name))
}

/// The button of `all` next to the `pager` of Settings on this `side` of it; without one, where one page is all, the first
/// or the last on the lowest line at the right of `list`.
pub fn foot(
    pager: [Option<Rect>; 2],
    list: Option<Rect>,
    mut all: Vec<Read>,
    side: Side,
) -> Option<Read> {
    all.sort_by_key(|(r, _)| r.x);
    let across = |a: Rect, b: Rect| {
        let y = b.y + b.h / 2;
        area::over(a, Point { x: a.x, y })
    };
    if let [Some(previous), Some(next)] = pager {
        all.retain(|(r, _)| across(previous, *r));
        return match side {
            Side::Left => all.into_iter().rfind(|(r, _)| r.x < previous.x),
            Side::Right => all.into_iter().find(|(r, _)| r.x > next.x),
        };
    }
    let list = list?;
    all.retain(|(r, _)| r.x > list.x + list.w);
    let (low, _) = all.iter().max_by_key(|(r, _)| r.y + r.h / 2)?.clone();
    let mut line = all.into_iter().filter(|(r, _)| across(low, *r));
    match side {
        Side::Left => line.next(),
        Side::Right => line.next_back(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(name: &str, x: i32, y: i32) -> Read {
        (area::rect(x, y, 50, 40), name.to_string())
    }

    #[test]
    fn the_foots_buttons_stand_beside_the_pager_or_alone_on_the_lowest_line() {
        let list = area::rect(10, 40, 200, 36);
        let all = || {
            vec![
                read("Add", 600, 502),
                read("Remove", 240, 100),
                read("Cancel", 240, 500),
                read("Next", 500, 500),
                read("Before", 400, 500),
                read("System", 10, 500),
            ]
        };
        let name = |pager, side| foot(pager, Some(list), all(), side).map(|(_, name)| name);
        let pager = [400, 500].map(|x| Some(area::rect(x, 500, 50, 40)));
        assert_eq!(name(pager, Side::Left).as_deref(), Some("Cancel"));
        assert_eq!(name(pager, Side::Right).as_deref(), Some("Add"));
        assert_eq!(name([None; 2], Side::Left).as_deref(), Some("Cancel"));
        assert_eq!(name([None; 2], Side::Right).as_deref(), Some("Add"));
        assert_eq!(foot([None; 2], None, all(), Side::Left), None);
        assert_eq!(foot([None; 2], Some(list), Vec::new(), Side::Left), None);
    }

    #[test]
    fn a_banners_only_answer_has_its_name_and_several_have_none() {
        let yes_no = vec![read("Yes", 100, 10), read("No", 160, 10)];
        let pick = |all: &[Read], spot| answer(all.to_vec(), &spot);
        assert_eq!(pick(&yes_no, Spot::Answers), Some(read("Yes", 100, 10)));
        assert_eq!(pick(&yes_no, Spot::Later), Some(read("No", 160, 10)));
        let three = [yes_no, vec![read("French", 40, 10)]].concat();
        let around = (area::rect(40, 10, 110, 40), String::new());
        assert_eq!(pick(&three, Spot::Answers), Some(around));
        assert_eq!(pick(&[read("Yes", 100, 10)], Spot::Answers), None);
    }

    #[test]
    fn the_answer_that_turns_a_question_down_has_a_name_in_every_language() {
        let names = laters().expect("in every language");
        assert!(names.len() == 3 * LATER.len() && names.iter().all(|n| !n.is_empty()));
    }

    #[test]
    fn things_are_counted_line_by_line_and_each_from_the_left() {
        let all = vec![read("c", 10, 50), read("b", 90, 10), read("a", 10, 10)];
        let names: String = sorted(all).into_iter().map(|(_, name)| name).collect();
        assert_eq!(names, "abc");
    }
}
