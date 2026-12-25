//! A file that cannot be deleted: a disk on the network keeps the one a running program came from under another name, and
//! some files are another account's.

use super::copy::Running;
use super::pc::Pc;
use super::*;

/// Keeps the program's file as `.nfs01` while the process that `$HELD` names goes on, as such a disk does.
const RM: &str = r#"#!/bin/sh
holder=$(/usr/bin/cat "$HELD") bad=0
[ -e "/proc/$holder/exe" ] || exec /usr/bin/rm "$@"
for path; do
    case $path in -*) continue ;; esac
    if [ ! -e "$HELD.made" ] && [ -e "$path/bin/keyxtend" ]; then
        /usr/bin/mv "$path/bin/keyxtend" "$path/bin/.nfs01"
        echo >"$HELD.made"
    fi
    /usr/bin/find "$path" -depth ! -name '.nfs*' -delete 2>/dev/null
    [ ! -e "$path" ] || bad=1
done
exit $bad
"#;
/// Waits until that process has ended, instead of a second.
const SLEEP: &str = "#!/bin/sh\nwhile [ -e \"/proc/$(/usr/bin/cat \"$HELD\")/exe\" ]; do :; done\n";
/// Fails where the old or the new copy would take its place: always the new one, and the old one while `$STUCK` is there.
const MV: &str = r#"#!/bin/sh
case "$*" in
*'/.keyxtend/keyxtend '*/opt/keyxtend) exit 1 ;;
*'/.keyxtend/old '*/opt/keyxtend) [ ! -e "$STUCK" ] || exit 1 ;;
esac
exec /usr/bin/mv "$@"
"#;

/// `pc` with an older copy in the folder, whose program's file the process `holder` keeps.
fn held(mut pc: Pc, holder: u32) -> Pc {
    assert_eq!(pc.run(&["--folder"]).code, 0);
    pc.write(".local/opt/keyxtend/old", "the old copy");
    for name in ["held", "stuck"] {
        let file = pc.at(name).to_str().unwrap().to_owned();
        pc.set(if name == "held" { "HELD" } else { "STUCK" }, &file);
    }
    std::fs::write(pc.at("held"), holder.to_string()).unwrap();
    pc.stand_in("rm", RM);
    pc
}

/// A copy that runs in `pc`, which now keeps its file.
fn keeps(pc: &Pc) -> Running {
    let copy = pc.start();
    std::fs::write(pc.at("held"), copy.id().to_string()).unwrap();
    copy
}

/// The names in the program's folder, and those beside it that a run left.
fn inside(pc: &Pc) -> (BTreeSet<String>, BTreeSet<String>) {
    let all = pc.listed();
    let part = |start: &str| {
        let own = all.iter().filter_map(|p| p.strip_prefix(start));
        own.map(str::to_owned).collect()
    };
    (part(".local/opt/keyxtend/"), part(".local/opt/.keyxtend/"))
}

#[test]
fn an_update_goes_on_around_it_and_a_later_run_clears_it() {
    let pc = held(Pc::new("home"), std::process::id());
    let mut copy = keeps(&pc);
    let (mut whole, _) = inside(&pc);
    whole.remove("old");
    for _ in 0..2 {
        let done = pc.run(&[]);
        assert_eq!(done.code, 0, "{}", done.said);
        let (now, left) = inside(&pc);
        assert_eq!(now, whole, "the new copy is whole");
        assert!(left.iter().any(|p| p.ends_with("/bin/.nfs01")), "{left:?}");
        assert!(copy.runs());
    }
    drop(copy);
    assert_eq!(pc.run(&[]).code, 0);
    assert_eq!(inside(&pc), (whole, BTreeSet::new()));
}

/// The swap stops with the old folder half deleted: the old copy comes back, or waits until the next run puts it back,
/// for which it needs no network.
#[test]
fn the_old_copy_comes_back_or_waits_whole() {
    let pc = held(Pc::new("home"), std::process::id());
    let (whole, _) = inside(&pc);
    let _copy = keeps(&pc);
    pc.stand_in("mv", MV);
    let done = pc.run(&[]);
    assert_eq!(done.code, 1, "{}", done.said);
    assert_eq!(inside(&pc).0, whole);
    assert!(!done.said.contains("Your earlier copy"), "{}", done.said);

    std::fs::write(pc.at("stuck"), "").unwrap();
    let done = pc.run(&[]);
    let old = pc.home.join(".local/opt/.keyxtend/old");
    let want = format!(
        "This did not finish. Run the same command again.\nYour earlier copy is whole in this folder, and the same \
         command puts it back in its place:\n  {}\n",
        old.display()
    );
    assert!(
        done.code == 1 && done.said.ends_with(&want),
        "{}",
        done.said
    );
    assert!(!pc.root().exists() && old.join("bin/keyxtend").exists());

    std::fs::remove_file(pc.at("stuck")).unwrap();
    pc.without("curl");
    let done = pc.run(&[]);
    assert_eq!(done.code, 12, "{}", done.said);
    assert_eq!(inside(&pc).0, whole);
}

#[test]
fn a_removal_ends_the_copy_that_holds_it_and_tries_again() {
    let pc = held(Pc::new("home"), std::process::id());
    let mut copy = keeps(&pc);
    pc.stand_in("sleep", SLEEP);
    let done = pc.remove();
    assert_eq!(done.code, 0, "{}", done.said);
    assert!(copy.ended());
    assert_eq!(pc.listed(), BTreeSet::new());
}

#[test]
fn a_removal_tells_what_stays_for_good() {
    let pc = held(Pc::new("home"), std::process::id());
    let mut copy = pc.start();
    let done = pc.remove();
    assert_eq!(done.code, 25, "{}", done.said);
    assert!(copy.ended());
    let told = "This part of KeyXtend could not be deleted:\n";
    let (said, paths) = done.said.split_once(told).expect(&done.said);
    assert!(!said.contains("is removed"), "{said}");
    let [path] = paths.lines().collect::<Vec<_>>()[..] else {
        panic!("{paths}");
    };
    let left = Path::new(path.trim());
    assert!(left.join("bin/.nfs01").exists(), "{path}");
    assert_eq!(pc.log().matches("sleep 1").count(), 5);
}

/// Files the person may not delete are named one by one, and nothing else of the removal waits for them; the folder goes
/// unless it can neither be deleted nor moved.
#[test]
fn a_file_of_another_account_stops_no_removal() {
    for stuck in [false, true] {
        let pc = Pc::new("home");
        assert_eq!(pc.run(&[]).code, 0);
        let program = pc.root().join("bin/keyxtend");
        let start = format!("TryExec={}\n", program.display());
        pc.write(".config/autostart/keyxtend.desktop", &start);
        let mut copy = pc.start();
        let rm = "#!/bin/sh\ncase \"$*\" in *.desktop | */.local/bin/keyxtend | */opt/STUCK) echo \"rm: no\" >&2; exit 1 ;; esac\n\
                  exec /usr/bin/rm \"$@\"\n";
        pc.stand_in(
            "rm",
            &rm.replace("STUCK", if stuck { "keyxtend" } else { "none" }),
        );
        if stuck {
            pc.stand_in("mktemp", "#!/bin/sh\necho 'mktemp: no' >&2\nexit 1\n");
        }
        let done = pc.remove();
        assert_eq!(done.code, 25, "{}", done.said);
        assert!(!done.said.contains(": no"), "{}", done.said);
        assert!(copy.ended() && pc.root().exists() == stuck);
        let mut left = vec![
            ".local/share/applications/keyxtend-settings.desktop",
            ".local/share/applications/keyxtend.desktop",
            ".local/bin/keyxtend",
            ".config/autostart/keyxtend.desktop",
        ];
        left.extend(stuck.then_some(".local/opt/keyxtend"));
        let (_, told) = done.said.split_once("could not be deleted:\n").unwrap();
        let told: BTreeSet<&str> = told.lines().collect();
        let left: Vec<String> = left
            .iter()
            .map(|f| format!("  {}/{f}", pc.home.display()))
            .collect();
        assert_eq!(told, left.iter().map(String::as_str).collect());
    }
}

/// An icon that only the old version had and that cannot go keeps no update from its end; a later run takes it.
#[test]
fn an_old_icon_that_stays_goes_later() {
    let pc = Pc::new("home");
    assert_eq!(pc.run(&[]).code, 0);
    let clean = pc.listed();
    let icon = "icons/hicolor/8x8/apps/keyxtend.png";
    pc.write(&format!(".local/opt/keyxtend/share/{icon}"), "old");
    let shown = pc.write(&format!(".local/share/{icon}"), "old");
    let rm = "#!/bin/sh\ncase $* in *STUCK*) echo 'rm: no' >&2; exit 1 ;; esac\nexec /usr/bin/rm \"$@\"\n";
    for (stuck, stays) in [("/8x8/", true), ("none", false)] {
        pc.stand_in("rm", &rm.replace("STUCK", stuck));
        let done = pc.run(&[]);
        assert_eq!(done.code, 0, "{}", done.said);
        assert!(!done.said.contains("rm: no"), "{}", done.said);
        assert_eq!(shown.exists(), stays);
    }
    assert_eq!(pc.listed(), clean);
}

/// The package takes the folder's place too, and the copy that holds a file goes on.
#[test]
fn a_change_to_the_package_goes_on_around_it() {
    let pc = held(Pc::with_apt(), std::process::id());
    let mut copy = keeps(&pc);
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    assert!(done.said.contains("Its files have moved"), "{}", done.said);
    assert!(!done.said.contains("could not be deleted"), "{}", done.said);
    assert!(!pc.root().exists() && copy.runs());
}

/// The shell that reads the kept script would itself hold that file, which such a disk then keeps until the script ends.
#[test]
fn the_kept_copy_lets_go_of_itself() {
    let pc = Pc::new("home");
    assert_eq!(pc.run(&[]).code, 0);
    let look =
        "#!/bin/sh\n/usr/bin/readlink /proc/$PPID/fd/* >>\"$LOG\"\nexec /usr/bin/rm \"$@\"\n";
    pc.stand_in("rm", look);
    let done = pc.remove();
    assert_eq!(done.code, 0, "{}", done.said);
    let log = pc.log();
    assert!(
        log.contains("pipe:") && !log.contains("install.sh"),
        "{log}"
    );
}
