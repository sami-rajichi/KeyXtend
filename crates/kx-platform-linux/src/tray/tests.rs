use super::*;

fn table() -> &'static Table {
    TABLE.as_ref().expect("the shipped tray table reads")
}

/// A 2 by 1 picture: opaque red, then half-see-through blue.
fn picture() -> TrayImage {
    TrayImage::new(2, 1, vec![255, 0, 0, 255, 0, 0, 255, 128]).unwrap()
}

fn shown() -> Shown {
    Shown::new(&picture(), "لوحة المفاتيح KeyXtend").unwrap()
}

#[test]
fn the_shipped_table_reads_with_a_picture_size_and_a_wait() {
    let t = table();
    assert!(t.icon_px > 0);
    assert!(t.wait().as_millis() > 0);
    assert_ne!(t.codes.lost, t.codes.picture);
}

#[test]
fn every_click_method_takes_a_point() {
    let clicks: Vec<_> = table().item.methods.iter().filter(|m| m.click).collect();
    assert!(!clicks.is_empty());
    for m in clicks {
        assert_eq!(m.args, ["i", "i"], "{}", m.name);
    }
}

#[test]
fn a_picture_turns_to_argb_in_network_order() {
    let pixmap = Pixmap::new(&picture()).unwrap();
    assert_eq!((pixmap.width, pixmap.height), (2, 1));
    assert_eq!(pixmap.argb, [255, 255, 0, 0, 128, 0, 0, 255]);
}

#[test]
fn the_properties_show_the_picture_and_the_tip_and_no_menu_of_the_item() {
    let t = table();
    let shown = shown();
    let all = props(t, &shown);
    let get = |name: &str| all.iter().find(|(n, _)| *n == name).map(|(_, v)| v.clone());
    let p = &t.props;
    assert_eq!(get(&p.id), Some(Value::Text(t.item.id.clone())));
    assert_eq!(get(&p.title), Some(Value::Text(shown.tip.clone())));
    assert_eq!(get(&p.tool_tip), Some(Value::Tip(shown.tip.clone())));
    assert_eq!(
        get(&p.icon_pixmap),
        Some(Value::Pixmaps(vec![shown.pixmap.clone()]))
    );
    assert_eq!(
        get(&p.icon_name),
        Some(Value::Text(String::new())),
        "the picture alone"
    );
    assert_eq!(
        get(&p.item_is_menu),
        Some(Value::Flag(false)),
        "a click activates"
    );
    assert_eq!(get(&p.menu), Some(Value::Path(t.item.menu.clone())));
    assert_eq!(all.len(), 9, "every property once");
}

#[test]
fn clicks_open_the_menu_and_other_methods_do_nothing() {
    let t = table();
    let (path, item) = (t.item.path.as_str(), Some(t.item.interface.as_str()));
    assert_eq!(heard(t, path, item, "Activate"), Heard::Click);
    assert_eq!(heard(t, path, item, "ContextMenu"), Heard::Click);
    assert_eq!(heard(t, path, item, "SecondaryActivate"), Heard::Quiet);
    assert_eq!(heard(t, path, item, "Scroll"), Heard::Quiet);
    assert_eq!(
        heard(t, path, None, "Activate"),
        Heard::Click,
        "no interface named"
    );
    assert_eq!(heard(t, path, item, "Explode"), Heard::Unknown);
}

#[test]
fn the_standard_interfaces_are_answered_at_the_item_alone() {
    let t = table();
    let s = &t.std;
    let path = t.item.path.as_str();
    let props = Some(s.properties.as_str());
    assert_eq!(heard(t, path, props, &s.get), Heard::Get);
    assert_eq!(heard(t, path, props, &s.get_all), Heard::GetAll);
    assert_eq!(
        heard(t, path, Some(&s.introspectable), &s.introspect),
        Heard::Introspect
    );
    assert_eq!(
        heard(t, &t.item.menu, props, &s.get_all),
        Heard::Unknown,
        "no menu answers"
    );
    assert_eq!(
        heard(t, &t.item.menu, Some(&s.peer), &s.ping),
        Heard::Ping,
        "a ping anywhere"
    );
    assert_eq!(
        heard(t, path, Some("org.example.Other"), "Activate"),
        Heard::Unknown
    );
}

#[test]
fn the_description_lists_the_methods_signals_and_properties() {
    let t = table();
    let typed = [("Id", "s".to_owned()), ("IconPixmap", "a(iiay)".to_owned())];
    let xml = intro(t, &typed);
    assert!(
        xml.starts_with("<node><interface name=\"org.kde.StatusNotifierItem\">"),
        "{xml}"
    );
    assert!(xml.contains("<method name=\"Activate\"><arg type=\"i\" direction=\"in\"/><arg type=\"i\" direction=\"in\"/></method>"));
    assert!(
        xml.contains("<arg type=\"s\" direction=\"in\"/>"),
        "Scroll's orientation"
    );
    assert!(xml.contains("<signal name=\"NewIcon\"/>"));
    assert!(xml.contains("<property name=\"IconPixmap\" type=\"a(iiay)\" access=\"read\"/>"));
    assert!(xml.contains("<property name=\"Id\" type=\"s\" access=\"read\"/>"));
    assert!(xml.ends_with("</interface></node>"));
}

#[test]
fn only_a_watcher_with_a_new_owner_asks_to_register_again() {
    let t = table();
    assert!(t.rewatched(&t.watcher.bus, ":1.42"));
    assert!(!t.rewatched(&t.watcher.bus, ""), "the watcher left");
    assert!(!t.rewatched("org.example.Other", ":1.42"));
}
