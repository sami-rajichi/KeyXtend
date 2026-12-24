//! What is here already decides: a package, a newer version, or one the system left half done.

use super::pc::Pc;
use super::*;

#[test]
fn the_folder_never_joins_the_package() {
    let pc = Pc::with_apt();
    assert_eq!(pc.run(&[]).code, 0);
    let done = pc.run(&["--folder"]);
    assert_eq!(
        (done.code, pc.listed()),
        (17, BTreeSet::new()),
        "{}",
        done.said
    );
    assert!(done.said.contains("run the command alone"), "{}", done.said);
}

/// An older script changes nothing; the same version and a newer one do their work.
#[test]
fn a_newer_version_stays() {
    for (have, code) in [
        ("0.9.11", 19),
        ("0.9.12~rc1", 19),
        ("0.9.11~test", 0),
        ("0.9.2", 0),
    ] {
        let mut pc = Pc::with_apt();
        std::fs::write(pc.at("state"), "installed").unwrap();
        pc.set("HAVE", have);
        let done = pc.run(&[]);
        assert_eq!(done.code, code, "{have}: {}", done.said);
        let pc = Pc::new("home");
        pc.write(
            ".local/opt/keyxtend/install.sh",
            &format!("#!/bin/sh\nVERSION='{have}'\n"),
        );
        let before = pc.listed();
        let done = pc.run(&[]);
        assert_eq!(done.code, code, "{have}: {}", done.said);
        assert_eq!(pc.listed() == before, code == 19, "{have}");
    }
}

/// apt's own words stand above ours, and no second copy joins what it left.
#[test]
fn an_install_the_system_did_not_finish_is_told() {
    let pc = Pc::with_apt();
    pc.stand_in(
        "apt-get",
        "#!/bin/sh\nprintf half-configured >\"$STATE\"\necho 'E: why'\nexit 100\n",
    );
    let done = pc.run(&[]);
    assert_eq!(
        (done.code, pc.listed()),
        (22, BTreeSet::new()),
        "{}",
        done.said
    );
    assert!(done.said.contains("E: why\n") && done.said.contains("did not finish the install"));
}

/// Fedora has apt and dpkg as packages, but they do not keep its system.
#[test]
fn apt_counts_only_where_it_keeps_the_system() {
    let pc = Pc::with_apt();
    pc.stand_in("dpkg-query", "#!/bin/sh\nexit 1\n");
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "{}", done.said);
    assert!(pc.root().exists() && !pc.log().contains("apt-get"));
}

/// A Debian with a password of root's own has no `sudo`: the package is that administrator's, and no sentence sends the
/// person back to what they just did.
#[test]
fn without_sudo_the_package_is_the_administrators_and_the_way_is_told() {
    let pc = Pc::with_apt();
    assert_eq!(pc.run(&[]).code, 0);
    pc.without("sudo");
    let update = "only an administrator can update it. Become the administrator with this command, then run the same \
                  command as before:\n  su -\n";
    let removal = "only an administrator can remove it, with this command:\n  su - -c 'apt remove keyxtend'\n";
    for (args, code, told) in [
        (&[][..], 22, update),
        (&["--remove"], 22, removal),
        (&["--folder"], 17, "with no word after it.\n"),
    ] {
        let done = pc.run(args);
        assert_eq!(done.code, code, "{args:?}: {}", done.said);
        assert!(done.said.ends_with(told), "{args:?}: {}", done.said);
        assert_eq!(pc.listed(), BTreeSet::new());
    }
    pc.stand_in("id", "#!/bin/sh\necho 0\n");
    let done = pc.run(&[]);
    assert_eq!(done.code, 0, "root is one: {}", done.said);
    let told = "run this:\n  su - -c 'apt remove keyxtend'\n";
    assert!(done.said.contains(told), "{}", done.said);
}

/// By way of `sudo` the home is another's, so the person's own folder would be missed; root on its own goes on.
#[test]
fn through_sudo_it_stops_at_once() {
    let mut pc = Pc::with_apt();
    pc.stand_in("id", "#!/bin/sh\necho 0\n");
    pc.set("SUDO_USER", "someone");
    for args in [&[][..], &["--folder"], &["--remove"]] {
        let done = pc.run(args);
        let want = "Run this with your own account, without sudo. If it needs an administrator, it asks for the \
                    password itself.\n";
        assert_eq!((done.code, done.said.as_str()), (16, want), "{args:?}");
    }
    assert_eq!((pc.log(), pc.listed()), (String::new(), BTreeSet::new()));
    pc.set("SUDO_USER", "root");
    assert_eq!(pc.run(&[]).code, 0);
}
