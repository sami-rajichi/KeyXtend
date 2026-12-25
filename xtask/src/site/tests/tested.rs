//! The test page: the page itself, with its tests after its own script.

use super::*;

const TEST: &str = "same(a, 1);\n";

#[test]
fn the_tests_stand_after_the_pages_script_in_the_test_page_alone() {
    let mut kit = Kit::new();
    kit.put("site/tests/10-a.js", TEST);
    let page = kit.make().unwrap();
    assert!(!page.contains(TEST), "{page}");
    kit.tests = true;
    let tested = kit.make().unwrap();
    let both = format!("<script>let a = 1;\n</script>\n<script>{TEST}</script>\n</body>");
    assert!(tested.contains(&both), "{tested}");
    let named = |page: &str| {
        let rules = page.split_once("script-src ").unwrap().1;
        rules.split_once(';').unwrap().0.split(' ').count()
    };
    assert_eq!((named(&page), named(&tested)), (1, 2));
}

#[test]
fn a_test_is_held_to_what_a_script_may_hold() {
    let kit = Kit::new();
    kit.put("site/tests/10-a.js", "fetch(a);\n");
    kit.refused("tests/10-a.js", "fetch may not stand in a script");
}
