use super::*;
use crate::config::ConfigError;
use crate::test_support::{devtools_config, fake_env, stage_config};

/// `path` as an absolute path of the system this runs on.
fn at(path: &str) -> PathBuf {
    let root = if cfg!(windows) { "C:\\" } else { "/" };
    paths::join_rel(PathBuf::from(root), path)
}

/// The settings of a workspace in the home folder.
fn setup() -> DevSetup {
    DevSetup {
        root: at("users/kim/ws"),
        target: at("users/kim/ws/target"),
        config: devtools_config(),
    }
}

/// The folders found with `pairs` as the environment, each as its word and path, on a PC without short names.
fn found(pairs: Vec<(&'static str, PathBuf)>) -> Result<Private, DevError> {
    Private::find(&setup(), &stage_config(), fake_env(pairs), |_| Ok(None))
}

/// The usual environment: a home, a cargo folder outside it, and qmake in Qt's `bin`.
fn usual() -> Vec<(&'static str, PathBuf)> {
    vec![
        ("HOME", at("users/kim")),
        ("CARGO_HOME", at("dev/cargo")),
        ("QMAKE", at("dev/qt6/bin/qmake")),
        ("USER", PathBuf::from("kim-login")),
    ]
}

/// The private folders the usual environment gives.
fn private() -> Private {
    found(usual()).unwrap()
}

#[test]
fn every_folder_is_found_the_widest_first() {
    let folders = private().folders;
    let place = |word: &str, path: &str| {
        let wanted = |f: &Folder| f.word == word && f.path == at(path);
        folders.iter().position(wanted).expect(word)
    };
    assert!(place("home", "users/kim") < place("keyxtend", "users/kim/ws"));
    assert!(place("keyxtend", "users/kim/ws") < place("target", "users/kim/ws/target"));
    assert!(place("cargo", "dev/cargo") < folders.len() && place("qt", "dev/qt6") < folders.len());
    assert_eq!(folders.len(), 5, "{folders:?}");
}

/// The texts of the names in `private` that `word` stands for.
fn named(private: &Private, word: &str) -> Vec<String> {
    let names = private.names.iter().filter(|n| n.word == word);
    names.map(|n| n.text.clone()).collect()
}

#[test]
fn both_the_login_and_the_home_folders_name_count_as_the_user() {
    assert_eq!(named(&private(), "user"), ["kim-login", "kim"]);
    assert!(
        private()
            .names
            .iter()
            .all(|n| n.folder == (n.word == "user"))
    );
}

#[test]
fn only_the_home_folder_is_personal() {
    let personal: Vec<String> = private()
        .folders
        .iter()
        .filter(|f| f.personal)
        .map(|f| f.word.clone())
        .collect();
    assert_eq!(personal, ["home"]);
}

#[test]
fn the_pcs_name_comes_from_its_variables_and_from_its_file() {
    let dir = crate::test_support::TempDir::new("pc-name");
    let file = dir.path().join("hostname");
    std::fs::write(&file, "kim-box\n").unwrap();
    let mut config = stage_config();
    config.private.pc_file = Some(paths::text(&file));
    let mut pairs = usual();
    pairs.push(("COMPUTERNAME", PathBuf::from("KIM-PC")));
    let private = Private::find(&setup(), &config, fake_env(pairs), |_| Ok(None)).unwrap();
    assert_eq!(named(&private, "pc"), ["KIM-PC", "kim-box"]);
    config.private.pc_file = Some(paths::text(&dir.path().join("none")));
    let private = Private::find(&setup(), &config, fake_env(usual()), |_| Ok(None)).unwrap();
    assert!(named(&private, "pc").is_empty(), "no name, nothing to find");
}

#[test]
fn a_home_folders_short_name_is_the_home_too() {
    let short = |f: &Path| Ok((f == at("users/kim")).then(|| at("users/KIM~1")));
    let private = Private::find(&setup(), &stage_config(), fake_env(usual()), short).unwrap();
    let homes = private
        .folders
        .iter()
        .filter(|f| f.personal && f.word == "home");
    let homes: Vec<&PathBuf> = homes.map(|f| &f.path).collect();
    assert_eq!(homes, [&at("users/kim"), &at("users/KIM~1")]);
    let failed = Private::find(&setup(), &stage_config(), fake_env(usual()), |_| {
        Err(DevError::Io("no".to_string()))
    });
    assert_eq!(
        failed,
        Err(DevError::Io("no".to_string())),
        "an unread name fails"
    );
}

#[test]
fn without_a_home_folder_nothing_can_be_checked() {
    let no_home = || Err(DevError::MissingEnv("USERPROFILE".to_string()));
    assert_eq!(found(Vec::new()), no_home());
    assert_eq!(found(vec![("HOME", PathBuf::from("kim"))]), no_home());
    assert_eq!(found(vec![("HOME", at(""))]), no_home(), "the disk's root");
}

#[test]
fn a_folder_two_variables_name_counts_once_and_a_relative_one_never() {
    let mut pairs = usual();
    pairs.push(("USERPROFILE", at("users/kim")));
    pairs.push(("RUSTUP_HOME", PathBuf::from("rustup")));
    assert_eq!(found(pairs).unwrap(), private());
}

#[test]
fn rust_takes_the_narrowest_folder_last_as_its_last_match_counts() {
    let flags = private().rust_flags();
    let maps: Vec<&String> = flags.iter().skip(1).step_by(2).collect();
    assert!(flags.iter().step_by(2).all(|f| f == REMAP), "{flags:?}");
    let target = format!("{}=target", paths::text(&at("users/kim/ws/target")));
    let home = format!("{}=home", paths::text(&at("users/kim")));
    let place = |map: &String| maps.iter().position(|m| *m == map).expect("a flag");
    assert!(place(&home) < place(&target));
    assert_eq!(maps.len(), 5);
}

#[test]
fn the_cpp_flags_follow_the_order_their_compiler_counts_in() {
    let flag = |flag: &str, first| CppFlag {
        flag: flag.to_string(),
        first,
        vars: vec!["CFLAGS".to_string()],
        spaces: false,
    };
    let private = private();
    let slashed = |path: &str| paths::text(&at(path)).replace('\\', "/");
    let last = private.cpp_flags(&flag("-map={from}={to}", false));
    assert!(last.ends_with(&format!("-map={}=target", slashed("users/kim/ws/target"))));
    let first = private.cpp_flags(&flag("/trim:{from}/", true));
    let target = format!("/trim:{}/ ", slashed("users/kim/ws/target"));
    assert!(first.starts_with(&target), "{first}");
    assert_eq!(first.split(' ').count(), 5);
}

#[test]
fn a_folder_with_a_space_keeps_its_cpp_flag_only_where_the_compiler_reads_quotes() {
    let private = Private {
        folders: vec![Folder {
            word: "home".to_string(),
            path: at("users/kim lee"),
            personal: true,
        }],
        names: Vec::new(),
    };
    let flag = |spaces| CppFlag {
        flag: "/trim:\"{from}/\"".to_string(),
        first: true,
        vars: vec!["CL".to_string()],
        spaces,
    };
    let slashed = paths::text(&at("users/kim lee")).replace('\\', "/");
    assert_eq!(
        private.cpp_flags(&flag(true)),
        format!("/trim:\"{slashed}/\"")
    );
    assert_eq!(
        private.cpp_flags(&flag(false)),
        "",
        "a split folder would break the build"
    );
    assert_eq!(private.rust_flags().len(), 2);
}

/// The error the private settings give after `change`.
fn invalid(change: impl FnOnce(&mut PrivateConfig)) -> Result<(), ConfigError> {
    let mut config = stage_config();
    change(&mut config.private);
    config.validate()
}

#[test]
fn the_settings_name_a_plain_folder_every_variable_and_plain_words() {
    let blank = || " ".to_string();
    assert_eq!(
        invalid(|p| p.build_dir = "../ship".to_string()),
        Err(ConfigError::NotPlain("build_dir"))
    );
    assert_eq!(
        invalid(|p| p.home.clear()),
        Err(ConfigError::EmptyList("home"))
    );
    assert_eq!(
        invalid(|p| p.user = vec![blank()]),
        Err(ConfigError::EmptyValue("user"))
    );
    assert_eq!(
        invalid(|p| p.words.qt = "a/b".to_string()),
        Err(ConfigError::NotPlain("words"))
    );
    assert_eq!(
        invalid(|p| p.words.pc = blank()),
        Err(ConfigError::NotPlain("words"))
    );
    assert_eq!(
        invalid(|p| p.pc = vec![blank()]),
        Err(ConfigError::EmptyValue("pc"))
    );
    assert_eq!(
        invalid(|p| drop(p.short.insert("windows".to_string(), Vec::new()))),
        Err(ConfigError::EmptyList("short"))
    );
    assert_eq!(
        invalid(|p| drop(p.tools.insert(blank(), "X".to_string()))),
        Err(ConfigError::NotPlain("tools"))
    );
    assert_eq!(
        invalid(|p| drop(p.tools.insert("x".to_string(), blank()))),
        Err(ConfigError::EmptyValue("tools"))
    );
}

#[test]
fn every_cpp_flag_names_the_folder_it_replaces() {
    let (flag, vars) = ("/trim".to_string(), vec!["CL".to_string()]);
    let cpp = CppFlag {
        flag,
        first: true,
        vars,
        spaces: true,
    };
    assert_eq!(
        invalid(|p| drop(p.cpp.insert("windows".to_string(), cpp))),
        Err(ConfigError::EmptyValue("cpp"))
    );
}

#[test]
fn every_cpp_flag_goes_into_a_variable() {
    let cpp = CppFlag {
        flag: "/trim:{from}".to_string(),
        first: true,
        vars: Vec::new(),
        spaces: true,
    };
    assert_eq!(
        invalid(|p| drop(p.cpp.insert("windows".to_string(), cpp))),
        Err(ConfigError::EmptyList("vars"))
    );
}

/// The table's short-name command, as the workspace sets it.
#[cfg(windows)]
#[test]
fn the_tables_short_name_names_the_same_folder() {
    let json = crate::workspace::metadata_json().unwrap();
    let config = super::super::load(&json).unwrap();
    let long = PathBuf::from(std::env::var("ProgramFiles").unwrap());
    let short = short_name(&config.private, &long)
        .unwrap()
        .expect("Windows has one");
    let same = |p: &Path| std::fs::canonicalize(p).unwrap();
    assert_eq!(same(&short), same(&long), "{}", paths::text(&short));
}
