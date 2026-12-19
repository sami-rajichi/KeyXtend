//! The macOS places' table, its cloud folders and its drives, over made-up names.

use super::*;

fn table() -> &'static Table {
    SHIPPED.as_ref().expect("the shipped places table reads")
}

fn disk(at: &str, kind: Kind) -> Disk {
    Disk {
        at: PathBuf::from(at),
        kind,
    }
}

/// Each drive's kind, whether it is served from elsewhere, its root and its label.
fn told(drives: &[Drive]) -> Vec<(PlaceKind, bool, &str, &str)> {
    let one = |d: &'_ Drive| (d.kind, d.remote);
    let text = drives
        .iter()
        .map(|d| (one(d), d.root.to_str().unwrap(), d.label.as_str()));
    text.map(|((kind, remote), root, label)| (kind, remote, root, label))
        .collect()
}

#[test]
fn home_leads_then_sticks_then_disks_and_the_main_disk_ends_the_list_by_its_name() {
    let disks = [
        disk("/Volumes/Macintosh HD", Kind::Main),
        disk("/Volumes/Share", Kind::Away),
        disk("/Volumes/STICK", Kind::Stick),
        disk("/Volumes/Data", Kind::Fixed),
    ];
    let drives = table().drives(Some(Path::new("/Users/alex")), &disks);
    let want = [
        (PlaceKind::Folder, false, "/Users/alex", "alex"),
        (PlaceKind::Removable, false, "/Volumes/STICK", "STICK"),
        (PlaceKind::Drive, true, "/Volumes/Share", "Share"),
        (PlaceKind::Drive, false, "/Volumes/Data", "Data"),
        (PlaceKind::Drive, false, "/", "Macintosh HD"),
    ];
    assert_eq!(told(&drives), want);
}

#[test]
fn without_a_home_or_a_disk_the_root_alone_is_there() {
    let drives = table().drives(None, &[]);
    assert_eq!(told(&drives), [(PlaceKind::Drive, false, "/", "/")]);
}

#[test]
fn each_account_folder_gives_the_folders_of_its_app_that_take_files() {
    let t = table();
    let names = ["GoogleDrive-alex@example.com", "OneDrive-Contoso", "Other"].map(str::to_owned);
    let clouds = t.clouds(&names);
    let own = &clouds[t.cloud.len()..];
    let seen: Vec<(&str, &[String])> = own
        .iter()
        .map(|c| (c.name.as_deref().unwrap(), &c.parts[2..]))
        .collect();
    let google = t.accounts.app[0].inside.iter();
    let mut want: Vec<(&str, Vec<String>)> = google
        .map(|inside| ("Google Drive", vec![names[0].clone(), inside.clone()]))
        .collect();
    want.push(("OneDrive", vec![names[1].clone()]));
    let want: Vec<(&str, &[String])> = want.iter().map(|(n, p)| (*n, p.as_slice())).collect();
    assert_eq!(seen, want);
    assert!(clouds.iter().all(Cloud::valid));
}

#[test]
fn an_account_folder_whose_name_is_a_path_is_left_out() {
    let t = table();
    let odd = ["Dropbox/../..", "OneDrive-a:b"].map(str::to_owned);
    assert_eq!(t.clouds(&odd).len(), t.cloud.len());
}

#[test]
fn every_cloud_row_has_one_base_and_plain_names() {
    let t = table();
    assert!(!t.cloud.is_empty() && t.cloud.iter().all(Cloud::valid));
    let parts = t.accounts.parts.iter();
    let inside = t.accounts.app.iter().flat_map(|a| &a.inside);
    assert!(parts.chain(inside).all(|p| one_name(p)));
    let filled = |a: &App| !a.start.is_empty() && !a.name.is_empty();
    assert!(!t.accounts.app.is_empty() && t.accounts.app.iter().all(filled));
    assert_eq!(
        t.storage(Path::new("/Users/alex")),
        Path::new("/Users/alex/Library/CloudStorage")
    );
}
