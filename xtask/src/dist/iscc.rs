//! Inno Setup's compiler: found by the env var the table names, refused unless it is the table's version, and run on
//! the script with the made file taken in first.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::DistError;
use super::config::Inno;
use crate::devtools::{DevError, paths};

/// The switch that prints the compiler's version, and the ones a build takes.
const VERSION: &str = "--version";
const QUIET: &str = "--quiet-progress";
const INCLUDE: &str = "--include=";
const OUT_DIR: &str = "--output-dir=";
const OUT_NAME: &str = "--output-filename=";

/// The compiler, by its path.
pub(super) struct Iscc(PathBuf);

impl Iscc {
    /// The compiler in the folder the table's env var names; that var is set only for the build.
    pub(super) fn find(
        inno: &Inno,
        env: impl Fn(&str) -> Option<String>,
    ) -> Result<Self, DistError> {
        let dir = env(&inno.env).ok_or_else(|| DevError::MissingEnv(inno.env.clone()))?;
        let exe = Path::new(&dir).join(&inno.compiler);
        if !exe.is_file() {
            return Err(DevError::NotAFile(paths::text(&exe)).into());
        }
        Ok(Self(exe))
    }

    /// Fails unless the compiler says it is version `want`.
    pub(super) fn check(&self, want: &str) -> Result<(), DistError> {
        let said = self.run(&[VERSION.to_owned()])?;
        let got = said
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or_default();
        if got == want {
            Ok(())
        } else {
            Err(DistError::Tool {
                want: want.to_owned(),
                got: got.to_owned(),
            })
        }
    }

    /// Builds `script`, taking in `made` first, into `out_dir` as `name` with the `.exe` Inno adds.
    pub(super) fn build(
        &self,
        script: &Path,
        made: &Path,
        out_dir: &Path,
        name: &str,
    ) -> Result<(), DistError> {
        let args = [
            QUIET.to_owned(),
            format!("{INCLUDE}{}", paths::text(made)),
            format!("{OUT_DIR}{}", paths::text(out_dir)),
            format!("{OUT_NAME}{name}"),
            paths::text(script),
        ];
        self.run(&args).map(drop)
    }

    /// Runs the compiler with `args`; its output on success, else its first error line.
    fn run(&self, args: &[String]) -> Result<String, DistError> {
        let program = paths::text(&self.0);
        let out = Command::new(&self.0)
            .args(args)
            .output()
            .map_err(|e| DevError::Spawn {
                program: program.clone(),
                reason: e.to_string(),
            })?;
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        if out.status.success() {
            return Ok(said);
        }
        let errors = String::from_utf8_lossy(&out.stderr).into_owned();
        let detail = errors
            .lines()
            .chain(said.lines())
            .map(str::trim)
            .find(|l| !l.is_empty());
        Err(DevError::Failed {
            step: program,
            detail: detail.unwrap_or_default().to_owned(),
        }
        .into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dist::config::tests::shipped;
    use crate::test_support::TempDir;

    #[test]
    fn the_compiler_is_found_by_the_env_var_alone() {
        let inno = shipped().windows.inno;
        let dir = TempDir::new("iscc");
        let none = Iscc::find(&inno, |_| None);
        assert!(matches!(none, Err(DistError::Dev(DevError::MissingEnv(_)))));
        let given = paths::text(dir.path());
        let empty = Iscc::find(&inno, |k| (k == inno.env).then(|| given.clone()));
        assert!(matches!(empty, Err(DistError::Dev(DevError::NotAFile(_)))));
        std::fs::write(dir.path().join(&inno.compiler), "").unwrap();
        let found = Iscc::find(&inno, |k| (k == inno.env).then(|| given.clone())).unwrap();
        assert_eq!(found.0, dir.path().join(&inno.compiler));
    }
}
