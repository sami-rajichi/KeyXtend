use super::super::{StageConfig, load, planned};
use super::*;
use crate::test_support::linux_config;
use crate::workspace::{self, metadata_json};

/// Linux's test settings with two icons of a theme and a desktop file.
fn config() -> StageConfig {
    let mut config = linux_config();
    config.linux.desktop = Some(Desktop {
        icons: "share/icons/hicolor".to_string(),
        entries: "share/applications".to_string(),
        files: vec!["packaging/a.desktop".to_string()],
        theme: Theme {
            from: "packaging/theme".to_string(),
            files: vec![
                "16x16/apps/a.png".to_string(),
                "scalable/apps/a.svg".to_string(),
            ],
        },
    });
    config
}

#[test]
fn each_file_goes_from_the_workspace_to_its_place_under_share_and_the_check_allows_it() {
    let config = config();
    let desktop = config.linux.desktop.as_ref().unwrap();
    let rel = |p: &str| join_rel(PathBuf::new(), p);
    let copies = desktop.plan(Path::new("root"));
    let first = Copy {
        from: rel("root/packaging/theme/16x16/apps/a.png"),
        to: rel("share/icons/hicolor/16x16/apps/a.png"),
    };
    let last = Copy {
        from: rel("root/packaging/a.desktop"),
        to: rel("share/applications/a.desktop"),
    };
    assert_eq!(copies.len(), 3);
    let ends = (copies.first(), copies.last());
    assert_eq!(ends, (Some(&first), Some(&last)));
    let listed = planned(&config).unwrap();
    assert!(copies.iter().all(|c| listed.contains(&c.to)), "{listed:?}");
}

#[test]
fn a_folder_off_the_stage_or_a_file_off_the_workspace_is_refused() {
    let off = || "../share".to_string();
    let spoils: [fn(&mut Desktop, String); 3] = [
        |d, off| d.icons = off,
        |d, off| d.entries = off,
        |d, off| d.files.push(off),
    ];
    for spoil in spoils {
        let mut config = config();
        spoil(config.linux.desktop.as_mut().unwrap(), off());
        assert_eq!(config.validate(), Err(ConfigError::NotRelative("desktop")));
    }
}

#[test]
fn the_projects_stage_carries_both_desktop_files_and_every_icon_made_for_linux() {
    let json = metadata_json().unwrap();
    let (root, _) = workspace::root_and_section::<serde_json::Value>(&json, "stage").unwrap();
    let config = load(&json).unwrap();
    let desktop = config.linux.desktop.as_ref().unwrap();
    let copies = desktop.plan(&root);
    assert!(copies.iter().all(|c| c.from.is_file()), "{copies:?}");
    let icons = paths::files(&join_rel(root, &desktop.theme.from)).unwrap();
    assert_eq!((desktop.files.len(), copies.len()), (2, icons.len() + 2));
    assert_eq!(
        config.windows.desktop, None,
        "Windows takes its icons from the programs"
    );
}
