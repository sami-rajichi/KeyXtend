use super::super::private::Folder;
use super::*;
use crate::test_support::{fake_env, stage_config};

/// The build of a PC with one private folder, in the target folder `target`.
fn ship(target: &str, env: impl Fn(&str) -> Option<String>) -> Ship {
    let private = Private {
        folders: vec![Folder {
            word: "home".to_string(),
            path: PathBuf::from("/home/it's \"kim\""),
            personal: true,
        }],
        names: Vec::new(),
    };
    Ship::new(&stage_config(), Path::new(target), &private, env).unwrap()
}

/// What `cmd` sets the variable `key` to, if it does.
fn set(cmd: &Command, key: &str) -> Option<String> {
    let mut envs = cmd.get_envs().filter(|(k, _)| *k == key);
    let (_, value) = envs.next()?;
    value.map(|v| v.to_string_lossy().into_owned())
}

#[test]
fn a_shipped_build_has_its_own_target_folder() {
    let ship = ship("target", |_| None);
    assert_eq!(ship.release(), Path::new("target").join("ship/release"));
    let cmd = ship.command("app", &["--features".to_string(), "x".to_string()]);
    let args: Vec<String> = cmd.get_args().map(|a| a.to_string_lossy().into()).collect();
    let head = ["build", "--release", "--locked", "--package", "app"];
    assert_eq!(args[..head.len()], head);
    assert_eq!(args[args.len() - 2..], ["--features", "x"]);
    let dir = args.iter().position(|a| a == "--target-dir").unwrap();
    assert_eq!(Path::new(&args[dir + 1]), Path::new("target").join("ship"));
}

#[test]
fn rustcs_flags_join_the_projects_own_whole() {
    let ship = ship("target", |_| None);
    let cmd = ship.command("app", &[]);
    let args: Vec<String> = cmd.get_args().map(|a| a.to_string_lossy().into()).collect();
    let config = args.iter().position(|a| a == "--config").unwrap();
    let read: toml::Table = args[config + 1].parse().expect("cargo reads TOML");
    let flags = &read["target"]["cfg(all())"]["rustflags"];
    let flags: Vec<&str> = flags
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|f| f.as_str())
        .collect();
    assert_eq!(flags, ["--remap-path-prefix", "/home/it's \"kim\"=home"]);
}

#[test]
fn flags_from_the_outside_never_replace_the_shipped_ones() {
    let cmd = ship("target", |_| None).command("app", &[]);
    for key in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"] {
        let removed = cmd.get_envs().any(|(k, v)| k == key && v.is_none());
        assert!(removed, "{key} would hide ours");
    }
}

#[test]
fn the_cpp_flags_follow_those_already_set() {
    let private = Private {
        folders: vec![Folder {
            word: "home".to_string(),
            path: PathBuf::from("/home/kim"),
            personal: true,
        }],
        names: Vec::new(),
    };
    let env = fake_env(vec![("CXXFLAGS", PathBuf::from("-O3"))]);
    let ship = Ship::new(&stage_config(), Path::new("target"), &private, env).unwrap();
    let cmd = ship.command("app", &[]);
    let (c, cxx) = (set(&cmd, "CFLAGS"), set(&cmd, "CXXFLAGS"));
    let (c, cxx) = (c.unwrap(), cxx.unwrap());
    assert!(c.contains("/home/kim") && !c.starts_with(' '), "{c}");
    assert_eq!(cxx, format!("-O3 {c}"));
}

#[test]
fn the_cpp_flags_go_into_the_variables_the_table_names() {
    let mut config = stage_config();
    for cpp in config.private.cpp.values_mut() {
        cpp.vars = vec!["CL".to_string()];
    }
    let private = Private {
        folders: vec![Folder {
            word: "home".to_string(),
            path: PathBuf::from("/home/kim"),
            personal: true,
        }],
        names: Vec::new(),
    };
    let ship = Ship::new(&config, Path::new("target"), &private, |_| None).unwrap();
    let cmd = ship.command("app", &[]);
    assert!(set(&cmd, "CL").is_some_and(|cl| cl.contains("/home/kim")));
    assert_eq!(set(&cmd, "CFLAGS"), None);
}
