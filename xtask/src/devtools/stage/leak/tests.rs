use super::super::private::{Folder, Name};
use super::*;
use crate::test_support::TempDir;

/// One folder of the PC, under `word`; `personal` if only a program we build could hold it.
fn folder(word: &str, path: &str, personal: bool) -> Folder {
    Folder {
        word: word.to_string(),
        path: PathBuf::from(path),
        personal,
    }
}

/// A PC `KIM-PC` whose user `Kim` keeps the workspace on another disk.
fn pc() -> Private {
    let name = |word: &str, text: &str, folder| Name {
        word: word.to_string(),
        text: text.to_string(),
        folder,
    };
    Private {
        folders: vec![
            folder("home", r"C:\Users\Kim", true),
            folder("keyxtend", r"D:\Work\KeyXtend", false),
        ],
        names: vec![name("login", "Kim", true), name("pc", "KIM-PC", false)],
    }
}

/// `text` as UTF-16LE.
fn wide(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

/// `text` inside other bytes, `skip` of them before it.
fn planted(skip: usize, text: &[u8]) -> Vec<u8> {
    [&vec![0xFF; skip], text, &[0, 0, 0xFF, 1]].concat()
}

/// The first text in `bytes` that names something of `private`.
fn find(bytes: &[u8], private: &Private) -> Option<Leak> {
    Search::new(private, true).first(bytes)
}

/// The word of what is found in `bytes`.
fn word(bytes: &[u8]) -> Option<String> {
    find(bytes, &pc()).map(|l| l.word)
}

#[test]
fn a_planted_path_is_found_in_utf8_and_in_utf16_at_any_place() {
    let path = r"D:\Work\KeyXtend\crates\kx-ui\src\lib.rs";
    for skip in 0..3 {
        for text in [path.as_bytes().to_vec(), wide(path)] {
            let leak = find(&planted(skip, &text), &pc()).expect("the path is seen");
            assert_eq!((leak.word.as_str(), leak.text.as_str()), ("keyxtend", path));
        }
    }
}

#[test]
fn neither_case_nor_separators_hide_a_path() {
    for path in [
        "d:/work/keyxtend/x.h",
        r"D:\\Work\\KeyXtend\\x.h",
        r"\\?\D:\Work/KeyXtend",
        "file:///D:/Work/KeyXtend/x.h",
    ] {
        assert_eq!(word(path.as_bytes()).as_deref(), Some("keyxtend"), "{path}");
        assert_eq!(word(&wide(path)).as_deref(), Some("keyxtend"), "{path}");
    }
}

#[test]
fn a_path_at_the_end_or_against_the_next_text_is_found() {
    assert_eq!(word(br"C:\Users\Kim").as_deref(), Some("home"));
    assert_eq!(
        word(br"C:\Users\Kimcould not read").as_deref(),
        Some("home")
    );
}

#[test]
fn the_user_name_counts_only_as_a_folder_under_the_tables_word() {
    assert_eq!(word(br"E:\backup\kim\x").as_deref(), Some("login"));
    assert_eq!(word(&wide("/mnt/Kim/x")).as_deref(), Some("login"));
    assert_eq!(word(b"Kim wrote a key; kimchi\\x"), None);
}

#[test]
fn other_texts_and_an_empty_file_pass() {
    assert_eq!(word(b""), None);
    assert_eq!(word(br"C:\Users\qt\work\qt\qtbase"), None);
    assert_eq!(word(b"keyxtend/crates/kx-ui/src/lib.rs"), None);
    assert_eq!(word(br"D:\Work\KeyXten"), None);
}

#[test]
fn a_name_beyond_ascii_is_found_in_both_texts() {
    let private = Private {
        folders: vec![folder("home", "/home/زينب", true)],
        names: Vec::new(),
    };
    for text in ["/home/زينب/x".as_bytes().to_vec(), wide("/home/زينب/x")] {
        assert!(find(&text, &private).is_some());
    }
}

#[test]
fn the_shown_text_is_cut_and_stays_on_one_line() {
    let long = format!("D:\\Work\\KeyXtend\\{}", "x".repeat(500));
    let shown = find(long.as_bytes(), &pc()).unwrap().text;
    assert!(shown.len() <= SHOWN, "{}", shown.len());
    let lines = find(b"D:\\Work\\KeyXtend\\a\nb", &pc()).unwrap().text;
    assert_eq!(lines, r"D:\Work\KeyXtend\a");
}

#[test]
fn the_refusal_names_the_file_and_the_folder() {
    let dir = TempDir::new("leak");
    std::fs::write(dir.path().join("a.dll"), b"clean").unwrap();
    std::fs::write(dir.path().join("b.dll"), br"x D:\Work\KeyXtend\y").unwrap();
    let qt = [PathBuf::from("B.dll")];
    assert_eq!(
        refuse(dir.path(), &qt, &[], &pc()),
        Ok(()),
        "others built it"
    );
    let refused = refuse(dir.path(), &[], &[], &pc()).unwrap_err();
    let text = refused.to_string();
    for part in ["b.dll", "keyxtend", r"D:\Work\KeyXtend\y"] {
        assert!(text.contains(part), "{text}");
    }
    assert!(!text.contains('\n'), "{text}");
}

#[test]
fn a_drive_path_is_found_in_its_msys_form_too() {
    for path in [
        "/d/Work/KeyXtend/x.h",
        "/mnt/d/work/keyxtend",
        r"\c\users\kim\x",
    ] {
        assert!(word(path.as_bytes()).is_some(), "{path}");
        assert!(word(&wide(path)).is_some(), "{path}");
    }
    assert_eq!(word(b"/x/Work/KeyXtend/x.h"), None, "another disk");
}

#[test]
fn the_pcs_name_counts_only_as_a_whole_name() {
    for text in ["built on KIM-PC.", r"\\kim-pc\share", "KIM-PC"] {
        assert_eq!(word(text.as_bytes()).as_deref(), Some("pc"), "{text}");
        assert_eq!(word(&wide(text)).as_deref(), Some("pc"), "{text}");
    }
    for text in ["XKIM-PC", "KIM-PC2", "KIM-PC_x", "my-kim-pc"] {
        assert_eq!(word(text.as_bytes()), None, "{text}");
    }
}

/// A stage with `text` in the notice `licenses/x.txt` and in the program `bin/app`.
fn notice_and_program(text: &[u8]) -> (TempDir, [PathBuf; 2]) {
    let dir = TempDir::new("leak-kinds");
    let files = [PathBuf::from("licenses/x.txt"), PathBuf::from("bin/app")];
    for file in &files {
        let at = dir.path().join(file);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    (dir, files)
}

#[test]
fn a_user_name_in_a_text_of_others_passes_but_never_in_a_program_we_build() {
    let runner = Private {
        folders: vec![folder("home", "/home/runner", true)],
        names: vec![Name {
            word: "user".to_string(),
            text: "runner".to_string(),
            folder: true,
        }],
    };
    let text = b"Code in ssl/test/runner/ is derived from the Go standard library";
    let (dir, [_, program]) = notice_and_program(text);
    let built = [program];
    let refused = refuse(dir.path(), &[], &built, &runner)
        .unwrap_err()
        .to_string();
    assert!(
        refused.contains("app") && refused.contains("user"),
        "{refused}"
    );
    std::fs::remove_file(dir.path().join(&built[0])).unwrap();
    assert_eq!(refuse(dir.path(), &[], &built, &runner), Ok(()), "a notice");
}

#[test]
fn the_home_folder_counts_only_in_what_we_build_and_every_other_folder_everywhere() {
    let (dir, [_, program]) = notice_and_program(br"x C:\Users\Kim\y");
    let built = [program];
    let refused = refuse(dir.path(), &[], &built, &pc())
        .unwrap_err()
        .to_string();
    assert!(
        refused.contains("app") && !refused.contains("x.txt"),
        "{refused}"
    );
    let (dir, [_, program]) = notice_and_program(br"x D:\Work\KeyXtend\y");
    std::fs::remove_file(dir.path().join(&program)).unwrap();
    let refused = refuse(dir.path(), &[], &[program], &pc())
        .unwrap_err()
        .to_string();
    assert!(refused.contains("x.txt"), "{refused}");
}

/// GitHub's containers call the home `/github/home`, so the person's name there is the very word that stands for a home.
#[test]
fn a_home_that_is_named_home_is_found_and_the_word_for_it_is_not() {
    let there = Private {
        folders: vec![folder("home", "/github/home", true)],
        names: vec![Name {
            word: "user".to_string(),
            text: "home".to_string(),
            folder: true,
        }],
    };
    let found = |text: &str| find(text.as_bytes(), &there).map(|l| l.word);
    assert_eq!(found("/github/home/.cargo/a.rs").as_deref(), Some("home"));
    assert_eq!(found("/home/kim/a.rs").as_deref(), Some("user"));
    for good in [
        "home/.cargo/registry/src/a.rs",
        "home/.rustup/b.rs",
        "/usr/homes/c",
    ] {
        assert_eq!(found(good), None, "{good}");
    }
}
