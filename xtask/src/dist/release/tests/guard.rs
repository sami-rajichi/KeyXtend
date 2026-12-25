//! GitHub's checks that install, delete or write on the machine they run on: on any other machine they refuse first, as
//! a person's own keyboard and data may be there. No test starts one; their text is read, and the refusal called alone.

use std::collections::BTreeSet;
#[cfg(any(windows, target_os = "linux"))]
use std::process::Command;

use super::*;

/// The scripts of a system's `ci` folder.
struct Checks {
    system: &'static str,
    /// The words by which a script refuses.
    refuse: &'static str,
    /// Those that change the machine.
    change: [&'static str; 3],
    /// Those that only read, or build in their own checkout.
    others: &'static [&'static str],
}

const CHECKS: [Checks; 2] = [
    Checks {
        system: "windows",
        refuse: "Assert-Ci",
        change: ["delete.ps1", "install.ps1", "remove.ps1"],
        others: &["build.ps1", "defines.ps1", "installed.ps1", "left.ps1"],
    },
    Checks {
        system: "linux",
        refuse: "only_ci",
        change: ["command.sh", "deb.sh", "start.sh"],
        others: &["build.sh", "lib.sh"],
    },
];
/// What a line that changes something holds: a program started, a file or a record written, a package's or a folder's.
const ACTS: [&str; 6] = [
    "Start-Process",
    "Remove-Item",
    "Set-",
    "New-Item",
    "refresh",
    "mktemp",
];
/// What GitHub sets on its machines, and the value.
#[cfg(any(windows, target_os = "linux"))]
const MARK: (&str, &str) = ("GITHUB_ACTIONS", "true");

/// The folder of `system`'s checks.
fn folder(system: &str) -> std::path::PathBuf {
    root().join("packaging").join(system).join("ci")
}

/// The lines of code of `script`, trimmed.
fn code(script: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(script).unwrap();
    let lines = text.lines().map(str::trim);
    let lines = lines.filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.map(str::to_owned).collect()
}

#[test]
fn each_check_that_changes_its_machine_refuses_first() {
    for checks in CHECKS {
        let folder = folder(checks.system);
        let there = std::fs::read_dir(&folder).unwrap();
        let there: BTreeSet<String> = there
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        let known = checks.change.iter().chain(checks.others);
        let known: BTreeSet<String> = known.map(|n| (*n).to_owned()).collect();
        assert_eq!(there, known, "a new script needs its place in the table");
        for name in checks.change {
            let code = code(&folder.join(name));
            let at = code.iter().position(|l| l == checks.refuse);
            let at = at.unwrap_or_else(|| panic!("{name} never refuses"));
            let act = |l: &String| ACTS.iter().any(|a| l.contains(a));
            let first = code.iter().position(act).expect("a line that acts");
            assert!(at < first, "{name} acts before it refuses");
        }
    }
}

/// Whether the refusal, called by the shell `shell` alone, lets a machine go on whose mark is `mark`; what it said else.
#[cfg(any(windows, target_os = "linux"))]
fn passes(shell: &mut Command, mark: Option<&str>) -> Result<(), String> {
    let shell = shell.env_remove(MARK.0);
    let out = shell.envs(mark.map(|m| (MARK.0, m))).output().unwrap();
    let said = [out.stdout, out.stderr].concat();
    let said = String::from_utf8_lossy(&said).into_owned();
    if out.status.success() {
        Ok(())
    } else {
        Err(said)
    }
}

#[cfg(any(windows, target_os = "linux"))]
#[test]
fn only_githubs_own_machine_passes() {
    let shell = || {
        if cfg!(windows) {
            let mut shell = Command::new("powershell");
            let file = folder("windows").join("defines.ps1");
            let text = format!(". '{}'; Assert-Ci", file.display());
            shell.args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &text,
            ]);
            shell
        } else {
            let mut shell = Command::new("bash");
            let file = folder("linux").join("lib.sh");
            shell.args(["-ec", &format!("CHECK=c; . '{}'; only_ci", file.display())]);
            shell
        }
    };
    assert_eq!(passes(&mut shell(), Some(MARK.1)), Ok(()));
    for other in [None, Some("false"), Some("")] {
        let said = passes(&mut shell(), other).unwrap_err();
        assert!(said.contains(MARK.0), "{other:?}: {said}");
    }
}
