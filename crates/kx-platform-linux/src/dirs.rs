//! The folders on Linux: the program's folder, and the app folder in the XDG data home `dirs.toml` names.

/// Where Linux keeps per-user app data, which `LinuxPlatform::new` reads.
pub(crate) const TABLE: &str = include_str!("dirs.toml");

#[cfg(test)]
mod tests {
    use super::*;
    use kx_platform::HomeTable;
    use std::env;
    use std::ffi::OsString;
    use std::path::PathBuf;

    #[test]
    fn the_table_names_the_xdg_data_home_and_its_default() {
        let table = HomeTable::parse(TABLE).unwrap();
        let (home, xdg) = (env::temp_dir().join("home"), env::temp_dir().join("data"));
        let vars = |xdg: Option<PathBuf>| {
            let home = home.clone();
            move |name: &str| match name {
                "HOME" => Some(OsString::from(&home)),
                "XDG_DATA_HOME" => xdg.clone().map(OsString::from),
                _ => None,
            }
        };
        assert_eq!(table.folder(vars(Some(xdg.clone()))), Some(xdg));
        assert_eq!(
            table.folder(vars(None)),
            Some(home.join(".local").join("share"))
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_app_dirs_hold_this_program_and_the_app_folder_in_the_data_home() {
        use kx_platform::APP_DIR_NAME;
        let table = HomeTable::parse(TABLE).unwrap();
        let dirs = table.app_dirs().unwrap();
        assert_eq!(dirs.user_dir, table.current().unwrap().join(APP_DIR_NAME));
        let exe = env::current_exe().unwrap();
        assert_eq!(Some(dirs.exe_dir.as_path()), exe.parent());
    }
}
