//! The system table names a package for each library, and its base a version of each family in numbers; the real table
//! names the four families of the C and C++ runtimes, and CI builds on that base.

use super::*;
use crate::devtools::stage::StageConfig;
use crate::test_support::linux_config;

/// The CI workflow, whose Linux stage job names the base in its title and as its image.
const CI: &str = include_str!("../../../../../.github/workflows/ci.yml");
/// How that job begins in it.
const STAGE_JOB: &str = "  linux-stage:";
/// The start check, which names the staged program's place.
const START: &str = include_str!("../../../../../packaging/linux/ci/start.sh");

/// The repository's own stage settings.
fn real() -> StageConfig {
    crate::devtools::stage::load(&crate::workspace::metadata_json().unwrap()).unwrap()
}

/// The error the test Linux table gives after `change`.
fn invalid(change: impl FnOnce(&mut System, &mut Base)) -> Result<(), ConfigError> {
    let os = linux_config().linux;
    let (mut system, mut base) = (os.system, os.base.unwrap());
    change(&mut system, &mut base);
    validate(&system, Some(&base))
}

#[test]
fn every_library_is_a_plain_name_with_plain_packages() {
    assert_eq!(invalid(|_, _| ()), Ok(()));
    let empty = Err(ConfigError::EmptyList("system"));
    assert_eq!(invalid(|s, _| s.clear()), empty);
    let packages = |names: &[&str]| names.iter().map(ToString::to_string).collect::<Vec<_>>();
    let add = |lib: &'static str, names: &'static [&'static str]| {
        invalid(move |s, _| drop(s.insert(lib.to_string(), packages(names))))
    };
    let plain = Err(ConfigError::NotPlain("system"));
    assert_eq!(add("/usr/lib/libz.so.1", &["zlib1g"]), plain);
    assert_eq!(add("libz.so.1", &["zlib1g", "a/b"]), plain);
    let none = Err(ConfigError::Lacks("system", "a package for each library"));
    assert_eq!(add("libz.so.1", &[]), none);
}

#[test]
fn the_base_has_a_name_and_a_version_in_numbers_for_each_family() {
    let system = linux_config().linux.system;
    assert_eq!(
        validate(&system, None),
        Err(ConfigError::EmptyValue("base"))
    );
    assert_eq!(
        invalid(|_, b| b.name = " ".to_string()),
        Err(ConfigError::EmptyValue("base"))
    );
    assert_eq!(
        invalid(|_, b| b.newest.clear()),
        Err(ConfigError::EmptyList("base"))
    );
    let family = |name: &'static str, newest: &'static str| {
        invalid(move |_, b| drop(b.newest.insert(name.to_string(), newest.to_string())))
    };
    assert_eq!(family(" ", "2.35"), Err(ConfigError::BlankEntry("base")));
    for newest in ["", "2.", "two", "GLIBC_2.35", "2.35-1"] {
        let wrong = Err(ConfigError::Lacks("base", "dotted numbers"));
        assert_eq!(family("GLIBC", newest), wrong, "{newest}");
    }
    let named = |version: &'static str| invalid(move |_, b| b.named.push(version.to_string()));
    assert_eq!(named("GLIBC_ABI_TUNE"), Ok(()));
    for version in ["", "GLIBC", "GLIBC_", "GLIBC_2.4", "Qt_TUNE"] {
        let wrong = Err(ConfigError::Lacks("base", "words of its families"));
        assert_eq!(named(version), wrong, "{version}");
    }
}

#[test]
fn the_real_base_judges_the_c_and_the_cpp_runtimes_versions() {
    let base = real().linux.base.expect("the Linux table has a base");
    let families: Vec<&str> = base.newest.keys().map(String::as_str).collect();
    assert_eq!(families, ["CXXABI", "GCC", "GLIBC", "GLIBCXX"]);
}

#[test]
fn ci_builds_on_the_base_and_the_start_check_starts_the_tables_program() {
    let config = real();
    let base = config.linux.base.as_ref().unwrap().name.as_str();
    let job = CI.lines().skip_while(|l| *l != STAGE_JOB);
    let job: Vec<&str> = job.take_while(|l| !l.trim().is_empty()).collect();
    let value = |key: &str| job.iter().find_map(|l| l.strip_prefix(key));
    assert_eq!(
        value("    name: "),
        Some(format!("stage ({base})").as_str())
    );
    // An image is named by its system in lower case, then its version, then the digest that pins it.
    let image = format!("{}@", base.to_lowercase().replace(' ', ":"));
    let container = value("    container: ").unwrap();
    assert!(container.starts_with(&image), "{container} is not {image}");
    let bin = config.linux.layout.as_ref().unwrap().bin.as_str();
    let app = format!("APP={bin}/{}", config.app);
    assert!(START.lines().any(|l| l == app), "start.sh lacks {app}");
}
