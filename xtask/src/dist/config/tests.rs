use super::*;

/// The shipped table, read from the root manifest.
pub(crate) fn shipped() -> DistConfig {
    let text = include_str!("../../../../Cargo.toml");
    let manifest: toml::Value = toml::from_str(text).unwrap();
    let dist = &manifest["workspace"]["metadata"]["dist"];
    dist.clone().try_into().unwrap()
}

#[test]
fn the_shipped_table_reads_and_checks() {
    assert_eq!(shipped().validate(), Ok(()));
}

/// Each change of `broken` to the shipped table is refused.
fn refused(broken: &[fn(&mut DistConfig)]) {
    for (n, change) in broken.iter().enumerate() {
        let mut config = shipped();
        change(&mut config);
        assert!(config.validate().is_err(), "change {n}");
    }
}

#[test]
fn a_one_command_that_cannot_serve_is_refused() {
    refused(&[
        |c| c.linux.install.script = "/install.sh".into(),
        |c| c.linux.install.parts.push("../turn.sh".into()),
        |c| c.linux.install.command = "curl {product} | sh".into(),
        |c| c.linux.install.command = "curl {script} -m {stall} {app}".into(),
        |c| c.linux.install.folder = "{product}-{arch}".into(),
        |c| c.linux.install.arch = "x86 64".into(),
        |c| c.linux.install.home = "../.local".into(),
        |c| c.linux.install.commands = "it's".into(),
        |c| c.linux.install.wait_s = 0,
        |c| c.linux.install.stall_s = 0,
        |c| c.linux.install.hold_s = 0,
        |c| c.linux.install.tries = 0,
        |c| c.linux.install.pause_s = 0,
    ]);
}

#[test]
fn a_table_that_cannot_serve_is_refused() {
    refused(&[
        |c| c.download = "releases/download/{tag}".into(),
        |c| c.download = "releases/download/{file}".into(),
        |c| c.windows.wizard.small.clear(),
        |c| c.windows.wizard.canvas = [200, 772],
        |c| c.out_dir = "../out".into(),
        |c| c.tag = "v".into(),
        |c| c.windows.installer = "KeyXtend-Setup".into(),
        |c| c.windows.portable.clone_from(&c.windows.installer),
        |c| c.windows.app_id = "{D3A62547-AA4E-4CBE-BC42-0E80A7A02366}".into(),
        |c| c.windows.helper.tries = 0,
        |c| c.languages.push("en".into()),
        |c| c.languages.push("de".into()),
        |c| c.windows.inno.compiler = r"bin\ISCC.exe".into(),
        |c| c.windows.pages.size = 160,
        |c| c.windows.pages.button = [120, 0],
        |c| c.windows.quit_calls = 0,
        |c| c.windows.other_folder = 7,
        |c| c.windows.inno.spawned.clear(),
        |c| c.windows.reasons.clear(),
        |c| c.windows.person.user = " ".into(),
        |c| c.linux.deb = "KeyXtend-amd64".into(),
        |c| c.linux.root = "/opt/keyxtend".into(),
        |c| c.linux.autostart = "../autostart".into(),
        |c| c.linux.mail = "a@b>, <c".into(),
        |c| c.linux.arch = "amd64\nDepends: x".into(),
        |c| c.linux.oldest.family.clear(),
        |c| c.linux.udev = "run/udev control".into(),
        |c| c.linux.developer = "keyxtend".into(),
    ]);
}

#[test]
fn a_releases_file_lies_under_its_tag() {
    assert_eq!(
        shipped().download("https://example.org/k", "1.0.0", "a.zip"),
        "https://example.org/k/releases/download/v1.0.0/a.zip"
    );
}

/// The processors' word and the maker's name each stand once in the table.
#[test]
fn the_debs_name_and_the_apps_are_made_of_the_tables_values() {
    let mut l = shipped().linux;
    l.arch = "arm64".into();
    assert_eq!(l.deb, "{product}-{version}-{arch}");
    assert_eq!(l.name("KeyXtend-1.0.0-{arch}"), "KeyXtend-1.0.0-arm64");
    assert_eq!(l.id("KeyXtend"), "io.github.sami_rajichi.KeyXtend");
}

#[test]
fn a_guid_is_five_groups_of_hex_digits() {
    assert!(is_guid("D3A62547-AA4E-4CBE-BC42-0E80A7A02366"));
    for bad in [
        "D3A62547AA4E4CBEBC420E80A7A02366",
        "D3A62547-AA4E-4CBE-BC42-0E80A7A0236G",
        "",
    ] {
        assert!(!is_guid(bad), "{bad}");
    }
}

#[test]
fn a_release_table_that_cannot_serve_is_refused() {
    refused(&[
        |c| c.release.out_dir = "/out".into(),
        |c| c.release.notes = "../notes.md".into(),
        |c| c.release.sbom = "{product}-{version}".into(),
        |c| c.release.sbom = "{product}-{system}".into(),
        |c| c.release.sbom = "a/{version}-{system}".into(),
        |c| c.release.out_dir.clone_from(&c.out_dir),
        |c| c.windows.inno.notice.licence.clear(),
    ]);
}
