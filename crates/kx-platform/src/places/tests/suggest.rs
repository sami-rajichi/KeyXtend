//! The suggested places: the cloud folders that exist, in the table's order and each once, then the removable drives;
//! and the drives that lead the folder list.

use super::*;
use kx_module_api::ports::PlaceError;

#[test]
fn existing_clouds_come_in_table_order_each_once_then_the_removable_drives() {
    let mut stand = Stand::new("places-suggest");
    let home = stand.make("home");
    let (sync, plain) = (stand.make("home/Sync"), stand.make("home/Plain"));
    stand.set_env("HOME", &home);
    stand.set_env("SYNC", &sync);
    for row in [
        "name = \"Sync\"\nenv = \"SYNC\"",
        "name = \"Again\"\nenv = \"HOME\"\nparts = [\"Sync\"]",
        "name = \"Gone\"\nenv = \"HOME\"\nparts = [\"Gone\"]",
        "name = \"Unset\"\nenv = \"NOT_SET\"",
        "env = \"HOME\"\nparts = [\"Plain\"]",
        "name = \"Label\"\nlabel = \"FIXED\"",
    ] {
        stand.add_cloud(row);
    }
    let fixed = stand.add_drive(PlaceKind::Drive, "fixed", false);
    let stick = stand.add_drive(PlaceKind::Removable, "stick", false);
    let (places, _tree) = stand.places();
    let want = [
        place(PlaceKind::Cloud, "Sync", &sync),
        place(PlaceKind::Cloud, "Plain", &plain),
        place(PlaceKind::Cloud, "Label", &fixed),
        place(PlaceKind::Removable, "stick", &stick),
    ];
    assert_eq!(places.suggested(), want);
}

#[test]
fn a_relative_base_and_a_gone_drive_are_not_offered() {
    let mut stand = Stand::new("places-unoffered");
    // The crate's own `src` folder, which a relative path finds from the test's working folder.
    stand.set_env("HOME", Path::new("src"));
    stand.add_cloud("env = \"HOME\"");
    let stick = stand.add_drive(PlaceKind::Removable, "stick", false);
    fs::remove_dir(&stick).unwrap();
    let (places, _tree) = stand.places();
    assert_eq!(places.suggested(), []);
    assert_eq!(places.folders(None), Ok(Vec::new()));
}

#[test]
fn a_drive_served_from_elsewhere_leads_the_list_but_is_never_suggested_or_searched() {
    let mut stand = Stand::new("places-share");
    let share = stand.add_drive(PlaceKind::Removable, "share", true);
    let disk = stand.add_drive(PlaceKind::Drive, "disk", false);
    stand.add_cloud("label = \"share\"");
    plant(&share.join(box_file()), &boxed(b"x"), 1);
    let (places, _tree) = stand.places();
    let want = vec![
        place(PlaceKind::Removable, "share", &share),
        place(PlaceKind::Drive, "disk", &disk),
    ];
    assert_eq!(places.folders(None), Ok(want));
    assert_eq!((places.suggested(), places.find()), (vec![], vec![]));
}

#[test]
fn each_call_touches_a_place_only_under_the_hosts_guard() {
    let mut stand = Stand::new("places-guard");
    let stick = stand.add_drive(PlaceKind::Removable, "stick", false);
    let file = stick.join(box_file());
    plant(&file, &boxed(b"x"), 1);
    let (places, _tree) = stand.places();
    let calls: [(&str, &dyn Fn()); 9] = [
        ("suggested", &|| _ = places.suggested()),
        ("drives", &|| _ = places.folders(None)),
        ("folders", &|| _ = places.folders(Some(&stick))),
        ("files", &|| _ = places.files(&stick, "kxbox")),
        ("find", &|| _ = places.find()),
        ("modified", &|| _ = places.modified(&file)),
        ("read", &|| _ = places.read(&file, 1)),
        ("state", &|| _ = places.state(&stick, 1)),
        ("write", &|| _ = places.write(&stick, b"box")),
    ];
    for (name, call) in calls {
        assert_eq!(stand::noted(), None, "{name}");
        call();
        assert_eq!(stand::noted(), Some(true), "{name}");
    }
    let gone = Path::new("gone");
    assert_eq!(places.folders(Some(gone)), Err(PlaceError::Missing));
}
