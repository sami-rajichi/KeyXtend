//! The folders on macOS: the program's folder, and the app folder in the Application Support folder `dirs.toml` names.

use crate::MacPlatform;
use kx_platform::DirsError;

/// Where macOS keeps per-user app data.
const TABLE: &str = include_str!("dirs.toml");

/// The platform over this program's folders, its clock starting now.
///
/// # Errors
/// `DirsError` with its cause: the table does not parse, or a folder is unknown.
pub fn open() -> Result<MacPlatform, DirsError> {
    MacPlatform::from_table(TABLE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_platform::HomeTable;
    use std::env;
    use std::ffi::OsString;

    #[test]
    fn the_table_names_application_support_in_the_home_folder() {
        let table = HomeTable::parse(TABLE).unwrap();
        let home = env::temp_dir().join("home");
        let vars = |name: &str| (name == "HOME").then(|| OsString::from(&home));
        let want = home.join("Library").join("Application Support");
        assert_eq!(table.folder(vars), Some(want));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn it_opens_over_this_program_and_the_app_folder_in_application_support() {
        use kx_platform::{APP_DIR_NAME, Platform};
        let platform = open().unwrap();
        let support = HomeTable::parse(TABLE).unwrap().current().unwrap();
        assert_eq!(platform.dirs().user_dir, support.join(APP_DIR_NAME));
        let exe = env::current_exe().unwrap();
        assert_eq!(Some(platform.dirs().exe_dir.as_path()), exe.parent());
    }
}
