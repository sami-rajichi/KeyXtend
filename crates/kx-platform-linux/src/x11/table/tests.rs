use super::*;

fn table() -> &'static Table {
    TABLE.as_ref().expect("x11.toml")
}

#[test]
fn the_table_reads_with_sane_numbers() {
    let t = table();
    assert!(t.icccm.hints_len >= 2, "the input hint is the second field");
    assert!(t.limits.read_longs > 0);
    assert_ne!(t.codes.gone, t.codes.lost);
    let types = |n: &String| n.contains("_NET_WM_WINDOW_TYPE_");
    assert!(t.atoms.untypable.iter().all(types));
    assert!(t.atoms.higher_kinds.iter().all(types));
    assert!(
        t.atoms
            .higher_states
            .iter()
            .all(|n| n.starts_with("_NET_WM_STATE_"))
    );
}

#[test]
fn a_guarded_window_keeps_above_off_the_taskbar_and_pager_on_every_desktop() {
    let keep = &table().atoms.keep;
    for state in ["ABOVE", "SKIP_TASKBAR", "SKIP_PAGER", "STICKY"] {
        assert!(keep.contains(&format!("_NET_WM_STATE_{state}")), "{state}");
    }
}

/// A desktop groups the window under the file whose name or `StartupWMClass` is its class, and shows that file's icon.
#[test]
fn the_settings_class_is_its_desktop_files_name_class_and_icon() {
    let class = &table().class.settings;
    let file = format!(
        "{}/../../packaging/linux/{class}.desktop",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(file).unwrap();
    for key in ["StartupWMClass", "Icon"] {
        let line = format!("{key}={class}");
        assert!(text.lines().any(|l| l == line), "{line}");
    }
}

#[test]
fn the_atoms_come_back_in_the_order_they_were_asked() {
    let names = &table().atoms;
    let all = names.all();
    let got: Vec<u32> = (1..=u32::try_from(all.len()).unwrap()).collect();
    let atoms = Atoms::of(names, &got).unwrap();
    assert_eq!(atoms.check, 1, "the first name");
    let at = |name: &str| got[all.iter().position(|n| *n == name).unwrap()];
    assert_eq!(atoms.resources, at(&names.resources));
    assert_eq!(atoms.gtk_app, at(&names.gtk_app));
    assert_eq!(atoms.keep[0], at(&names.keep[0]));
    assert_eq!(
        atoms.higher_kinds.last(),
        got.last(),
        "the last list ends the order"
    );
    assert_eq!(atoms.keep.len(), names.keep.len());
}

#[test]
fn a_missing_atom_gives_none() {
    let names = &table().atoms;
    let short: Vec<u32> = (1..u32::try_from(names.all().len()).unwrap()).collect();
    assert_eq!(Atoms::of(names, &short), None);
}
