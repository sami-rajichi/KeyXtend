//! The legend and the target: each strip shows the legend its settings give and carries the language chosen; a new
//! choice reaches the next strip, never the live one.

use super::*;

/// The legend of a view that shows a strip; it fails the test otherwise.
fn legend_of(view: Option<&ChipsView>) -> Legend {
    match view {
        Some(&ChipsView::Shown { legend, .. }) => legend,
        other => panic!("no strip: {other:?}"),
    }
}

/// The target a view carries; it fails the test when it shows no strip.
fn to_of(view: Option<ChipsView>) -> Option<String> {
    match view {
        Some(ChipsView::Shown { to, .. }) => to,
        other => panic!("no strip: {other:?}"),
    }
}

#[test]
fn a_strip_shows_the_legend_its_settings_give() {
    for want in Legend::ALL {
        let mut rig = Rig::with(StripConfig {
            look: want,
            ..cfg()
        });
        let shown = rig.step(look(sel(1, SelKind::Editable, 40)));
        assert_eq!(legend_of(shown.as_ref()), want);
        let caret = rig.step(click(caret(2, 50)));
        assert_eq!(legend_of(caret.as_ref()), want, "the caret's Paste too");
    }
}

#[test]
fn a_new_target_reaches_the_next_strip_and_leaves_the_live_one_as_it_is() {
    let mut rig = Rig::with(StripConfig {
        to: Some("fr".into()),
        ..cfg()
    });
    let first = rig.step(look(sel(1, SelKind::Editable, 40)));
    assert_eq!(to_of(first).as_deref(), Some("fr"));
    rig.strip.retarget("ar");
    assert_eq!(
        rig.step(look(sel(1, SelKind::Editable, 40))),
        None,
        "no new round"
    );
    assert_eq!(to_of(Some(rig.strip.view())).as_deref(), Some("fr"));
    let next = rig.step(look(sel(2, SelKind::Editable, 40)));
    assert_eq!(to_of(next).as_deref(), Some("ar"));
}
