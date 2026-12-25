//! What a person does not see: the order that keeps a copy through a power cut, a curl that cannot write, a home written
//! in another way, and a terminal left as it was.

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};

use super::pc::{Pc, done};
use super::*;

/// The new copy and a whole old one are on the disk before the old folder goes, or a power cut could empty both.
#[test]
fn both_copies_are_on_the_disk_before_the_old_one_goes() {
    let pc = Pc::new("home");
    let look = "#!/bin/sh\ncd \"$HOME/.local/opt\"\nfor copy in keyxtend .keyxtend/keyxtend .keyxtend/old; do\n    \
                [ ! -e \"$copy/install.sh\" ] || echo \"$1 $copy\" >>\"$LOG\"\ndone\nexec /usr/bin/sync \"$@\"\n";
    assert_eq!(pc.run(&[]).code, 0);
    pc.stand_in("sync", look);
    std::fs::remove_file(pc.at("log")).unwrap();
    assert_eq!(pc.run(&[]).code, 0);
    let log = pc.log();
    let seen: Vec<&str> = log.lines().filter(|l| l.starts_with("-f ")).collect();
    let all = ["-f keyxtend", "-f .keyxtend/keyxtend", "-f .keyxtend/old"];
    let menu = ["-f keyxtend", "-f .keyxtend/old"];
    assert_eq!(seen, [&all[..], &menu].concat(), "{log}");
}

/// A curl from a snap has a temporary folder of its own and may open no hidden folder: wget does it, or is named.
#[test]
fn a_curl_from_a_snap_is_passed_over() {
    let mut pc = Pc::new("home");
    let snap = pc.at("snap/bin");
    std::fs::create_dir_all(&snap).unwrap();
    std::fs::rename(pc.at("bin/curl"), snap.join("curl")).unwrap();
    pc.set(
        "PATH",
        &format!("{}:{}", snap.display(), pc.at("bin").display()),
    );
    let done = pc.run(&[]);
    assert_eq!(done.code, 12, "{}", done.said);
    assert!(
        done.said.ends_with("has added it:\n  wget\n"),
        "{}",
        done.said
    );
    pc.stand_in(
        "wget",
        &std::fs::read_to_string(snap.join("curl"))
            .unwrap()
            .replace("curl", "wget"),
    );
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    assert!(
        pc.log().lines().all(|l| l.starts_with("wget ")),
        "{}",
        pc.log()
    );
}

/// The same home with other slashes is the same home, so a removal finds its own command.
#[test]
fn a_home_written_with_more_slashes_is_the_same() {
    let mut pc = Pc::new("home");
    let home = pc.home.clone();
    pc.home = format!("{}//", home.display().to_string().replacen('/', "//", 1)).into();
    assert_eq!(pc.run(&[]).code, 0);
    pc.home = home;
    let link = std::fs::read_link(pc.home.join(".local/bin/keyxtend")).unwrap();
    assert_eq!(link.to_str(), pc.root().join("bin/keyxtend").to_str());
    assert_eq!(pc.run(&["--remove"]).code, 0);
    assert_eq!(pc.listed(), BTreeSet::new());
}

/// On a disk that is full to its last block a new name still fits but no text, or not even a new folder: the reason is
/// told, and the old copy stays.
#[test]
fn a_disk_full_to_the_last_block_is_told() {
    let pc = Pc::new("home");
    assert_eq!(pc.run(&[]).code, 0);
    let before = pc.listed();
    let full = "#!/bin/sh\nprintf 'Filesystem Size\\n/dev/a 9 9 0 100%% /\\n'\n";
    pc.stand_in("df", full);
    std::fs::write(pc.at("script.sh"), &pc.script).unwrap();
    for folders in [true, false] {
        if !folders {
            pc.stand_in("mkdir", "#!/bin/sh\nexit 1\n");
        }
        let mut shell = pc.shell();
        let none = "trap '' XFSZ; ulimit -f 0; exec /bin/sh \"$0\"";
        shell
            .args(["-c", none])
            .arg(pc.at("script.sh"))
            .stdin(Stdio::null());
        let done = done(shell.spawn().unwrap());
        assert_eq!(done.code, 15, "{}", done.said);
        let first = "There is not enough free space.";
        assert!(done.said.starts_with(first), "{}", done.said);
        assert_eq!(pc.listed(), before);
    }
}

/// A place in the home where the work folder cannot be, or which no run can write to, is named; nothing changes.
#[test]
fn a_folder_that_cannot_be_written_is_named() {
    let ends = |pc: &Pc, args: &[&str], place: &str| {
        let before = pc.listed();
        let done = pc.run(args);
        assert_eq!(done.code, 25, "{}", done.said);
        let place = pc.home.join(place);
        let words = format!(
            "KeyXtend needs this folder, but cannot write to it. Run the same command again once your account can, or \
             you have moved it away:\n  {}\n",
            place.display()
        );
        assert_eq!(done.said, words);
        assert_eq!(pc.listed(), before);
    };
    let lock = ".local/opt/.keyxtend";
    for args in [&[][..], &["--remove"]] {
        let pc = Pc::new("home");
        assert_eq!(pc.run(&[]).code, 0);
        let file = pc.write(lock, "");
        ends(&pc, args, lock);
        std::fs::remove_file(file).unwrap();
        for name in ["k", "run.1-1"] {
            let folder = pc.write(&format!("{lock}/{name}"), "");
            let folder = folder.parent().unwrap();
            let rights = |mode| std::fs::set_permissions(folder, Permissions::from_mode(mode));
            rights(0o500).unwrap();
            ends(&pc, args, lock);
            rights(0o700).unwrap();
            std::fs::remove_dir_all(folder).unwrap();
        }
    }
    let pc = Pc::new("home");
    pc.write(".local/opt", "a file");
    ends(&pc, &[], ".local/opt");
}

/// A folder the menu or the command goes into, or the nearest one there is, that takes nothing from the person.
#[test]
fn a_closed_folder_of_the_menu_or_the_commands_is_named() {
    for (gone, closed) in [
        ("applications/keyxtend.desktop", "share/applications"),
        ("applications", "share"),
        ("icons", "share"),
        ("icons/hicolor/16x16", "share/icons/hicolor"),
        ("../bin/keyxtend", "bin"),
    ] {
        let pc = Pc::new("home");
        assert_eq!(pc.run(&[]).code, 0);
        let gone = pc.home.join(".local/share").join(gone);
        let folder = pc.home.join(".local").join(closed);
        let _ = std::fs::remove_dir_all(&gone).or_else(|_| std::fs::remove_file(&gone));
        let rights = |mode| std::fs::set_permissions(&folder, Permissions::from_mode(mode));
        rights(0o500).unwrap();
        let done = pc.run(&[]);
        rights(0o700).unwrap();
        assert_eq!(done.code, 25, "{closed}: {}", done.said);
        let words = format!("or you have moved it away:\n  {}\n", folder.display());
        assert!(done.said.ends_with(&words), "{}", done.said);
        assert!(
            !done.said.contains("keyxtend.desktop") && !done.said.contains(".png"),
            "{}",
            done.said
        );
        assert!(pc.root().join("bin/keyxtend").exists());
        assert_eq!(pc.run(&[]).code, 0, "once it is open");
    }
}

/// A menu file that this account cannot write, such as another account's, gives way in a folder that is open to it; a
/// folder in its place is named.
#[test]
fn a_menu_file_that_cannot_be_written_gives_way() {
    let pc = Pc::new("home");
    assert_eq!(pc.run(&[]).code, 0);
    let before = pc.listed();
    for name in [
        "applications/keyxtend.desktop",
        "icons/hicolor/16x16/apps/keyxtend.png",
    ] {
        let file = pc.home.join(".local/share").join(name);
        let ours = std::fs::read(&file).unwrap();
        std::fs::write(&file, "another account's").unwrap();
        std::fs::set_permissions(&file, Permissions::from_mode(0o444)).unwrap();
        let done = pc.run(&[]);
        assert_eq!(done.code, 0, "{name}: {}", done.said);
        assert_eq!(std::fs::read(&file).unwrap(), ours, "{name}");
        assert_eq!(pc.listed(), before);
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir(&file).unwrap();
        let done = pc.run(&[]);
        assert_eq!(done.code, 25, "{name}: {}", done.said);
        let named = format!(
            "KeyXtend needs to put a file here, but something else is in its place. Run the same command again once \
             you have moved this away:\n  {}\n",
            file.display()
        );
        assert!(done.said.ends_with(&named), "{}", done.said);
        std::fs::remove_dir(&file).unwrap();
        assert_eq!(pc.run(&[]).code, 0, "once it is away");
    }
}

/// Each language has its own word for a size.
#[test]
fn a_full_disk_tells_the_size_in_the_persons_words() {
    let mut pc = Pc::new("home");
    pc.stand_in(
        "df",
        "#!/bin/sh\nprintf 'Filesystem Size\\n/dev/a 9 8 1 99%% /\\n'\n",
    );
    for (lang, size) in [("en", "1 MB"), ("fr", "1 Mo"), ("ar", "1 ميغابايت")] {
        pc.set("LANG", lang);
        let done = pc.run(&[]);
        assert_eq!(done.code, 15, "{}", done.said);
        assert!(
            done.said.ends_with(&format!("\n  {size}\n")),
            "{}",
            done.said
        );
    }
}

/// Arabic asks the terminal to start lines at the right, and gives that back at the end.
#[test]
fn a_terminal_is_left_as_it_was() {
    let mut pc = Pc::new("home");
    let file = pc.at("script.sh");
    std::fs::write(&file, &pc.script).unwrap();
    for (lang, sign) in [("ar", true), ("fr", false)] {
        pc.set("LANG", lang);
        // `script` gives the shell a terminal of its own.
        let mut shell = Command::new("/usr/bin/script");
        let run = format!("/bin/sh '{}' --remove", file.display());
        shell.args(["-qec", &run, "/dev/null"]).env_clear();
        shell.env("HOME", &pc.home).env("PATH", pc.at("bin"));
        shell.envs(pc.vars.iter().map(|(n, v)| (n, v)));
        shell
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let done = done(shell.spawn().unwrap());
        assert_eq!(done.code, 18, "{}", done.said);
        let (on, off) = ("\u{1b}[?2501h", "\u{1b}[?2501l");
        assert_eq!(
            done.said.starts_with(on) && done.said.ends_with(off),
            sign,
            "{:?}",
            done.said
        );
        assert_eq!(done.said.contains(on) || done.said.contains(off), sign);
    }
}
