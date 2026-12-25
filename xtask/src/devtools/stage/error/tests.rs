use super::*;

#[test]
fn a_stage_error_is_a_dev_error_that_reads_the_same() {
    let unplanned = StageError::Unplanned("x.dll".to_string());
    let text = "x.dll is not in the stage's list; only listed files ship";
    assert_eq!(unplanned.to_string(), text);
    let dev = DevError::from(unplanned.clone());
    assert_eq!(
        (dev.to_string(), dev),
        (text.to_string(), DevError::Stage(unplanned))
    );
}

#[test]
fn the_engine_and_voice_refusals_name_their_file_on_one_line() {
    let (floor, by, lib, clip) = ("x64.dll", "ggml.dll", "vulkan-1.dll", "voice/en.wav");
    let driver = StageError::DriverImport {
        by: by.to_string(),
        lib: lib.to_string(),
    };
    let cases = [
        (StageError::NoFloor(floor.to_string()), vec![floor]),
        (driver, vec![by, lib]),
        (StageError::NoVoice(clip.to_string()), vec![clip]),
    ];
    for (error, names) in cases {
        let text = error.to_string();
        assert!(names.iter().all(|n| text.contains(n)), "{text}");
        assert!(!text.contains('\n'), "{text}");
    }
}

#[test]
fn the_setup_helpers_refusals_name_it_and_its_library_on_one_line() {
    let (exe, lib) = ("keyxtend-setup.exe", "vcruntime140.dll");
    let import = StageError::SetupImport {
        exe: exe.to_string(),
        lib: lib.to_string(),
    };
    let cases = [
        (StageError::NoSetup(exe.to_string()), vec![exe]),
        (StageError::SetupLevel(exe.to_string()), vec![exe]),
        (import, vec![exe, lib]),
    ];
    for (error, names) in cases {
        let text = error.to_string();
        assert!(names.iter().all(|n| text.contains(n)), "{text}");
        assert!(!text.contains('\n') && !text.contains("Setup"), "{text}");
    }
}

#[test]
fn a_program_refused_the_switch_is_named_with_the_reason() {
    let (exe, why) = ("keyxtend.exe".to_string(), Refusal::Signed);
    let refused = StageError::UiAccess { exe, why };
    let text = "keyxtend.exe cannot get uiAccess: it is signed already";
    assert_eq!(refused.to_string(), text);
    let source = StageError::Source("qml/x.js".to_string()).to_string();
    assert!(source.starts_with("qml/x.js is QML"), "{source}");
}

#[test]
fn a_file_too_new_for_the_base_says_where_to_build() {
    let refused = StageError::TooNew {
        by: "bin/keyxtend".to_string(),
        version: "GLIBC_2.39".to_string(),
        base: "Ubuntu 22.04".to_string(),
    };
    let text = "bin/keyxtend asks for GLIBC_2.39, which Ubuntu 22.04 does not offer programs; build the stage on Ubuntu 22.04";
    assert_eq!(refused.to_string(), text);
}

#[test]
fn a_removed_stage_names_the_stage_error_that_removed_it() {
    let banned = StageError::Banned("tls/x.dll".to_string());
    let removed = DevError::StageRemoved(Box::new(banned.into()));
    let text = "tls/x.dll is a network, TLS or debug plugin; none ship; the stage was removed";
    assert_eq!(removed.to_string(), text);
}
