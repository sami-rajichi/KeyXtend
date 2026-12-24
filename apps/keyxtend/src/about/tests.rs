use super::*;
use kx_platform_fake::FakeWebLink;
use kx_test_support::tempdir::TempDir;
use toml::Value;

/// The root manifest, which holds the version, the maker and the project's page.
const ROOT: &str = include_str!("../../../../Cargo.toml");

/// The text under `keys` of the root manifest.
fn said(keys: &[&str]) -> String {
    let root: Value = toml::from_str(ROOT).unwrap();
    let found = keys.iter().fold(&root, |at, key| &at[*key]);
    found.as_str().unwrap().to_owned()
}

#[test]
fn it_tells_the_workspaces_version_and_the_maker_its_programs_name() {
    let about = of(Path::new("app"), Arc::new(FakeWebLink::new()));
    let version = said(&["workspace", "package", "version"]);
    assert_eq!(about.unreleased, version == "0.0.0");
    assert_eq!(about.version, version);
    assert_eq!(about.maker, "Sami Rajichi");
    assert_eq!(
        about.maker,
        said(&["workspace", "metadata", "programs", "maker"])
    );
}

#[test]
fn each_button_opens_exactly_its_page_and_any_other_none() {
    let web = Arc::new(FakeWebLink::new());
    let about = of(Path::new("app"), web.clone());
    let want = [
        (Action::MakerPage, "https://github.com/sami-rajichi"),
        (Action::Website, "https://sami-rajichi.github.io/KeyXtend/"),
        (
            Action::ProblemPage,
            "https://github.com/sami-rajichi/KeyXtend/issues",
        ),
    ];
    for act in Action::ALL {
        let page = want.iter().find(|(a, _)| *a == act).map(|(_, at)| *at);
        assert_eq!(about.pages.address(act), page, "{act:?}");
        let opened = about.pages.open(act);
        assert_eq!(opened.is_ok(), page.is_some(), "{act:?}: {opened:?}");
    }
    let opened: Vec<String> = web.opened().iter().map(|l| l.expose().to_owned()).collect();
    assert_eq!(opened, want.map(|(_, at)| at));
}

#[test]
fn a_browser_that_refuses_says_so() {
    let web = Arc::new(FakeWebLink::new());
    web.set_error(Some(LinkError::Refused(5)));
    let about = of(Path::new("app"), web);
    let refused = about.pages.open(Action::Website);
    assert_eq!(refused, Err(LinkError::Refused(5)));
}

#[test]
fn the_parts_row_shows_only_beside_the_licences_folder() {
    let dir = TempDir::new("kx-about").unwrap();
    let hidden = || {
        let about = of(dir.path(), Arc::new(FakeWebLink::new()));
        hides(&about)
    };
    assert_eq!(hidden(), [(KERNEL, PARTS_ROW)]);
    std::fs::create_dir(dir.path().join(LICENCES_DIR)).unwrap();
    assert_eq!(hidden(), []);
}
