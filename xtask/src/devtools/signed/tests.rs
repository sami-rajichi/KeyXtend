use super::*;
use crate::devtools::uiaccess::switch::Refusal;
use crate::test_support::{TempDir, devtools_config};

const TP: &str = "0123456789ABCDEF0123456789ABCDEF01234567";
/// The app as Windows names it, on every system that tests this.
const APP: &str = "keyxtend.exe";

#[test]
fn sign_args_use_the_user_store_and_digest() {
    let args = sign_args(&devtools_config(), TP, Path::new("kb.exe"));
    let expected = ["sign", "/s", "My", "/sha1", TP, "/fd", "SHA256", "kb.exe"];
    assert_eq!(args, expected);
}

#[test]
fn only_top_level_exes_are_signed() {
    let dir = TempDir::new("exes");
    std::fs::create_dir_all(dir.path().join("sub")).unwrap();
    for file in ["a.exe", "B.EXE", "c.dll"] {
        std::fs::write(dir.path().join(file), b"").unwrap();
    }
    std::fs::write(dir.path().join("sub").join("d.exe"), b"").unwrap();
    let found = exes(dir.path()).unwrap();
    assert_eq!(
        found,
        vec![dir.path().join("B.EXE"), dir.path().join("a.exe")]
    );
}

#[test]
fn a_folder_without_programs_is_refused() {
    let dir = TempDir::new("no-exe");
    std::fs::write(dir.path().join("c.dll"), b"").unwrap();
    assert!(matches!(
        exes(dir.path()),
        Err(DevError::Stage(StageError::NoExe(_)))
    ));
}

/// A folder holding the app and a tool, beside where its copy goes.
fn build(label: &str, app: &[u8]) -> (TempDir, PathBuf, PathBuf) {
    let dir = TempDir::new(label);
    let (source, copy) = (dir.path().join("stage"), dir.path().join("signed"));
    std::fs::create_dir_all(source.join("sub")).unwrap();
    std::fs::write(source.join(APP), app).unwrap();
    std::fs::write(source.join("tool.exe"), uiaccess::program(false)).unwrap();
    std::fs::write(source.join("sub").join("a.dll"), b"a").unwrap();
    (dir, source, copy)
}

/// Every file under `folder` with its bytes.
fn held(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let read = |f: PathBuf| (f.clone(), std::fs::read(folder.join(f)).unwrap());
    let files = paths::files(folder).unwrap();
    files.into_iter().map(read).collect()
}

/// A refusal to sign.
fn no() -> DevError {
    let (step, detail) = ("sign".to_string(), "no".to_string());
    DevError::Failed { step, detail }
}

#[test]
fn the_copy_is_switched_then_sealed_and_its_source_stays() {
    let (_dir, source, copy) = build("signed", &uiaccess::program(false));
    let before = held(&source);
    let sealed = std::cell::RefCell::new(Vec::new());
    let seal = |exe: &Path| {
        assert!(std::fs::read(copy.join(APP)).unwrap() == uiaccess::program(true));
        sealed.borrow_mut().push(exe.to_path_buf());
        Ok(())
    };
    assert_eq!(make(&source, &copy, APP, seal), Ok(()));
    assert_eq!(sealed.into_inner(), [copy.join(APP), copy.join("tool.exe")]);
    assert!(held(&source) == before, "the stage stays");
    let mut want = before;
    want[0].1 = uiaccess::program(true);
    assert!(held(&copy) == want, "only the app asks, and all is copied");
}

#[test]
fn a_copy_that_an_earlier_stop_left_goes_first() {
    let (_dir, source, copy) = build("signed-left", &uiaccess::program(false));
    own::begin(&copy, [PathBuf::from("old.exe")].iter()).unwrap();
    std::fs::create_dir_all(&copy).unwrap();
    std::fs::write(copy.join("old.exe"), b"old").unwrap();
    assert_eq!(make(&source, &copy, APP, |_| Ok(())), Ok(()));
    assert!(!copy.join("old.exe").exists());
}

#[test]
fn a_folder_this_tool_did_not_make_is_never_emptied() {
    let (_dir, source, copy) = build("signed-foreign", &uiaccess::program(false));
    let letter = copy.join("letter.txt");
    std::fs::create_dir_all(&copy).unwrap();
    std::fs::write(&letter, b"mine").unwrap();
    let refused = DevError::Foreign(paths::text(&letter));
    assert_eq!(make(&source, &copy, APP, |_| Ok(())), Err(refused));
    assert_eq!(std::fs::read(&letter).unwrap(), b"mine");
}

#[test]
fn a_failed_signature_leaves_no_copy_and_the_source_as_it_was() {
    let (_dir, source, copy) = build("signed-no", &uiaccess::program(false));
    let before = held(&source);
    assert_eq!(make(&source, &copy, APP, |_| Err(no())), Err(no()));
    assert!(!copy.exists());
    assert_eq!(held(&source), before);
}

#[test]
fn a_program_that_does_not_take_the_switch_is_never_sealed() {
    let (_dir, source, copy) = build("signed-unpinned", &uiaccess::unpinned());
    let exe = APP.to_string();
    let sealed = make(&source, &copy, APP, |_| panic!("sealed"));
    let why = Refusal::Unpinned;
    assert_eq!(sealed, Err(StageError::UiAccess { exe, why }.into()));
    assert!(!copy.exists());
}

#[test]
fn a_folder_without_the_app_is_copied_and_sealed_as_it_is() {
    let (_dir, source, copy) = build("signed-tool", b"");
    std::fs::remove_file(source.join(APP)).unwrap();
    assert_eq!(make(&source, &copy, APP, |_| Ok(())), Ok(()));
    assert_eq!(held(&copy), held(&source));
}

#[test]
fn a_source_around_its_own_copy_is_refused_before_anything_goes() {
    let (_dir, source, _) = build("signed-over", &uiaccess::program(false));
    let before = held(&source);
    for copy in [source.clone(), source.join("sub")] {
        let made = make(&source, &copy, APP, |_| Ok(()));
        assert!(matches!(made, Err(DevError::Overlap(_))), "{made:?}");
    }
    assert_eq!(held(&source), before);
}
