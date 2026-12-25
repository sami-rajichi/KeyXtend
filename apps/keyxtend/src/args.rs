//! The command line: nothing or `--show` shows the keyboard, `--quit` ends a running copy, `--settings` opens Settings
//! (its pinned taskbar button runs it), the system's own sign-in entry gives `--sign-in` (ADR-0110), and only the
//! gate-only builds take more: `gate-input` takes `--sim-input`, alone, before `--show` or before `--scale` and a
//! percent, after which `--no-clip-watch` may follow, and after that `--system` with light or dark, `--posed` with one
//! absolute path and `--settings-width` with its units, in this order, and `gate-voice` takes `--sound` and one absolute
//! WAV path.
//! Anything else is refused before Qt starts, so no Qt option (such as a plugin path) reaches the app.

use kx_platform::ui::{Command, SIGN_IN_FLAG};
use std::ffi::OsString;
use std::fmt;

#[cfg(feature = "gate-voice")]
pub use kx_ipc::SOUND_FLAG;

/// The command when no argument is given: start, or show the running copy.
const DEFAULT: Command = Command::Show;
/// The gate-only flag, which only the `gate-input` build takes; the stage settings name it too (the agree test).
pub const SIM_INPUT: &str = "--sim-input";
/// The gate-only flag that draws the app larger for the book's pictures, before the percent of its usual size.
#[cfg(feature = "gate-input")]
pub const SCALE_FLAG: &str = "--scale";
/// The percents it takes: no picture is wanted smaller, and past the last no keyboard fits a screen.
#[cfg(feature = "gate-input")]
const SCALES: std::ops::RangeInclusive<u32> = 100..=400;
/// The gate-only flag after a scale that leaves the clipboard's watch off, so nothing copied meanwhile is kept.
#[cfg(feature = "gate-input")]
pub const DEAF_FLAG: &str = "--no-clip-watch";
/// The gate-only flag after that one, before what the system says of its apps' mode; its entry then starts this copy at
/// sign-in too, so Settings looks as on a new PC.
#[cfg(feature = "gate-input")]
pub const SYSTEM_FLAG: &str = "--system";
/// The modes it takes, and whether each is the dark one.
#[cfg(feature = "gate-input")]
pub const SYSTEMS: [(&str, bool); 2] = [("light", false), ("dark", true)];
/// The gate-only flag after that, before the picture tool's file of what the app hears of other programs, all made up.
#[cfg(feature = "gate-input")]
pub const POSED_FLAG: &str = "--posed";
/// The gate-only flag after those, before the width in units that Settings opens at, so no row is mostly empty.
#[cfg(feature = "gate-input")]
pub const WIDTH_FLAG: &str = "--settings-width";

/// Whose mouse input the hold engine acts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// The hand's, in every shipped build.
    Hand,
    /// The gate tool's tagged input instead; only the `gate-input` build has it.
    #[cfg(feature = "gate-input")]
    Sim,
}

/// Why the command line was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum ArgError {
    /// An argument that names no command, as the user wrote it.
    Unknown(String),
    /// More than one argument.
    Many,
}

impl fmt::Display for ArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let flags: Vec<String> = Command::ALL.into_iter().map(Command::flag).collect();
        let flags = flags.join(" or ");
        match self {
            Self::Unknown(arg) => write!(f, "unknown argument {arg:?}; use {flags}"),
            Self::Many => write!(f, "give one argument at most: {flags}"),
        }
    }
}

impl std::error::Error for ArgError {}

/// The command `args` ask for, without the program's own name, and whose input the hold engine takes; nothing means
/// Show with the hand's input.
///
/// # Errors
/// `Unknown` for an argument that is not a flag, `Many` for more than one argument outside the gate-only forms.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<(Command, Input), ArgError> {
    let args: Vec<OsString> = args.into_iter().collect();
    #[cfg(feature = "gate-input")]
    if let Some(command) = gate(&args) {
        return Ok((command, Input::Sim));
    }
    #[cfg(feature = "gate-voice")]
    if played(&args).is_some() {
        return Ok((Command::Show, Input::Hand));
    }
    command(args).map(|c| (c, Input::Hand))
}

/// How the gate-only build shows itself for the book's pictures.
#[cfg(feature = "gate-input")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filmed {
    /// How large the app is drawn, in percent of its usual size.
    pub percent: u32,
    /// The clipboard's watch hears nothing.
    pub deaf: bool,
    /// The system says that its apps are dark, or light, and that its entry starts this copy; it speaks for itself when
    /// none.
    pub system: Option<bool>,
    /// The file of what it hears of other programs; the programs themselves when none.
    pub posed: Option<std::path::PathBuf>,
    /// How wide Settings opens, in units; as it always does when none.
    pub settings: Option<u32>,
}

/// What the command line asks beside its command: whose input the hold engine takes and, in the voice gate build, the
/// clip its worker plays.
pub struct Flags {
    /// Whose input the hold engine takes.
    pub input: Input,
    /// The command line named its command, rather than taking the default.
    pub named: bool,
    /// The system's own sign-in entry started this copy.
    pub sign_in: bool,
    /// How the app shows itself for the book's pictures; as it always does when none.
    #[cfg(feature = "gate-input")]
    pub filmed: Option<Filmed>,
    /// The clip played in place of the microphone.
    #[cfg(feature = "gate-voice")]
    pub clip: Option<std::path::PathBuf>,
}

/// The command `raw` names and the flags beside it.
///
/// # Errors
/// As [`parse`].
pub fn read(raw: Vec<OsString>) -> Result<(Command, Flags), ArgError> {
    #[cfg(feature = "gate-voice")]
    let clip = clip(&raw);
    #[cfg(feature = "gate-input")]
    let filmed = filmed(&raw);
    let named = raw
        .iter()
        .any(|arg| arg.to_str().and_then(Command::from_flag).is_some());
    let sign_in = raw.iter().any(|arg| arg == SIGN_IN_FLAG);
    let (command, input) = parse(raw)?;
    let flags = Flags {
        input,
        named,
        sign_in,
        #[cfg(feature = "gate-input")]
        filmed,
        #[cfg(feature = "gate-voice")]
        clip,
    };
    Ok((command, flags))
}

/// The command `args` name: none, or one flag; the sign-in flag shows, as a plain start does.
fn command(args: Vec<OsString>) -> Result<Command, ArgError> {
    let mut args = args.into_iter();
    let Some(first) = args.next() else {
        return Ok(DEFAULT);
    };
    if args.next().is_some() {
        return Err(ArgError::Many);
    }
    if first == SIGN_IN_FLAG {
        return Ok(DEFAULT);
    }
    first
        .to_str()
        .and_then(Command::from_flag)
        .ok_or_else(|| ArgError::Unknown(first.to_string_lossy().into_owned()))
}

/// Show, when `args` are the gate-only flag alone or followed by `--show` or a scale; anything else is the plain
/// parser's.
#[cfg(feature = "gate-input")]
fn gate(args: &[OsString]) -> Option<Command> {
    let show = Command::Show.flag();
    let shows = match args {
        [sim] => sim.to_str() == Some(SIM_INPUT),
        [sim, next] => sim.to_str() == Some(SIM_INPUT) && next.to_str() == Some(show.as_str()),
        _ => filmed(args).is_some(),
    };
    shows.then_some(Command::Show)
}

/// How the app is to show itself, when `args` are the gate-only flag, the scale flag, a whole number in its range and,
/// after it, nothing, or the flag of the clipboard's watch and then any of the system's with its mode, the poses' with an
/// absolute path and Settings' own with a whole number, in this order.
#[cfg(feature = "gate-input")]
fn filmed(args: &[OsString]) -> Option<Filmed> {
    let args: Option<Vec<&str>> = args.iter().map(|a| a.to_str()).collect();
    let args = args?;
    let [SIM_INPUT, SCALE_FLAG, percent, rest @ ..] = args.as_slice() else {
        return None;
    };
    let percent = percent.parse().ok().filter(|p| SCALES.contains(p))?;
    let (deaf, rest) = match rest {
        [DEAF_FLAG, rest @ ..] => (true, rest),
        rest => (false, rest),
    };
    let (system, rest) = match rest {
        [SYSTEM_FLAG, mode, rest @ ..] if deaf => {
            let (_, dark) = SYSTEMS.into_iter().find(|(name, _)| name == mode)?;
            (Some(dark), rest)
        }
        rest => (None, rest),
    };
    let (posed, rest) = match rest {
        [POSED_FLAG, file, rest @ ..] if deaf => {
            let file = std::path::PathBuf::from(file);
            if !file.is_absolute() {
                return None;
            }
            (Some(file), rest)
        }
        rest => (None, rest),
    };
    let (settings, rest) = match rest {
        [WIDTH_FLAG, units, rest @ ..] if deaf => (Some(units.parse().ok()?), rest),
        rest => (None, rest),
    };
    rest.is_empty().then_some(Filmed {
        percent,
        deaf,
        system,
        posed,
        settings,
    })
}

/// The clip the voice gate build's worker plays, when `args` are its flag and one absolute path.
#[cfg(feature = "gate-voice")]
#[must_use]
pub fn clip(args: &[OsString]) -> Option<std::path::PathBuf> {
    played(args).map(std::path::PathBuf::from)
}

/// The path after the sound flag, when `args` are exactly the flag and one absolute UTF-8 path, as the worker takes.
#[cfg(feature = "gate-voice")]
fn played(args: &[OsString]) -> Option<&OsString> {
    match args {
        [sound, file] if sound.to_str() == Some(SOUND_FLAG) => {
            let whole = file.to_str().is_some() && std::path::Path::new(file).is_absolute();
            whole.then_some(file)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
