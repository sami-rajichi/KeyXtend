//! The worker in the stage (ADR-0004, ADR-0034, ADR-0044): it is built with its stage features and never its gate's,
//! sits beside the app, holds no gate flag, and its manifest never asks for uiAccess, which would let a decoder of
//! untrusted images drive other apps.

use std::path::Path;

use super::check::refuse_gate;
use super::os::OsStage;
use super::{StageConfig, StageError};
use crate::devtools::DevError;
use crate::devtools::check::manifest_value;
use crate::devtools::config::DevToolsConfig;

/// What opens an XML element; the program's text is cut at each one, so every element is read.
const TAG_OPEN: char = '<';
/// The bytes in one UTF-16 code unit, the other text a manifest resource may be stored in.
const WIDE: usize = size_of::<u16>();
/// Cargo's flag that turns on a package's features, and what it joins them with.
const FEATURES: [&str; 2] = ["--features", ","];
/// Cargo's flag that leaves a package's default features out.
const PLAIN: &str = "--no-default-features";

/// Cargo's arguments, after the package, that build the worker as `os` ships it: with its engine's features beyond the
/// defaults, or plain.
pub(crate) fn build_args(os: &OsStage) -> Vec<String> {
    let [flag, join] = FEATURES;
    match os.speaking() {
        None => vec![PLAIN.to_string()],
        Some(e) if e.features.is_empty() => Vec::new(),
        Some(e) => vec![flag.to_string(), e.features.join(join)],
    }
}

/// Refuses the programs' folder `stage` when the worker program is missing, holds its gate flag, or when any element of
/// its manifest, in UTF-8 or UTF-16LE, asks for uiAccess as `devtools` names it, in any letter case.
pub(crate) fn check(
    stage: &Path,
    config: &StageConfig,
    devtools: &DevToolsConfig,
) -> Result<(), DevError> {
    let name = config.worker_program();
    let path = stage.join(&name);
    if !path.is_file() {
        return Err(StageError::NoWorker(name).into());
    }
    let bytes = std::fs::read(&path)?;
    refuse_gate(&bytes, &config.gate_flags(), Path::new(&name))?;
    let texts = renderings(&bytes);
    if texts
        .iter()
        .flat_map(|t| t.split(TAG_OPEN))
        .any(|piece| asks(piece, devtools))
    {
        return Err(StageError::WorkerUiAccess(name).into());
    }
    Ok(())
}

/// `bytes` read as UTF-8, then as UTF-16LE from each byte alignment, so a manifest in either text is seen.
fn renderings(bytes: &[u8]) -> Vec<String> {
    let wide = |skip: usize| {
        let rest = bytes.get(skip..).unwrap_or_default();
        let (pairs, _) = rest.as_chunks::<WIDE>();
        let units: Vec<u16> = pairs.iter().copied().map(u16::from_le_bytes).collect();
        String::from_utf16_lossy(&units)
    };
    let narrow = String::from_utf8_lossy(bytes).into_owned();
    std::iter::once(narrow).chain((0..WIDE).map(wide)).collect()
}

/// True when `piece`, the text after one `<`, is a level element that turns uiAccess on; a comment around it does not
/// hide it.
fn asks(piece: &str, devtools: &DevToolsConfig) -> bool {
    let element = format!("{TAG_OPEN}{piece}");
    let value = manifest_value(&element, &devtools.ui_access_tag, &devtools.ui_access_attr);
    value.is_some_and(|v| v.trim().eq_ignore_ascii_case(&devtools.ui_access_on))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ConfigError;
    use crate::devtools::stage::WorkerPart;
    use crate::test_support::{TempDir, devtools_config, linux_speaking, stage_config};

    /// A worker manifest's level element, asking for uiAccess as `value` says.
    fn level(value: &str) -> String {
        format!(r#"<requestedExecutionLevel level="asInvoker" uiAccess="{value}"/>"#)
    }

    /// A stage holding the worker program with `bytes`.
    fn stage(label: &str, bytes: &[u8]) -> TempDir {
        let dir = TempDir::new(label);
        std::fs::write(dir.path().join(stage_config().worker_program()), bytes).unwrap();
        dir
    }

    /// The refusal `check` gives `dir`, if any.
    fn refusal(dir: &TempDir) -> Option<StageError> {
        match check(dir.path(), &stage_config(), &devtools_config()) {
            Err(DevError::Stage(why)) => Some(why),
            _ => None,
        }
    }

    #[test]
    fn a_worker_without_ui_access_passes() {
        let dir = stage("worker-pass", level("false").as_bytes());
        assert_eq!(
            check(dir.path(), &stage_config(), &devtools_config()),
            Ok(())
        );
    }

    #[test]
    fn a_missing_worker_is_refused() {
        let dir = TempDir::new("worker-gone");
        let name = stage_config().worker_program();
        assert_eq!(refusal(&dir), Some(StageError::NoWorker(name)));
    }

    #[test]
    fn a_worker_whose_manifest_asks_for_ui_access_is_refused() {
        let name = stage_config().worker_program();
        let asks = [
            level("true"),
            level("TRUE"),
            "<ms_asmv2:requestedExecutionLevel uiAccess='true'/>".to_string(),
            format!("{}\0junk<{}", level("false"), &level("true")[1..]),
        ];
        for (n, manifest) in asks.iter().enumerate() {
            let dir = stage(&format!("worker-asks-{n}"), manifest.as_bytes());
            let want = Some(StageError::WorkerUiAccess(name.clone()));
            assert_eq!(refusal(&dir), want, "{manifest}");
        }
    }

    /// `text` in UTF-16LE, after `lead` bytes that shift its alignment.
    fn wide(text: &str, lead: usize) -> Vec<u8> {
        let units = text.encode_utf16().flat_map(u16::to_le_bytes);
        std::iter::repeat_n(0, lead).chain(units).collect()
    }

    #[test]
    fn a_utf16_manifest_is_read_at_either_alignment() {
        for lead in [0, 1, 2, 3] {
            let dir = stage(&format!("worker-wide-{lead}"), &wide(&level("true"), lead));
            let got = refusal(&dir);
            assert!(
                matches!(got, Some(StageError::WorkerUiAccess(_))),
                "lead {lead}"
            );
            let dir = stage(
                &format!("worker-wide-off-{lead}"),
                &wide(&level("false"), lead),
            );
            assert_eq!(refusal(&dir), None, "lead {lead}");
        }
    }

    #[test]
    fn a_commented_out_ask_still_counts() {
        let manifest = format!("<!-- {} -->", level("true"));
        let dir = stage("worker-comment", manifest.as_bytes());
        assert!(matches!(refusal(&dir), Some(StageError::WorkerUiAccess(_))));
    }

    #[test]
    fn the_worker_builds_with_its_systems_features_and_never_the_gate() {
        let args = |config: StageConfig| build_args(config.os().unwrap());
        assert_eq!(args(stage_config()), ["--features", "card"]);
        assert!(args(linux_speaking()).is_empty(), "its defaults alone");
        let mut plain = stage_config();
        plain.windows.worker = WorkerPart::Plain;
        assert_eq!(args(plain), ["--no-default-features"]);
        let mut gated = linux_speaking();
        let gate = gated.worker_gate.feature.clone();
        gated.linux.engine.as_mut().unwrap().features.push(gate);
        let mixed = Err(ConfigError::Same("features", "worker_gate"));
        assert_eq!(gated.validate(), mixed);
    }

    #[test]
    fn the_worker_names_its_features_and_its_gate_feature() {
        let invalid = |change: fn(&mut StageConfig)| {
            let mut config = stage_config();
            change(&mut config);
            config.validate()
        };
        let unnamed = Err(ConfigError::EmptyValue("worker_gate"));
        assert_eq!(invalid(|c| c.worker_gate.feature.clear()), unnamed);
        assert_eq!(
            invalid(|c| c.worker_gate.feature = " ".to_string()),
            unnamed
        );
        let blank = Err(ConfigError::BlankEntry("features"));
        let engine = |c: &mut StageConfig| {
            c.windows.engine.as_mut().unwrap().features = vec![" ".to_string()];
        };
        assert_eq!(invalid(engine), blank);
        assert_eq!(linux_speaking().validate(), Ok(()), "no features");
    }

    #[test]
    fn a_worker_holding_the_sound_flag_is_refused() {
        let flag = kx_ipc::SOUND_FLAG.to_string();
        let dir = stage(
            "worker-gate",
            format!("{} {flag}", level("false")).as_bytes(),
        );
        let exe = stage_config().worker_program();
        assert_eq!(refusal(&dir), Some(StageError::GateFlag { exe, flag }));
    }
}
