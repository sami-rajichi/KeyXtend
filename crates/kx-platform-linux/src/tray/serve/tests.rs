use super::super::TABLE;
use super::*;
use kx_platform::ui::TrayImage;

#[test]
fn each_property_is_described_by_its_value_s_own_bus_type() {
    let t = TABLE.as_ref().unwrap();
    let image = TrayImage::new(1, 1, vec![1, 2, 3, 255]).unwrap();
    let shown = Shown::new(&image, "لوحة المفاتيح").unwrap();
    let typed = typed(props(t, &shown));
    let kind = |name: &str| {
        typed
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, k)| k.clone())
    };
    // The types the StatusNotifierItem draft gives each property.
    let p = &t.props;
    assert_eq!(kind(&p.id).as_deref(), Some("s"));
    assert_eq!(kind(&p.menu).as_deref(), Some("o"));
    assert_eq!(kind(&p.item_is_menu).as_deref(), Some("b"));
    assert_eq!(kind(&p.icon_pixmap).as_deref(), Some("a(iiay)"));
    assert_eq!(kind(&p.tool_tip).as_deref(), Some("(sa(iiay)ss)"));
    assert_eq!(typed.len(), 9, "every property once");
}

#[test]
fn a_path_the_bus_would_refuse_is_left_out() {
    assert!(variant(Value::Path("no path".into())).is_none());
}

#[test]
fn the_shipped_paths_are_object_paths() {
    let t = TABLE.as_ref().unwrap();
    for path in [&t.item.path, &t.item.menu, &t.watcher.path, &t.bus.path] {
        assert!(ObjectPath::try_from(path.as_str()).is_ok(), "{path}");
    }
}

#[test]
fn a_picture_keeps_its_bytes_on_the_bus() {
    let pixmap = Pixmap {
        width: 2,
        height: 1,
        argb: vec![255, 9, 8, 7, 128, 1, 2, 3],
    };
    assert_eq!(
        pixmaps(vec![pixmap]),
        [(2, 1, vec![255, 9, 8, 7, 128, 1, 2, 3])]
    );
}
