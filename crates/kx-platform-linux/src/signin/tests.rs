//! The entries in folders of the test's own: the person's over the package's, each desktop's off, and that only the
//! person's entry for this copy is written or removed.

use super::*;
use kx_test_support::tempdir::TempDir;

/// A session with its own config folder, one package folder and this copy's program.
struct Bed {
    dir: TempDir,
    port: LinuxSignIn,
}

impl Bed {
    fn new() -> Self {
        let dir = TempDir::new("signin").unwrap();
        let at = |name: &str| dir.path().join(name);
        fs::create_dir(at("bin")).unwrap();
        let program = at("bin").join("keyxtend");
        fs::write(&program, b"").unwrap();
        let places = Places {
            own: at("config").join(&table().folder),
            whole: vec![
                at("site").join(&table().folder),
                at("xdg").join(&table().folder),
            ],
            desktops: vec!["GNOME".to_owned()],
            path: at("bin").into_os_string(),
        };
        let port = LinuxSignIn {
            program: Some(program),
            places: Some(places),
        };
        Self { dir, port }
    }

    /// The entry's file under config folder `name`.
    fn file(&self, name: &str) -> PathBuf {
        let t = table();
        self.dir.path().join(name).join(&t.folder).join(&t.file)
    }

    /// Writes an entry of `lines` under config folder `name`.
    fn enter(&self, name: &str, lines: &str) {
        let file = self.file(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, format!("[Desktop Entry]\n{lines}\n")).unwrap();
    }

    /// The command that starts this copy.
    fn exec(&self) -> String {
        let program = self.port.program.as_ref().unwrap().to_str().unwrap();
        format!("Exec={}", written::command(program))
    }

    fn state(&self) -> SignInState {
        self.port.state().unwrap()
    }
}

#[test]
fn with_no_entry_nothing_starts_it_and_the_row_is_offered() {
    let bed = Bed::new();
    assert!(bed.port.offered() && !bed.port.adds_at_first());
    assert_eq!(bed.state(), SignInState::Absent);
}

/// The one command writes no entry itself, so its copy adds one at its first start, over nobody's choice.
#[test]
fn only_a_copy_of_the_one_command_adds_the_start_by_itself() {
    let bed = Bed::new();
    fs::write(bed.dir.path().join(&table().kept), b"").unwrap();
    assert!(bed.port.adds_at_first());
    bed.enter("config", "Hidden=true");
    assert!(
        !bed.port.adds_at_first(),
        "turned off in the desktop's page"
    );
    fs::remove_file(bed.file("config")).unwrap();
    bed.port.add().unwrap();
    assert_eq!(bed.state(), SignInState::Starts);
    assert!(!bed.port.adds_at_first());
}

#[test]
fn the_packages_entry_starts_it_by_path_or_by_name() {
    let bed = Bed::new();
    bed.enter("xdg", &bed.exec());
    assert_eq!(bed.state(), SignInState::Starts);
    bed.enter("xdg", "Exec=keyxtend --sign-in");
    assert_eq!(bed.state(), SignInState::Starts, "found in PATH");
    bed.enter("xdg", "Exec=/opt/other/keyxtend --sign-in");
    assert_eq!(bed.state(), SignInState::Absent, "another copy's");
}

/// As when the person added the app in the desktop's own page, whose entry holds no flag of ours.
#[test]
fn an_entry_without_the_flag_starts_it_whatever_the_setting_says() {
    let bed = Bed::new();
    bed.enter("xdg", &bed.exec());
    bed.enter("config", "Exec=keyxtend %U");
    assert_eq!(bed.state(), SignInState::Always);
    bed.port.remove().unwrap();
    assert_eq!(bed.state(), SignInState::Starts, "the package's has it");
    bed.enter("xdg", "Exec=keyxtend");
    bed.port.remove().unwrap();
    assert_eq!(
        bed.state(),
        SignInState::Always,
        "not the person's to remove"
    );
}

#[test]
fn the_persons_entry_hides_the_packages() {
    let bed = Bed::new();
    bed.enter("xdg", &bed.exec());
    bed.enter("config", "Exec=/opt/other/keyxtend --sign-in");
    assert_eq!(bed.state(), SignInState::Absent);
    bed.enter("config", &bed.exec());
    bed.enter("xdg", "Exec=/opt/other/keyxtend --sign-in");
    assert_eq!(bed.state(), SignInState::Starts);
}

#[test]
fn an_off_in_the_desktops_page_is_read_and_stays() {
    for off in [
        "Hidden=true",
        "X-GNOME-Autostart-enabled=false",
        "OnlyShowIn=KDE;",
        "NotShowIn=GNOME;",
    ] {
        let bed = Bed::new();
        bed.enter("xdg", &bed.exec());
        let mine = format!("{}\n{off}", bed.exec());
        bed.enter("config", &mine);
        assert_eq!(bed.state(), SignInState::TurnedOff, "{off}");
        bed.port.remove().unwrap();
        assert!(bed.file("config").exists(), "{off}: it hides the package's");
        bed.enter("config", off);
        assert_eq!(bed.state(), SignInState::TurnedOff, "{off} and no command");
    }
}

#[test]
fn an_off_with_no_command_and_no_other_entry_is_no_entry() {
    let bed = Bed::new();
    bed.enter("config", "Hidden=true");
    assert_eq!(bed.state(), SignInState::Absent, "no page lists it");
    bed.port.add().unwrap();
    assert_eq!(bed.state(), SignInState::Starts);
}

#[test]
fn adding_and_removing_touch_the_persons_folder_alone() {
    let bed = Bed::new();
    bed.port.add().unwrap();
    assert_eq!(bed.state(), SignInState::Starts);
    let text = fs::read_to_string(bed.file("config")).unwrap();
    assert!(text.starts_with("[Desktop Entry]\n"), "{text}");
    assert!(text.contains(&bed.exec()) && !text.contains('{'), "{text}");
    // Desktops skip an entry whose program is gone, so a removed KeyXtend leaves no failed start behind.
    let program = bed.port.program.as_ref().unwrap().to_str().unwrap();
    let tried = format!("TryExec={}\n", program.replace('\\', r"\\"));
    assert!(text.contains(&tried), "{text}");
    let folder = bed.file("config").parent().unwrap().to_path_buf();
    assert_eq!(
        fs::read_dir(folder).unwrap().count(),
        1,
        "no temp file stays"
    );
    bed.enter("xdg", &bed.exec());
    bed.port.remove().unwrap();
    assert!(!bed.file("config").exists());
    assert_eq!(bed.state(), SignInState::Starts, "the package's stays");
    bed.port.remove().unwrap();
    assert!(bed.file("xdg").exists());
}

/// The desktop's own page lists our entry with the menu's icon and texts, in each of our languages.
#[test]
fn our_entry_shows_as_the_menus_does() {
    let bed = Bed::new();
    bed.port.add().unwrap();
    let text = fs::read_to_string(bed.file("config")).unwrap();
    for line in [
        "Name=KeyXtend",
        "Icon=keyxtend",
        "Comment=On-screen keyboard",
        "Comment[fr]=Clavier visuel",
        "Comment[ar]=لوحة مفاتيح على الشاشة",
    ] {
        assert!(text.lines().any(|l| l == line), "{line}: {text}");
    }
}

/// As earlier versions wrote it, with neither icon nor comment.
#[test]
fn an_older_entry_of_ours_is_still_ours() {
    let bed = Bed::new();
    bed.enter("config", &format!("Name=KeyXtend\n{}", bed.exec()));
    assert_eq!(bed.state(), SignInState::Starts);
    bed.port.remove().unwrap();
    assert!(!bed.file("config").exists());
}

#[test]
fn another_copys_entry_is_not_removed() {
    let bed = Bed::new();
    bed.enter("config", "Exec=/opt/other/keyxtend --sign-in");
    bed.port.remove().unwrap();
    assert!(bed.file("config").exists());
}

#[test]
fn a_folder_under_the_entrys_name_is_no_entry() {
    let bed = Bed::new();
    fs::create_dir_all(bed.file("config")).unwrap();
    bed.enter("xdg", &bed.exec());
    assert_eq!(bed.state(), SignInState::Starts, "the package's counts");
}

#[test]
fn a_folder_that_cannot_be_made_is_a_refusal() {
    let bed = Bed::new();
    fs::write(bed.dir.path().join("config"), b"a file").unwrap();
    assert!(matches!(bed.port.add(), Err(UiError::Refused(_))));
    let gone = LinuxSignIn {
        program: None,
        places: None,
    };
    assert!(!gone.offered() && gone.state().is_err());
}

#[cfg(unix)]
#[test]
fn a_link_to_the_program_starts_this_copy_too() {
    let bed = Bed::new();
    let link = bed.dir.path().join("link");
    std::os::unix::fs::symlink(bed.port.program.as_ref().unwrap(), &link).unwrap();
    bed.enter("xdg", &format!("Exec={} --sign-in", link.display()));
    assert_eq!(bed.state(), SignInState::Starts);
}

#[cfg(unix)]
#[test]
fn the_places_follow_the_sessions_variables() {
    let read = |vars: &'static [(&str, &str)]| {
        Places::read(table(), |name| {
            let found = vars.iter().find(|(n, _)| *n == name);
            found.map(|(_, v)| OsString::from(v))
        })
    };
    let plain = read(&[("HOME", "/home/u")]).unwrap();
    assert_eq!(plain.own, Path::new("/home/u/.config/autostart"));
    assert_eq!(plain.whole, [Path::new("/etc/xdg/autostart")]);
    let set = read(&[
        ("HOME", "/home/u"),
        ("XDG_CONFIG_HOME", "/cfg"),
        ("XDG_CONFIG_DIRS", "/a:relative:/b"),
        ("XDG_CURRENT_DESKTOP", "ubuntu:GNOME"),
    ])
    .unwrap();
    assert_eq!(set.own, Path::new("/cfg/autostart"));
    assert_eq!(
        set.whole,
        [Path::new("/a/autostart"), Path::new("/b/autostart")]
    );
    assert_eq!(set.desktops, ["ubuntu", "GNOME"]);
    assert!(read(&[]).is_none(), "no home");
}
