//! The Settings window's icons (design/settings-scene.js): the header's grip, Minimise and Close, the page's buttons,
//! notes and controls, each section's and act's icon, and the tray's Settings row.

use super::*;

#[test]
fn the_settings_window_and_its_tray_row_show_the_mock_ups_icons() {
    let i = parse(&text()).expect("icons load");
    let s = &i.settings;
    let header = [&s.grip, &s.minimise, &s.close].map(String::as_str);
    assert_eq!(header, ["grip-horizontal", "minus", "x"]);
    let page = [
        &s.back,
        &s.crumb,
        &s.applies,
        &s.previous,
        &s.next,
        &s.minus,
        &s.plus,
        &s.go,
    ];
    let page = page.map(String::as_str);
    let want = [
        "arrow-left",
        "chevron-right",
        "check",
        "chevron-left",
        "chevron-right",
        "minus",
        "plus",
    ];
    assert_eq!(page[..7], want, ".pbtn, .cr, .note, .pgb, .stp");
    assert_eq!(page[7], "chevron-right", ".go");
    assert_eq!(s.advanced, "sliders-horizontal", "Advanced's .pbtn");
    assert_eq!(s.click_only, "mouse-pointer-click", "a key's note");
    assert_eq!(s.chosen, "check", "the chosen card's .chk");
    assert_eq!(i.tray.settings, "settings-2", "the gear key's icon");
    assert!(i.names().contains(&"settings-2"));
}

#[test]
fn each_section_and_act_shows_the_mock_ups_icon() {
    let s = parse(&text()).expect("icons load").settings;
    let mock = [
        ("look", "palette"),
        ("sounds", "volume-2"),
        ("keyboard", "keyboard"),
        ("languages", "languages"),
        ("mouse", "mouse-pointer-click"),
        ("scroll", "mouse"),
        ("predict", "text-cursor-input"),
        ("clipboard", "clipboard-list"),
        ("quickfill", "key-round"),
        ("selection", "text-select"),
        ("voice", "mic"),
        ("snip", "scissors"),
        ("system", "blocks"),
    ];
    for (id, icon) in mock {
        assert_eq!(s.sections.get(id).map(String::as_str), Some(icon), "{id}");
    }
    assert_eq!(s.sections.len(), mock.len(), "one per section");
    let acts = [
        ("reset_size", "rotate-ccw"),
        ("backup", "arrow-up-right"),
        ("voice_panel", "arrow-up-right"),
        ("snip_panel", "arrow-up-right"),
        ("settings_folder", "folder-open"),
        ("quit", "power"),
        ("look_now", "search"),
        ("maker_page", "arrow-up-right"),
        ("website", "arrow-up-right"),
        ("problem_page", "arrow-up-right"),
        ("licences", "folder-open"),
    ];
    for (act, icon) in acts {
        assert_eq!(s.acts.get(act).map(String::as_str), Some(icon), "{act}");
    }
    assert_eq!(s.acts.len(), acts.len(), "one per act");
}

/// The mock-up's circle-check is not bundled, so the check stands in for the typed line's passing mark.
#[test]
fn the_lists_and_each_feature_show_the_mock_ups_icons() {
    let s = parse(&text()).expect("icons load").settings;
    let l = &s.lists;
    let lists = [&l.app, &l.ending, &l.ticked, &l.remove, &l.add, &l.cancel];
    let want = ["app-window", "at-sign", "check", "trash-2", "plus", "x"];
    assert_eq!(lists.map(String::as_str), want, ".tile, .ck, .rm, .abtn");
    let line = [&l.ok, &l.bad, &l.typed].map(String::as_str);
    let want = ["check", "circle-alert", "keyboard"];
    assert_eq!(line, want, ".chkline, .hintline");
    let status = [&l.waiting, &l.starting, &l.retry].map(String::as_str);
    let want = ["circle-alert", "loader-circle", "rotate-ccw"];
    assert_eq!(status, want, ".stat, .rst");
    let mock = [
        ("mouse", "mouse-pointer-click"),
        ("scroll", "mouse"),
        ("predict", "text-cursor-input"),
        ("clipboard", "clipboard-list"),
        ("vault", "key-round"),
        ("selection", "text-select"),
        ("voice", "mic"),
        ("snip", "scissors"),
        ("power", "power"),
        ("news", "refresh-cw"),
    ];
    for (id, icon) in mock {
        assert_eq!(s.features.get(id).map(String::as_str), Some(icon), "{id}");
    }
    assert_eq!(s.features.len(), mock.len(), "settings-data.js FEATURE_SW");
}

/// The About page has no mock-up: its rows' tiles take icons the app ships already.
#[test]
fn each_row_of_the_about_page_shows_an_icon_the_app_ships() {
    let i = parse(&text()).expect("icons load");
    let rows = [
        ("look", "refresh-cw"),
        ("maker", "user"),
        ("website", "globe"),
        ("problems", "circle-alert"),
        ("licence", "scale"),
        ("parts", "file-text"),
    ];
    let about = &i.settings.about;
    for (key, icon) in rows {
        assert_eq!(about.get(key).map(String::as_str), Some(icon), "{key}");
        assert!(i.names().contains(&icon), "{icon}");
    }
    assert_eq!(about.len(), rows.len(), "one per row under the card");
}

#[test]
fn a_bad_settings_name_is_refused_with_where_it_is_used() {
    let t = text();
    let from = "grip = \"grip-horizontal\"\nminimise";
    assert!(t.contains(from));
    let bad = t.replacen(from, "grip = \"Grip\"\nminimise", 1);
    let e = parse(&bad).expect_err("a capital");
    assert!(e.contains("settings.grip"), "{e}");
    let from = "look = \"palette\"";
    assert!(t.contains(from));
    let bad = t.replacen(from, "look = \"Palette\"", 1);
    assert!(
        parse(&bad)
            .expect_err("a capital")
            .contains("settings.sections.look")
    );
}
