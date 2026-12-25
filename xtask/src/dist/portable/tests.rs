//! Tests of the portable zip, from a small stage.

use super::*;
use crate::dist::zip::tests::read;
use crate::test_support::TempDir;

#[test]
fn the_zip_holds_the_stage_without_the_helper_and_an_empty_data_folder() {
    let dir = TempDir::new("portable");
    let stage = dir.path().join("keyxtend");
    let files: Vec<PathBuf> = ["keyxtend.exe", "keyxtend-setup.exe", r"qml/QtQuick/qmldir"]
        .iter()
        .map(PathBuf::from)
        .collect();
    for file in &files {
        let path = stage.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, file.to_string_lossy().as_bytes()).unwrap();
    }
    let made = dir.path().join("en.txt");
    std::fs::write(&made, "Agreement").unwrap();
    let agreements = [("en".to_owned(), made)];
    let p = Portable {
        stage: &stage,
        files: &files,
        helper: Path::new("keyxtend-setup.exe"),
        top: "KeyXtend-1.0.0-portable",
        agreements: &agreements,
        agreement_dir: "agreement",
    };
    let got = read(&make(&p, 6).unwrap());
    let names: Vec<&str> = got.iter().map(|(n, ..)| n.as_str()).collect();
    let want = [
        "KeyXtend-1.0.0-portable/keyxtend.exe",
        "KeyXtend-1.0.0-portable/qml/QtQuick/qmldir",
        "KeyXtend-1.0.0-portable/agreement/en.txt",
        "KeyXtend-1.0.0-portable/data/",
    ];
    assert_eq!(names, want);
    assert_eq!(got[2].2, b"Agreement");
}
