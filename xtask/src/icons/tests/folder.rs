//! The check and the making of the files in a folder of their own.

use super::*;
use crate::test_support::{TempDir, make_dir_link};

/// A folder holding every file `config` makes, with those files.
fn filled(config: &IconsConfig) -> (TempDir, Vec<Made>) {
    let dir = TempDir::new("icons");
    let files = made::all(&repo(), config).unwrap();
    make(dir.path(), config, &files).unwrap();
    assert!(compare(dir.path(), config, &files).is_ok());
    (dir, files)
}

/// The project's settings with one size for Windows and one for Linux, which are drawn fast.
fn few() -> IconsConfig {
    let mut config = settings();
    config.windows.sizes = vec![16];
    config.linux.sizes = vec![16];
    config.macos.points = vec![16];
    config
}

/// The files to make again and those no icon makes, as `result` names them.
fn named(result: Result<(), IconError>) -> (Vec<String>, Vec<String>) {
    match result {
        Ok(()) => (Vec::new(), Vec::new()),
        Err(IconError::Wrong { stale, extra }) => (stale, extra),
        Err(err) => panic!("{err}"),
    }
}

/// Puts a file at `rel` under `dir`.
fn put(dir: &TempDir, rel: &str) {
    let path = join_rel(dir.path().to_path_buf(), rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "other").unwrap();
}

/// `frame` with its middle pixel, which every drawing fills, just past `tolerance`.
fn spoilt(mut frame: Frame, tolerance: u8) -> Frame {
    let side = usize::from(frame.px);
    let red = &mut frame.rgba[(side / 2 * side + side / 2) * frame::CHANNELS];
    let step = tolerance + 1;
    *red = red.checked_add(step).unwrap_or_else(|| *red - step);
    frame
}

#[test]
fn a_missing_and_a_changed_file_are_both_named() {
    let config = few();
    let (dir, files) = filled(&config);
    let [first, .., last] = files.as_slice() else {
        panic!("no files");
    };
    std::fs::remove_file(place(dir.path(), first)).unwrap();
    let svg = std::fs::read_to_string(place(dir.path(), last)).unwrap();
    std::fs::write(place(dir.path(), last), svg.replace(LETTER, "#FFFF00")).unwrap();
    let err = compare(dir.path(), &config, &files).unwrap_err();
    let text = err.to_string();
    assert!(text.contains("cargo xtask icons"), "{text}");
    assert!(!text.contains("by hand"), "{text}");
    let (stale, extra) = named(Err(err));
    assert_eq!((stale.len(), extra.len()), (2, 0), "{stale:?} {extra:?}");
    assert!(stale[0].starts_with(&first.rel) && stale[1].starts_with(&last.rel));
}

#[test]
fn one_changed_pixel_is_seen_in_every_kind_of_file() {
    let config = settings();
    let (tolerance, png_from) = (config.tolerance, config.windows.png_from);
    let points = &config.macos.points;
    for file in made::all(&repo(), &config).unwrap() {
        let bytes = file.bytes().unwrap();
        let ext = Path::new(&file.rel).extension().unwrap().to_str().unwrap();
        let frames = match ext {
            "ico" => ico::read(&bytes, png_from).unwrap(),
            "icns" => icns::read(points, &bytes).unwrap(),
            "png" => vec![Frame::from_png(&bytes).unwrap()],
            _ => continue,
        };
        // The first and last pictures take both forms an `.ico` and an `.icns` hold.
        for at in [0, frames.len() - 1] {
            let mut frames = frames.clone();
            frames[at] = spoilt(frames[at].clone(), tolerance);
            let changed = match ext {
                "ico" => ico::write(&frames, png_from),
                "icns" => icns::write(points, &frames),
                _ => frames[0].to_png(),
            };
            let seen = !file.holds(&changed.unwrap(), tolerance);
            assert!(seen, "{}: picture {at}", file.rel);
        }
    }
}

#[test]
fn a_file_no_icon_makes_is_named_and_still_there() {
    let config = few();
    let (dir, files) = filled(&config);
    let (windows, macos, linux) = (&config.windows.out, &config.macos.out, &config.linux.out);
    let extra = [
        format!("{windows}/OLD.ICO"),
        format!("{macos}/old.icns"),
        format!("{linux}/96x96/apps/keyxtend.png"),
        format!("{linux}/index.theme"),
    ];
    let others = [
        format!("{windows}/setup.txt"),
        format!("{windows}/art/wizard.ico"),
        format!("{macos}/old.ico"),
    ];
    extra.iter().chain(&others).for_each(|rel| put(&dir, rel));
    for result in [
        compare(dir.path(), &config, &files),
        make(dir.path(), &config, &files),
    ] {
        let err = result.unwrap_err();
        assert!(err.to_string().contains("by hand"), "{err}");
        assert_eq!(named(Err(err)), (Vec::new(), extra.to_vec()));
    }
    for rel in extra.iter().chain(&others) {
        let held = std::fs::read_to_string(dir.path().join(rel)).unwrap();
        assert_eq!(held, "other", "{rel}");
    }
}

#[test]
fn a_size_dropped_from_the_settings_names_its_files() {
    let mut config = few();
    config.linux.sizes = vec![16, 22];
    let (dir, _) = filled(&config);
    config.linux.sizes = vec![16];
    let files = made::all(&repo(), &config).unwrap();
    let (stale, extra) = named(make(dir.path(), &config, &files));
    assert_eq!((stale.len(), extra.len()), (0, config.made.len()));
    for rel in extra {
        assert!(rel.contains("/22x22/apps/"), "{rel}");
        assert!(dir.path().join(&rel).is_file(), "{rel}");
    }
}

/// Where a folder ignores letter case, the made file keeps the other file's name, so that name must go first.
#[test]
fn a_name_in_another_letter_case_is_named() {
    let config = few();
    let (dir, files) = filled(&config);
    let path = place(dir.path(), &files[0]);
    let other = path.with_file_name("KeyXtend.ico");
    std::fs::rename(&path, &other).unwrap();
    let (stale, extra) = named(make(dir.path(), &config, &files));
    assert_eq!((stale.len(), extra.len()), (0, 1), "{stale:?} {extra:?}");
    assert!(extra[0].ends_with("/KeyXtend.ico"), "{extra:?}");
    std::fs::remove_file(other).unwrap();
    assert!(make(dir.path(), &config, &files).is_ok());
}

#[test]
fn a_link_is_named_and_nothing_behind_it_touched() {
    let config = few();
    let (dir, files) = filled(&config);
    let other = TempDir::new("icons-other");
    put(&other, "mine.png");
    let link = join_rel(dir.path().to_path_buf(), &config.linux.out).join("link");
    make_dir_link(&link, other.path());
    let err = make(dir.path(), &config, &files).unwrap_err().to_string();
    assert!(err.contains(&text(&link)), "{err}");
    assert!(link.join("mine.png").is_file());
}
