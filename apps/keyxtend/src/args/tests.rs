use super::*;

#[cfg(feature = "gate-input")]
mod gate;

/// `list` as command-line arguments.
fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

/// `command` with the hand's input.
fn hand(command: Command) -> (Command, Input) {
    (command, Input::Hand)
}

#[test]
fn nothing_or_show_shows_quit_quits_and_settings_opens_settings() {
    assert_eq!(parse(args(&[])), Ok(hand(Command::Show)));
    assert_eq!(parse(args(&["--show"])), Ok(hand(Command::Show)));
    assert_eq!(parse(args(&["--quit"])), Ok(hand(Command::Quit)));
    let settings = parse(args(&["--settings"]));
    assert_eq!(settings, Ok(hand(Command::Settings)));
}

#[test]
fn each_flag_reads_back_as_its_command() {
    for command in Command::ALL {
        assert_eq!(parse([OsString::from(command.flag())]), Ok(hand(command)));
    }
    assert_eq!(Command::Show.flag(), "--show");
    assert_eq!(Command::Quit.flag(), "--quit");
}

#[test]
fn every_command_has_a_flag() {
    // Exhaustive on purpose: a new command stops this test building until `Command::ALL` lists it.
    let listed = |c: Command| match c {
        Command::Show | Command::Quit | Command::Settings => Command::ALL.contains(&c),
    };
    assert_eq!(
        [Command::Show, Command::Quit, Command::Settings].map(listed),
        [true; 3]
    );
}

#[test]
fn anything_else_is_refused_and_named() {
    for bad in [
        "show", "-show", "--Show", "--show ", "--exit", "--", "", "/quit", "--quit=1",
    ] {
        let refused = parse(args(&[bad]));
        assert_eq!(refused, Err(ArgError::Unknown(bad.to_owned())), "{bad:?}");
    }
    let said = ArgError::Unknown("--exit".into()).to_string();
    assert!(said.contains("\"--exit\""), "{said}");
    assert!(said.contains("--show") && said.contains("--quit"), "{said}");
}

#[test]
fn a_qt_option_never_passes() {
    for qt in [
        "-platformpluginpath",
        "-qmljsdebugger=port:1234",
        "-platform",
    ] {
        assert!(
            matches!(parse(args(&[qt])), Err(ArgError::Unknown(_))),
            "{qt}"
        );
    }
}

#[test]
fn two_arguments_are_refused() {
    assert_eq!(parse(args(&["--show", "--quit"])), Err(ArgError::Many));
    assert_eq!(parse(args(&["--show", "--show"])), Err(ArgError::Many));
    let said = ArgError::Many.to_string();
    assert!(said.contains("--show") && said.contains("--quit"), "{said}");
}

#[cfg(windows)]
#[test]
fn an_argument_that_is_not_unicode_is_refused() {
    use std::os::windows::ffi::OsStringExt;
    let lone_surrogate = OsString::from_wide(&[0xD800]);
    assert!(matches!(parse([lone_surrogate]), Err(ArgError::Unknown(_))));
}

#[cfg(not(feature = "gate-input"))]
#[test]
fn without_the_gate_build_the_gate_flag_is_unknown() {
    let refused = Err(ArgError::Unknown(SIM_INPUT.to_owned()));
    assert_eq!(parse(args(&[SIM_INPUT])), refused);
    assert_eq!(parse(args(&[SIM_INPUT, "--show"])), Err(ArgError::Many));
}

#[cfg(not(feature = "gate-input"))]
#[test]
fn without_the_gate_build_the_flags_of_the_filmed_copy_are_refused() {
    let flags = [
        "--scale",
        "--no-clip-watch",
        "--settings-width",
        "--system",
        "--posed",
    ];
    for line in [&[SIM_INPUT, "--scale", "160"][..], &flags] {
        assert_eq!(parse(args(line)), Err(ArgError::Many), "{line:?}");
    }
    for flag in flags {
        let unknown = Err(ArgError::Unknown(flag.to_owned()));
        assert_eq!(parse(args(&[flag])), unknown);
    }
}

proptest::proptest! {
    #[test]
    fn only_the_known_flags_pass(text in r"\PC{0,16}") {
        let got = parse([OsString::from(&text)]);
        let gate = cfg!(feature = "gate-input") && text == SIM_INPUT;
        let flags = ["--show", "--quit", "--settings", SIGN_IN_FLAG];
        let known = flags.contains(&text.as_str()) || gate;
        proptest::prop_assert_eq!(got.is_ok(), known, "{:?}", text);
    }
}

/// A clip as the voice gate build takes it: an absolute path.
const CLIP: &str = r"D:\clips\check-en.wav";

#[cfg(not(feature = "gate-voice"))]
#[test]
fn without_the_voice_gate_build_the_sound_flag_is_refused() {
    let flag = kx_ipc::SOUND_FLAG;
    assert_eq!(parse(args(&[flag, CLIP])), Err(ArgError::Many));
    let unknown = Err(ArgError::Unknown(flag.to_owned()));
    assert_eq!(parse(args(&[flag])), unknown);
}

#[cfg(feature = "gate-voice")]
#[test]
fn the_voice_gate_build_shows_with_the_hands_input_and_names_its_clip() {
    let line = args(&[SOUND_FLAG, CLIP]);
    assert_eq!(parse(line.clone()), Ok(hand(Command::Show)));
    assert_eq!(clip(&line), Some(std::path::PathBuf::from(CLIP)));
    assert_eq!(clip(&args(&["--show"])), None);
    assert_eq!(clip(&args(&[])), None);
}

#[cfg(feature = "gate-voice")]
#[test]
fn the_voice_gate_build_takes_one_absolute_clip_after_its_flag_only() {
    for bad in [
        &[SOUND_FLAG][..],
        &[SOUND_FLAG, "clip.wav"],
        &[SOUND_FLAG, CLIP, CLIP],
        &[CLIP, SOUND_FLAG],
        &["--show", SOUND_FLAG, CLIP],
    ] {
        assert!(parse(args(bad)).is_err(), "{bad:?}");
        assert_eq!(clip(&args(bad)), None, "{bad:?}");
    }
}

#[test]
fn read_gives_the_command_and_the_flags_beside_it() {
    let (command, flags) = read(args(&["--quit"])).expect("quit reads");
    assert_eq!((command, flags.input), hand(Command::Quit));
    assert_eq!(
        read(args(&["--quit", "--show"])).err(),
        Some(ArgError::Many)
    );
    #[cfg(feature = "gate-voice")]
    {
        assert_eq!(flags.clip, None);
        let (command, flags) = read(args(&[SOUND_FLAG, CLIP])).expect("a clip reads");
        assert_eq!(command, Command::Show);
        assert_eq!(flags.clip, Some(std::path::PathBuf::from(CLIP)));
    }
}

#[test]
fn read_says_whether_the_command_line_named_its_command() {
    let named = |list: &[&str]| read(args(list)).expect("reads").1.named;
    assert!(!named(&[]), "a plain start");
    assert!(named(&["--show"]) && named(&["--quit"]));
}

/// ADR-0110: the system's own entry gives the flag, and the start then shows the keyboard as `--show` does. It names no
/// command, so a system that reaches no running copy still starts by it.
#[test]
fn the_sign_in_flag_shows_and_says_the_system_started_it() {
    let (command, flags) = read(args(&[SIGN_IN_FLAG])).expect("the entry's line reads");
    assert_eq!((command, flags.input), hand(Command::Show));
    assert!(flags.sign_in && !flags.named);
    for hand_made in [&[][..], &["--show"], &["--quit"]] {
        let (_, flags) = read(args(hand_made)).expect("reads");
        assert!(!flags.sign_in, "{hand_made:?}");
    }
}

#[test]
fn the_sign_in_flag_stands_alone_and_no_help_names_it() {
    for bad in [[SIGN_IN_FLAG, "--show"], ["--quit", SIGN_IN_FLAG]] {
        assert_eq!(parse(args(&bad)), Err(ArgError::Many), "{bad:?}");
    }
    for said in [ArgError::Many, ArgError::Unknown("x".into())] {
        assert!(!said.to_string().contains(SIGN_IN_FLAG), "{said}");
    }
}

#[cfg(feature = "gate-voice")]
#[test]
fn the_sign_in_flag_never_goes_beside_the_sound_flag() {
    for bad in [
        &[SOUND_FLAG, SIGN_IN_FLAG][..],
        &[SIGN_IN_FLAG, SOUND_FLAG],
        &[SOUND_FLAG, CLIP, SIGN_IN_FLAG],
        &[SIGN_IN_FLAG, SOUND_FLAG, CLIP],
    ] {
        assert_eq!(read(args(bad)).err(), Some(ArgError::Many), "{bad:?}");
    }
}
