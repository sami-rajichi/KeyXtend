//! Tests of the xtask subcommand parser.

use super::*;
use crate::site::{Action, Browse};

/// The command-line arguments `values`, as owned strings.
pub(super) fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_string()).collect()
}

#[test]
fn unknown_subcommand_is_a_usage_error() {
    assert_eq!(parse(&args(&["foo"])), Err(UsageError));
}

#[test]
fn no_subcommand_is_a_usage_error() {
    assert_eq!(parse(&args(&[])), Err(UsageError));
}

#[test]
fn tidy_parses() {
    assert_eq!(parse(&args(&["tidy"])), Ok(Command::Tidy));
}

#[test]
fn licences_parses() {
    assert_eq!(parse(&args(&["licences"])), Ok(Command::Licences));
}

#[test]
fn dist_parses_with_its_target() {
    let windows = Ok(Command::Dist(DistTarget::Windows));
    assert_eq!(parse(&args(&["dist", "windows"])), windows);
    let winget = Ok(Command::Dist(DistTarget::Winget));
    assert_eq!(parse(&args(&["dist", "winget"])), winget);
    let deb = Ok(Command::Dist(DistTarget::Deb));
    assert_eq!(parse(&args(&["dist", "deb"])), deb);
    let linux = Ok(Command::Dist(DistTarget::Linux));
    assert_eq!(parse(&args(&["dist", "linux"])), linux);
    for bad in [
        &["dist"][..],
        &["dist", "macos"],
        &["dist", "windows", "x"],
        &["dist", "winget", "x"],
        &["dist", "deb", "x"],
        &["dist", "linux", "x"],
    ] {
        assert_eq!(parse(&args(bad)), Err(UsageError), "{bad:?}");
    }
    assert!(UsageError.to_string().contains("dist windows"));
    assert!(UsageError.to_string().contains("dist winget"));
    assert!(UsageError.to_string().contains("dist deb"));
    assert!(UsageError.to_string().contains("dist linux"));
}

#[test]
fn dco_parses_with_base_and_head() {
    assert_eq!(
        parse(&args(&["dco", "main", "HEAD"])),
        Ok(Command::Dco {
            base: "main".into(),
            head: "HEAD".into(),
        })
    );
}

#[test]
fn dco_with_zero_arguments_is_a_usage_error() {
    assert_eq!(parse(&args(&["dco"])), Err(UsageError));
}

#[test]
fn dco_with_one_argument_is_a_usage_error() {
    assert_eq!(parse(&args(&["dco", "main"])), Err(UsageError));
}

#[test]
fn dco_with_three_arguments_is_a_usage_error() {
    assert_eq!(
        parse(&args(&["dco", "main", "HEAD", "extra"])),
        Err(UsageError)
    );
}

#[test]
fn stage_parses_alone() {
    assert_eq!(parse(&args(&["stage"])), Ok(Command::Stage));
    assert_eq!(parse(&args(&["stage", "x"])), Err(UsageError));
}

#[test]
fn dev_cert_parses_with_and_without_remove() {
    assert_eq!(
        parse(&args(&["dev-cert"])),
        Ok(Command::DevCert { remove: false })
    );
    assert_eq!(
        parse(&args(&["dev-cert", "--remove"])),
        Ok(Command::DevCert { remove: true })
    );
}

#[test]
fn dev_cert_with_another_argument_is_a_usage_error() {
    assert_eq!(parse(&args(&["dev-cert", "x"])), Err(UsageError));
}

#[test]
fn dev_cert_remove_with_an_extra_argument_is_a_usage_error() {
    assert_eq!(
        parse(&args(&["dev-cert", "--remove", "x"])),
        Err(UsageError)
    );
}

#[test]
fn dev_install_with_two_folders_is_a_usage_error() {
    assert_eq!(parse(&args(&["dev-install", "a", "b"])), Err(UsageError));
}

#[test]
fn dev_install_parses_a_folder() {
    assert_eq!(
        parse(&args(&["dev-install", "out/kb"])),
        Ok(Command::DevInstall {
            folder: "out/kb".into()
        })
    );
}

#[test]
fn dev_install_remove_parses_a_name() {
    assert_eq!(
        parse(&args(&["dev-install", "--remove", "kb"])),
        Ok(Command::DevUninstall { name: "kb".into() })
    );
}

#[test]
fn dev_install_without_a_folder_is_a_usage_error() {
    assert_eq!(parse(&args(&["dev-install"])), Err(UsageError));
    assert_eq!(parse(&args(&["dev-install", "--remove"])), Err(UsageError));
}

#[test]
fn check_uiaccess_parses_an_exe() {
    assert_eq!(
        parse(&args(&["check-uiaccess", "kb.exe"])),
        Ok(Command::CheckUiAccess {
            exe: "kb.exe".into()
        })
    );
    assert_eq!(parse(&args(&["check-uiaccess"])), Err(UsageError));
}

#[test]
fn icons_parses_with_and_without_check() {
    let icons = |check| Ok(Command::Icons { check });
    assert_eq!(parse(&args(&["icons"])), icons(false));
    assert_eq!(parse(&args(&["icons", "--check"])), icons(true));
    assert_eq!(parse(&args(&["icons", "x"])), Err(UsageError));
    assert_eq!(parse(&args(&["icons", "--check", "x"])), Err(UsageError));
}

#[test]
fn site_parses_with_and_without_check() {
    let site = |action| Ok(Command::Site(action));
    assert_eq!(parse(&args(&["site"])), site(Action::Make));
    assert_eq!(parse(&args(&["site", "--check"])), site(Action::Check));
    assert_eq!(parse(&args(&["site", "x"])), Err(UsageError));
}

#[test]
fn site_opens_its_test_page_in_every_room_or_in_those_named() {
    let browse = |what, room: &str| Ok(Command::Site(Action::Browse(what, room.to_owned())));
    let test = parse(&args(&["site", "test"]));
    assert_eq!(test, browse(Browse::Test, ""));
    let stills = parse(&args(&["site", "stills", "1-closed"]));
    assert_eq!(stills, browse(Browse::Stills, "1-closed"));
    let speed = parse(&args(&["site", "speed", "wide"]));
    assert_eq!(speed, browse(Browse::Speed, "wide"));
    let shot = parse(&args(&["site", "stand-ins", "mouse"]));
    assert_eq!(shot, browse(Browse::StandIns, "mouse"));
    for wrong in [["site", "test", "--check"], ["site", "tests", "wide"]] {
        assert_eq!(parse(&args(&wrong)), Err(UsageError), "{wrong:?}");
    }
}

#[test]
fn usage_error_message_mentions_every_subcommand() {
    let message = UsageError.to_string();
    let names = [
        SUB_TIDY,
        SUB_DCO,
        SUB_LICENCES,
        SUB_DIST,
        SUB_STAGE,
        SUB_DEV_CERT,
        SUB_DEV_INSTALL,
        SUB_CHECK_UIACCESS,
        SUB_ICONS,
        SUB_SITE,
        SUB_SOUNDS,
        SUB_WORDS,
        FLAG_REMOVE,
        FLAG_CHECK,
    ];
    for name in names {
        assert!(message.contains(name), "usage message missing {name}");
    }
}

#[test]
fn release_and_the_parts_list_parse() {
    let step = |s| Ok(Command::Release(s));
    assert_eq!(parse(&args(&["sbom"])), Ok(Command::Sbom));
    assert_eq!(
        parse(&args(&["release", "tag", "v1.0.0"])),
        step(ReleaseStep::Tag("v1.0.0".into()))
    );
    assert_eq!(
        parse(&args(&["release", "files"])),
        step(ReleaseStep::Files)
    );
    assert_eq!(
        parse(&args(&["release", "notes"])),
        step(ReleaseStep::Notes)
    );
    assert_eq!(
        parse(&args(&["release", "newest"])),
        step(ReleaseStep::Newest)
    );
    for bad in [
        &["sbom", "x"][..],
        &["release"],
        &["release", "tag"],
        &["release", "tag", ""],
        &["release", "tag", "--x"],
        &["release", "files", "x"],
        &["release", "draft"],
    ] {
        assert_eq!(parse(&args(bad)), Err(UsageError), "{bad:?}");
    }
    let usage = UsageError.to_string();
    for said in ["sbom", "release tag <tag>", "release newest"] {
        assert!(usage.contains(said), "{said}");
    }
}
