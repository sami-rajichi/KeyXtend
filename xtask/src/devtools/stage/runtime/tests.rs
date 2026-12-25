use super::*;
use crate::devtools::stage::{StageConfig, bare_image};
use crate::test_support::{TempDir, fake_env, stage_config};

/// The test settings' runtime.
fn runtime() -> Runtime {
    stage_config().windows.runtime.unwrap()
}

/// A made-up Visual Studio whose default runtime is `version`, with the libraries of `sets` in it.
fn studio(label: &str, version: &str, sets: &[&str]) -> TempDir {
    let dir = TempDir::new(label);
    let write = |rel: &str, bytes: &str| {
        let path = paths::join_rel(dir.path().to_path_buf(), rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    };
    write("Build/version.txt", &format!("{version}\r\n"));
    for set in sets {
        write(&format!("Redist/{version}/x64/{set}/msvcp140.dll"), "");
    }
    dir
}

#[test]
fn the_libraries_come_from_the_version_visual_studio_names() {
    let studio = studio(
        "vs",
        "14.44.1",
        &["Microsoft.VC143.CRT", "Microsoft.VC143.OpenMP"],
    );
    let rel = "Redist/14.44.1/x64/Microsoft.VC143.CRT";
    let want = paths::join_rel(studio.path().to_path_buf(), rel);
    assert_eq!(runtime().place(studio.path()), Ok(want));
    assert_eq!(runtime().version_in(studio.path()), Ok("14.44.1".into()));
}

#[test]
fn a_visual_studio_without_the_runtime_is_named() {
    for (label, version, sets) in [
        ("vs-none", "14.44.1", &["Microsoft.VC143.OpenMP"][..]),
        ("vs-up", "../x", &["Microsoft.VC143.CRT"][..]),
        ("vs-empty", "", &[][..]),
    ] {
        let studio = studio(label, version, sets);
        let gone = StageError::NoRuntime(paths::text(studio.path()));
        assert_eq!(runtime().place(studio.path()), Err(gone.into()), "{label}");
    }
    let gone = TempDir::new("vs-gone");
    assert!(runtime().place(gone.path()).is_err());
}

#[test]
fn the_finders_folder_must_be_named_by_the_environment() {
    let missing = Err(DevError::MissingEnv("ProgramFiles(x86)".to_string()));
    assert_eq!(runtime().find(|_| None), missing);
    let relative = fake_env(vec![("ProgramFiles(x86)", PathBuf::from("x"))]);
    assert_eq!(runtime().find(relative), missing);
}

#[test]
fn the_plan_puts_each_library_beside_the_program() {
    let copies = runtime().plan(Path::new("crt"), Path::new(""));
    let names: Vec<PathBuf> = copies.iter().map(|c| c.to.clone()).collect();
    assert_eq!(
        names,
        ["msvcp140.dll", "vcruntime140.dll"].map(PathBuf::from)
    );
    assert_eq!(copies[0].from, Path::new("crt").join("msvcp140.dll"));
}

#[test]
fn every_name_of_the_family_is_the_runtimes_in_any_letter_case() {
    let runtime = runtime();
    for lib in [
        "VCRUNTIME140.dll",
        "vcruntime140_1.dll",
        "MSVCP140_ATOMIC_WAIT.dll",
    ] {
        assert!(runtime.owns(lib), "{lib}");
    }
    for lib in ["msvcp_win.dll", "ucrtbase.dll", "kernel32.dll"] {
        assert!(!runtime.owns(lib), "{lib} is Windows' own");
    }
}

/// A folder of bare images, each built with a toolset of version 14.`minor`.
fn built(label: &str, files: &[(&str, u8)]) -> (TempDir, Vec<PathBuf>) {
    let dir = TempDir::new(label);
    for (name, minor) in files {
        let mut image = bare_image();
        let at = u32_at(&image, PE_AT).unwrap() as usize + PE_MAGIC.len() + COFF_LEN + 2;
        image[at..at + 2].copy_from_slice(&[14, *minor]);
        std::fs::write(dir.path().join(name), image).unwrap();
    }
    let names = files.iter().map(|(name, _)| PathBuf::from(name)).collect();
    (dir, names)
}

#[test]
fn a_file_of_a_newer_toolset_than_the_runtime_is_named() {
    let (dir, files) = built(
        "crt-old",
        &[
            ("a.dll", 43),
            ("msvcp140.dll", 44),
            ("q.dll", 45),
            ("vcruntime140.dll", 42),
        ],
    );
    let behind = runtime()
        .behind(dir.path(), &files)
        .expect("q.dll is newer");
    assert_eq!(
        (behind.by.as_str(), behind.built, behind.runtime),
        ("q.dll", (14, 45), (14, 42))
    );
    let text = behind.to_string();
    assert!(
        text.contains("q.dll") && text.contains("14.45") && text.contains("14.42"),
        "{text}"
    );
}

#[test]
fn a_runtime_as_new_as_every_file_is_fine() {
    let (dir, mut files) = built("crt-new", &[("a.dll", 42), ("vcruntime140.dll", 44)]);
    files.push(PathBuf::from("notes.txt"));
    std::fs::write(dir.path().join("notes.txt"), b"MZ").unwrap();
    assert_eq!(runtime().behind(dir.path(), &files), None);
    assert_eq!(
        runtime().behind(dir.path(), &files[..1]),
        None,
        "no runtime staged"
    );
}

/// The error the settings give after `change`.
fn invalid(change: impl FnOnce(&mut Runtime)) -> Result<(), ConfigError> {
    let mut config: StageConfig = stage_config();
    change(config.windows.runtime.as_mut().unwrap());
    config.validate()
}

#[test]
fn the_settings_must_name_plain_libraries_of_the_family_and_relative_places() {
    assert_eq!(
        invalid(|r| r.libs.clear()),
        Err(ConfigError::EmptyList("runtime"))
    );
    let foreign = |r: &mut Runtime| r.libs.push("ucrtbase.dll".to_string());
    assert_eq!(
        invalid(foreign),
        Err(ConfigError::NotListed("runtime", "family"))
    );
    let up = |r: &mut Runtime| r.libs.push("../msvcp140.dll".to_string());
    assert_eq!(invalid(up), Err(ConfigError::NotPlain("runtime")));
    let blank = |r: &mut Runtime| r.family.push(" ".to_string());
    assert_eq!(invalid(blank), Err(ConfigError::EmptyValue("family")));
    let far = |r: &mut Runtime| r.finder = "C:/vswhere.exe".to_string();
    assert_eq!(invalid(far), Err(ConfigError::NotRelative("runtime")));
    let unnamed = |r: &mut Runtime| r.finder_env = String::new();
    assert_eq!(invalid(unnamed), Err(ConfigError::EmptyValue("finder_env")));
}

/// The shipped settings' runtime.
fn shipped() -> Runtime {
    let json = crate::workspace::metadata_json().unwrap();
    super::super::load(&json).unwrap().windows.runtime.unwrap()
}

/// What `runtime`'s finder finds on this PC; `None` when it answers that no such Visual Studio is there.
#[cfg(windows)]
fn found(runtime: &Runtime) -> Option<PathBuf> {
    let nothing = DevError::from(StageError::NoRuntime(String::new()));
    match runtime.find(|key| std::env::var(key).ok()) {
        Err(e) if e == nothing => None,
        found => Some(found.unwrap()),
    }
}

/// A PC without Visual Studio 2022, as GitHub's `windows-latest`, has nothing to look at here. The job `stage (Windows
/// Server 2022)` and the release make the real stage on a machine that has it.
#[cfg(windows)]
#[test]
fn visual_studios_own_finder_leads_to_every_library_that_ships() {
    let runtime = shipped();
    let Some(from) = found(&runtime) else {
        println!("no Visual Studio 2022 is on this PC, so its libraries were not looked at");
        return;
    };
    for lib in &runtime.libs {
        assert!(from.join(lib).is_file(), "{lib} in {}", paths::text(&from));
    }
}

#[cfg(windows)]
#[test]
fn the_finder_answers_with_nothing_where_no_such_visual_studio_is() {
    let mut runtime = shipped();
    let range = runtime.ask.iter_mut().find(|a| a.starts_with('['));
    *range.unwrap() = "[1.0,2.0)".into();
    assert_eq!(found(&runtime), None);
}

#[test]
fn the_finder_takes_only_the_visual_studio_whose_terms_we_recorded() {
    let runtime = shipped();
    let range = runtime.ask.iter().skip_while(|a| *a != "-version").nth(1);
    assert_eq!(
        range.map(String::as_str),
        Some("[17.0,18.0)"),
        "Visual Studio 2022"
    );
    assert!(
        !runtime.ask.iter().any(|a| a == "-products"),
        "its three editions only"
    );
    let json = crate::workspace::metadata_json().unwrap();
    let root = crate::workspace::root(&json).unwrap();
    let terms = std::fs::read_to_string(root.join("THIRD_PARTY.md"));
    assert!(terms.unwrap().contains("terms of Visual Studio 2022"));
}
