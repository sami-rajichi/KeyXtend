//! The apps open now (edge 11): asked off the UI thread at the settings' count and waits and the token's size, each
//! time the window comes back on the list or its Add view, so an app closed since a tick is still added by its id. An
//! answer for a view since left, or out when the window closed, is dropped.

use super::apps::{KEY, OWNER, app, apps, each, found, list, screen};
use super::{SetRig, en, id, one, quiet};
use kx_module_api::ports::{BASE_DPI, physical};
use kx_platform::ui::AppsAsk;
use kx_ui::settings_acts as acts;
use kx_ui::{Request, UiSettings};
use serde_json::{Value as Json, json};
use std::time::Duration;

/// The fetch's thread, as the hub names it.
const THREAD: &str = "kx-apps";

/// The window asking for at most `n` open apps from now on, waiting `waits` ms for one icon and for the list's.
fn most_waiting(rig: &mut SetRig, n: u16, waits: (u32, u32)) {
    let mut settings = UiSettings::from_defaults().unwrap();
    settings.open_apps = n;
    (settings.app_icon_wait_ms, settings.app_list_wait_ms) = waits;
    let handle = rig.host.handle();
    rig.rig.hub.attach(settings, rig.face.clone(), handle);
}

/// The window asking for at most `n` open apps from now on, at the default waits.
fn most(rig: &mut SetRig, n: u16) {
    let s = UiSettings::from_defaults().unwrap();
    most_waiting(rig, n, (s.app_icon_wait_ms, s.app_list_wait_ms));
}

#[test]
fn the_open_apps_are_asked_off_the_ui_thread_at_the_settings_count_waits_and_the_tokens_size() {
    let mut rig = apps(&[], vec![app("a.exe", false), app("b.exe", false)]);
    found(&rig);
    let (icon_ms, list_ms) = (70, 700);
    most_waiting(&mut rig, 1, (icon_ms, list_ms));
    rig.rig
        .screens
        .set_areas(vec![screen(BASE_DPI), screen(BASE_DPI * 3 / 2)]);
    assert!(rig.act(acts::ADD, "", "", 0));
    assert_eq!(
        each(&found(&rig), "id"),
        [json!("a.exe")],
        "at most the setting's count"
    );
    let shape = kx_theme::Themes::shipped().unwrap().shape;
    let px = shape.settings.lists.tile_px[3];
    let scaled = physical(f64::from(px), BASE_DPI * 3 / 2);
    let want = AppsAsk {
        most: 1,
        icon_px: u32::try_from(scaled).unwrap(),
        icon_wait: Duration::from_millis(icon_ms.into()),
        list_wait: Duration::from_millis(list_ms.into()),
    };
    assert_eq!(rig.apps().asks().last(), Some(&want), "the largest scale");
    let threads = rig.apps().threads();
    assert!(
        threads.iter().all(|t| t.as_deref() == Some(THREAD)),
        "{threads:?}"
    );
}

#[test]
fn while_the_open_apps_load_the_add_view_shows_its_line_alone_and_none_open_says_so() {
    let rig = apps(&[], Vec::new());
    found(&rig);
    rig.apps().hold();
    assert!(rig.act(acts::ADD, "", "", 0));
    let v = rig.view()["apps"].clone();
    assert_eq!((&v["loading"], &v["empty"]), (&json!(true), &Json::Null));
    assert_eq!(v["line"], en().text("set-lists.apps-pick"));
    assert!(each(&v, "name").is_empty(), "no rows, no spinner");
    rig.apps().release();
    assert_eq!(found(&rig)["empty"], en().text("set-lists.apps-closed"));
    assert!(rig.act(acts::BACK, "", "", 0));
    assert_eq!(rig.view()["sub"]["id"], "apps", "Back goes to the list");
    assert!(rig.act(acts::BACK, "", "", 0));
    assert_eq!(rig.view()["sub"], Json::Null);
}

#[test]
fn add_n_adds_in_tick_order_skips_listed_ids_and_an_app_closed_since() {
    let open = ["a.exe", "b.exe", "c.exe"].map(|i| app(i, false)).to_vec();
    let rig = apps(&["x.exe"], open);
    assert!(rig.act(acts::ADD, "", "", 0));
    found(&rig);
    for tick in ["c.exe", "a.exe", "b.exe"] {
        assert!(rig.act(acts::APP, "", tick, 0), "{tick}");
    }
    rig.apps().set(vec![app("b.exe", false)]);
    rig.rig.hub.settings_close();
    rig.rig.hub.settings_open();
    let now = each(&found(&rig), "id");
    assert_eq!(now, [json!("b.exe")], "asked again: a.exe and c.exe closed");
    rig.desk.set(id(OWNER), KEY, list(&["x.exe", "B.EXE"]));
    assert!(rig.act(acts::ADD, "", "", 0));
    let v = rig.view()["apps"].clone();
    assert_eq!(v["adding"], false, "back to the list");
    let want = ["x.exe", "B.EXE", "c.exe", "a.exe"];
    assert_eq!(each(&v, "name"), want.map(Json::from), "edge 11");
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
    let values = one(KEY, list(&want));
    let sent = Request::SetValues {
        owner: id(OWNER),
        values,
    };
    assert_eq!(rig.sent(), [sent]);
}

#[test]
fn a_window_opened_again_asks_again_and_drops_an_answer_out_at_close() {
    let mut rig = apps(&[], vec![app("a.exe", false), app("b.exe", false)]);
    found(&rig);
    rig.apps().hold();
    assert!(rig.act(acts::ADD, "", "", 0));
    rig.rig.hub.settings_close();
    most(&mut rig, 1);
    rig.apps().release();
    rig.rig.hub.settings_open();
    let ids = each(&found(&rig), "id");
    assert_eq!(ids, [json!("a.exe")], "the new answer alone");
    let again = rig.apps().asks().iter().any(|a| a.most == 1);
    assert!(again, "asked again, at the new count");
}

#[test]
fn an_answer_for_a_view_since_left_is_dropped() {
    let both = vec![app("a.exe", true), app("b.exe", true)];
    let mut rig = apps(&["a.exe", "b.exe"], both);
    found(&rig);
    rig.apps().hold();
    assert!(rig.act(acts::ADD, "", "", 0));
    most(&mut rig, 1);
    assert!(rig.act(acts::BACK, "", "", 0), "the list asks again");
    rig.apps().release();
    let icons = each(&found(&rig), "icon");
    let only_first = icons[0].is_string() && icons[1].is_null();
    assert!(only_first, "the list's own answer, for one: {icons:?}");
}
